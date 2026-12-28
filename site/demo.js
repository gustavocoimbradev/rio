"use strict";
// Pretend services for the examples of the site, so an app that needs an account or a key can be tried
// without one. They live in this page, keep nothing and send nothing. See DEMO in content.py.
const demo = (() => {
  const PT = { "Ship the new site": "Publicar o novo site", "Call the printer": "Ligar para a gráfica", "Book the train to Porto": "Reservar o trem para o Porto", "Choose the photos": "Escolher as fotos", "Pay the rent": "Pagar o aluguel" };
  const ES = { "Ship the new site": "Publicar el nuevo sitio", "Call the printer": "Llamar a la imprenta", "Book the train to Porto": "Reservar el tren a Oporto", "Choose the photos": "Elegir las fotos", "Pay the rent": "Pagar el alquiler" };
  const lang = () => document.documentElement.lang.slice(0, 2);
  const say = t => ({ pt: PT, es: ES })[lang()]?.[t] ?? t;
  const json = (body, status = 200) => ({ status, headers: [["content-type", "application/json"]], body: JSON.stringify(body) });

  // ---- Firebase: accounts and documents

  let rows = null, last = 0, who = "ana@example.com";
  const packed = v => typeof v === "boolean" ? { booleanValue: v } : { stringValue: String(v) };
  const start = () => rows ??= [["Book the train to Porto", false], ["Call the printer", true], ["Choose the photos", false], ["Pay the rent", true], ["Ship the new site", false]]
    .map(([title, done]) => ({ in: "tasks", id: `t${++last}`, fields: { title: packed(say(title)), done: packed(done), owner: packed("demo-ana@example.com") } }));
  const code = o => btoa(JSON.stringify(o)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
  const token = () => `${code({ alg: "none" })}.${code({ sub: `demo-${who}`, email: who })}.`;
  const same = (row, f) => {
    const mine = JSON.stringify(row.fields[f.field.fieldPath]);
    return f.op === "IN" ? f.value.arrayValue.values.some(v => JSON.stringify(v) === mine) : JSON.stringify(f.value) === mine;
  };
  function firebase(r, url) {
    const body = r.body ? r.body.startsWith("{") ? JSON.parse(r.body) : {} : {};
    if (url.hostname.startsWith("identitytoolkit")) {
      if (url.pathname.endsWith("sendOobCode")) return json({ email: body.email });
      if (!/^[^@\s]+@[^@\s]+$/.test(body.email ?? "")) return json({ error: { message: "INVALID_EMAIL" } }, 400);
      if ((body.password ?? "").length < 6) return json({ error: { message: "WEAK_PASSWORD" } }, 400);
      // Only letters every browser can put in a token.
      who = body.email.replace(/[^\x20-\x7e]/g, "");
      return json({ idToken: token(), refreshToken: "demo", expiresIn: "3600" });
    }
    if (url.hostname.startsWith("securetoken")) return json({ id_token: token(), refresh_token: "demo", expires_in: "3600" });
    const at = decodeURIComponent(url.pathname.split("/documents")[1] ?? ""), told = d => ({ name: `demo/${d.in}/${d.id}`, fields: d.fields });
    start();
    if (at.endsWith(":runQuery")) {
      const q = body.structuredQuery, by = q.orderBy?.[0], key = d => Object.values(d.fields[by.field.fieldPath] ?? { x: "" })[0];
      const above = at.slice(1, -":runQuery".length), where = above + (above && "/") + q.from[0].collectionId;
      let list = rows.filter(d => d.in === where && (q.where?.compositeFilter.filters ?? []).every(f => same(d, f.fieldFilter)));
      if (by) list.sort((a, b) => String(key(a)).localeCompare(String(key(b)), undefined, { numeric: true }) * (by.direction === "DESCENDING" ? -1 : 1));
      if (q.limit) list = list.slice(0, q.limit);
      return json(list.map(d => ({ document: told(d) })));
    }
    const path = at.slice(1), cut = path.lastIndexOf("/");
    if (r.method === "POST") {
      const d = { in: path, id: `t${++last}`, fields: body.fields };
      rows.push(d);
      return json(told(d));
    }
    const d = rows.find(d => d.in === path.slice(0, cut) && d.id === path.slice(cut + 1));
    if (!d) return json({ error: { message: "NOT_FOUND" } }, 404);
    if (r.method === "PATCH") Object.assign(d.fields, body.fields);
    if (r.method === "DELETE") rows.splice(rows.indexOf(d), 1);
    return json(told(d));
  }

  // ---- the others

  const CLAUDE = {
    en: "This is a demo, so this answer is ready-made. With rio installed and your own key, Claude answers here, and the conversation stays encrypted on your computer.",
    pt: "Isto é uma demonstração, então esta resposta é pronta. Com rio instalado e a sua própria chave, o Claude responde aqui, e a conversa fica criptografada no seu computador.",
    es: "Esto es una demostración, así que esta respuesta está preparada. Con rio instalado y tu propia clave, Claude responde aquí, y la conversación queda cifrada en tu computadora.",
  };
  const POSTS = {
    en: ["Fresh bread at 7, every day. See you on the corner!", "New on the menu: cold brew with orange.", "Thank you for a wonderful Saturday. The photos are coming."],
    pt: ["Pão fresco às 7, todos os dias. Até logo, na esquina!", "Novidade no cardápio: café gelado com laranja.", "Obrigado pelo sábado maravilhoso. As fotos vêm aí."],
    es: ["Pan fresco a las 7, todos los días. ¡Nos vemos en la esquina!", "Novedad en el menú: café frío con naranja.", "Gracias por un sábado maravilloso. Pronto, las fotos."],
  };
  const pick = o => o[lang()] ?? o.en;
  const posts = [];
  function facebook(r, url) {
    if (r.method === "POST" && url.pathname.endsWith("/feed")) {
      const id = `demo_${posts.length + 1}`, text = new URLSearchParams(r.body).get("message");
      posts.unshift({ id, message: text, created_time: new Date().toISOString(), permalink_url: "https://www.facebook.com/" });
      return json({ id });
    }
    if (r.method === "POST") return json({ messages: [{ id: "demo" }] });
    const old = pick(POSTS).map((message, i) => ({ id: `old_${i}`, message, created_time: new Date(Date.now() - (i * 3 + 1) * 864e5).toISOString(), permalink_url: "https://www.facebook.com/" }));
    return json({ data: [...posts, ...old] });
  }
  /** The first forecast is an example. A search asks the real service. */
  function weather(url) {
    if (url.hostname.startsWith("geocoding")) return json({ results: [{ name: "Lisbon", country: "Portugal", latitude: 38.72, longitude: -9.14 }] });
    const day = i => { const d = new Date(Date.now() + i * 864e5); return [d.getFullYear(), String(d.getMonth() + 1).padStart(2, "0"), String(d.getDate()).padStart(2, "0")].join("-"); };
    return json({ current: { temperature_2m: 18.4, wind_speed_10m: 12.6 }, daily: { time: [0, 1, 2, 3, 4, 5, 6].map(day), temperature_2m_max: [19.8, 20.6, 18.1, 17.4, 19, 21.3, 22], temperature_2m_min: [11.2, 12, 11.7, 10.3, 9.8, 11.5, 12.9], precipitation_sum: [0, 0, 4.2, 7.8, 0.6, 0, 0] } });
  }

  return {
    /** Whether the app that is open is an example that uses these. */
    on: false,
    opening: false,
    answer(r) {
      if (!this.on) return null;
      const url = new URL(r.url), host = url.hostname;
      if (/^(identitytoolkit|securetoken|firestore)\.googleapis\.com$/.test(host)) return url.searchParams.get("key") === "your-web-api-key" || url.pathname.includes("/projects/your-project-id/") ? firebase(r, url) : null;
      if (host === "api.anthropic.com") return json({ content: [{ type: "text", text: pick(CLAUDE) }], stop_reason: "end_turn" });
      if (host === "graph.facebook.com") return facebook(r, url);
      if (host.endsWith("open-meteo.com") && this.opening) return weather(url);
      return null;
    },
  };
})();
