"use strict";
// Lets the page of rio run without the program: what it asks for is answered by rio itself, in WebAssembly.
// The address says what to open: ?example=crm, ?part=board or #code=…, and how: &only shows just the app.
const web = (() => {
  const asked = new URLSearchParams(location.search);
  // A page made to be on the web has its app inside. Its address may say anything, and is only for the app's screens.
  const inside = document.getElementById("rio-app"), site = window.rioSite, page_ = site ?? (inside && JSON.parse(inside.textContent));
  // With a page for each screen, everything is found from the start of the site.
  const base = site && new URL(document.currentScript.dataset.up || "./", location.href);
  // The pages of the language this one is in.
  const mine = site?.tongues[document.documentElement.dataset.tongue];
  const only = !page_ && asked.has("only"), quiet = !page_ && asked.has("quiet");
  document.body.classList.add("web", page_ ? "page" : only ? "only" : "split");
  document.body.classList.toggle("quiet", quiet);
  const bytes = t => new TextEncoder().encode(t), text = b => new TextDecoder().decode(b);
  let rio = null;
  const PERSON = "rio person";

  // ---- what the engine asks of the page

  const view = () => new DataView(rio.memory.buffer);
  function give(...parts) {
    const size = parts.reduce((n, p) => n + p.length, 0), at = rio.room(size);
    const room = new Uint8Array(rio.memory.buffer, at, size);
    let from = 0;
    for (const p of parts) { room.set(p, from); from += p.length; }
    return [at, size];
  }
  function page(at, size) {
    const all = new Uint8Array(rio.memory.buffer, at, size), cut = all.indexOf(10);
    const what = text(all.slice(0, cut)), body = text(all.slice(cut + 1));
    if (what === "keep") {
      try { localStorage.setItem(PERSON, body); } catch { /* signs in again next time */ }
      return 0n;
    }
    if (what === "visit") return void open(body, "_blank", "noopener"), 0n;
    // The code of an app goes on only when the answer arrives, so this request waits for it.
    const r = JSON.parse(body), made = typeof demo === "undefined" ? null : demo.answer(r);
    if (made) {
      const [to, n] = give(bytes(JSON.stringify({ status: made.status, headers: made.headers }) + "\n"), bytes(made.body));
      return (BigInt(to) << 32n) | BigInt(n);
    }
    const x = new XMLHttpRequest();
    let head = { status: 0 }, came = new Uint8Array();
    try {
      x.open(r.method, r.url, false);
      x.overrideMimeType("text/plain; charset=x-user-defined");
      for (const [k, v] of r.headers) x.setRequestHeader(k, v);
      x.send(r.body);
      const lines = x.getAllResponseHeaders().trim().split(/\r?\n/).filter(Boolean);
      head = { status: x.status, headers: lines.map(l => [l.slice(0, l.indexOf(":")), l.slice(l.indexOf(":") + 1).trim()]) };
      came = Uint8Array.from(x.responseText, c => c.charCodeAt(0) & 255);
    } catch { /* told as a service that can't be reached */ }
    const [to, n] = give(bytes(JSON.stringify(head) + "\n"), came);
    return (BigInt(to) << 32n) | BigInt(n);
  }
  // The few things of a system that the engine uses.
  const system = {
    random_get: (at, n) => (crypto.getRandomValues(new Uint8Array(rio.memory.buffer, at, n)), 0),
    // The clock on the wall, since the engine doesn't know about time zones here.
    clock_time_get: (id, _, at) => {
      const ms = id ? performance.now() : Date.now() - new Date().getTimezoneOffset() * 60000;
      view().setBigUint64(at, BigInt(Math.round(ms * 1e6)), true);
      return 0;
    },
    fd_write: (_, list, n, wrote) => {
      let all = 0, said = "";
      for (let i = 0; i < n; i++) {
        const at = view().getUint32(list + i * 8, true), size = view().getUint32(list + i * 8 + 4, true);
        said += text(new Uint8Array(rio.memory.buffer, at, size).slice());
        all += size;
      }
      view().setUint32(wrote, all, true);
      console.warn(said);
      return 0;
    },
    environ_sizes_get: (a, b) => (view().setUint32(a, 0, true), view().setUint32(b, 0, true), 0),
    environ_get: () => 0,
    proc_exit: code => { throw new Error(`exit ${code}`); },
    poll_oneoff: (_a, _b, _c, count) => (view().setUint32(count, 1, true), 0),
  };
  // Anything about files: there are none.
  const none = new Proxy(system, { get: (s, name) => s[name] ?? (() => 8) });

  let engine_ = null;
  async function load() {
    let made;
    if (page_) made = await (engine_ = (site?.engine.endsWith(".wasm") ? real(new URL(site.engine, base)).then(r => r.arrayBuffer()) : unpack(site ? site.engine : document.getElementById("rio-engine").textContent)).then(b => WebAssembly.compile(b)));
    // The pages of the site show many apps, and compile rio only once for all of them.
    else try { made = await parent.rioEngine(); } catch { made = await WebAssembly.compile(await (await fetch("rio.wasm")).arrayBuffer()); }
    const imports = {};
    for (const { module, name } of WebAssembly.Module.imports(made)) (imports[module] ??= {})[name] = module === "rio" ? page : none[name];
    rio = (await WebAssembly.instantiate(made, imports)).exports;
    rio._initialize?.();
  }

  // Apps of rio shown inside a page use the engine it already has.
  if (page_) window.rioEngine = () => engine_;

  function answer(path, head = {}, body = new Uint8Array()) {
    const [at, size] = give(bytes(JSON.stringify({ ...head, path }) + "\n"), body);
    const got = BigInt.asUintN(64, rio.ask(at, size)), to = Number(got >> 32n), n = Number(got & 0xffffffffn);
    const all = new Uint8Array(rio.memory.buffer, to, n).slice();
    rio.done(to, n);
    const cut = all.indexOf(10);
    return [JSON.parse(text(all.subarray(0, cut))).kind, all.subarray(cut + 1)];
  }

  // ---- the app to open

  const pack = { to: t => new CompressionStream(t), from: t => new DecompressionStream(t) };
  const through = async (data, how) => new Uint8Array(await new Response(new Blob([data]).stream().pipeThrough(how)).arrayBuffer());
  const encode = async code => btoa(String.fromCharCode(...await through(bytes(code), pack.to("deflate-raw")))).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
  const unpack = t => through(Uint8Array.from(atob(t.trim()), c => c.charCodeAt(0)), pack.from("deflate-raw"));
  const decode = async t => text(await unpack(t.replace(/-/g, "+").replace(/_/g, "/")));

  /** Sample dates are written as days from today: @-3. */
  function dated(list) {
    for (const r of list) {
      for (const [k, v] of Object.entries(r.values)) if (/^@-?\d+$/.test(v)) {
        const d = new Date();
        d.setDate(d.getDate() + Number(v.slice(1)));
        r.values[k] = [d.getFullYear(), String(d.getMonth() + 1).padStart(2, "0"), String(d.getDate()).padStart(2, "0")].join("-");
      }
      dated(r.under ?? []);
    }
    return list;
  }
  /** The pictures, films and songs of the samples, written as @file:name. */
  async function files(list) {
    const names = JSON.stringify(list).match(/@file:[\w.-]+/g) ?? [], out = {};
    await Promise.all([...new Set(names)].map(async n => {
      const name = n.slice(6), b = await (await real(`${name.endsWith(".svg") ? "../pictures" : "media"}/${name}`)).blob();
      const read = new FileReader();
      await new Promise(done => { read.onload = done; read.readAsDataURL(b); });
      const kinds = { svg: "image/svg+xml", webm: "video/webm", mp3: "audio/mpeg" };
      out[name] = [kinds[name.split(".").pop()], read.result.slice(read.result.indexOf(",") + 1)];
    }));
    return out;
  }
  const EMPTY = `app "${t("My app")}"\n\ndisplay\n  screen "${t("Home")}"\n    title: "${t("rio, lovely as ever")}"\n`;
  async function app() {
    if (page_) return { source: page_.source, seed: [] };
    const name = (asked.get("example") ?? asked.get("part") ?? "").replace(/[^a-z_-]/g, "");
    const shared = location.hash.match(/^#code=([\w-]+)$/)?.[1];
    try {
      if (shared) return { source: await decode(shared), seed: [] };
      if (name) return await (await real(`apps/${asked.has("part") ? "part-" : ""}${name}.json`)).json();
    } catch { return { source: EMPTY, seed: [] }; }
    return { source: EMPTY, seed: [] };
  }
  let opened = "";
  const kept = () => { try { return localStorage.getItem(PERSON); } catch { return null; } };
  const real = window.fetch.bind(window);
  const ready = (async () => {
    const [a] = await Promise.all([app(), load()]);
    opened = a.source;
    const sent = await files(a.seed);
    if (a.demo) demo.on = demo.opening = true;
    answer("/start", { "X-Language": tongue.locale }, bytes(JSON.stringify({ source: a.source, seed: dated(a.seed), files: sent, demo: a.demo, on_web: !!page_, tongue: document.documentElement.dataset.tongue ?? tongue.id, kept: page_ && kept() })));
    if (a.demo) demo.opening = false;
    document.body.classList.add("started");
  })();

  // ---- the requests of the page

  const BROKEN = "This stopped the playground. Reload the page to start again.";
  window.fetch = async (path, options = {}) => {
    if (typeof path !== "string" || !path.startsWith("/api/")) return real(path, options);
    await ready;
    const url = new URL(path, "http://rio"), raw = options.body instanceof Blob;
    const body = raw ? new Uint8Array(await options.body.arrayBuffer()) : bytes(options.body ?? "{}");
    let out;
    if (page_ && url.pathname === "/api/state" && !shown) {
      // The address says which screen to open: page.html#prices, or /prices/
      const at = (site ? mine.pages : names(page_.source).map(slug)).indexOf(here());
      if (at > 0) options.headers = { ...options.headers, "X-Screen": String(screen = at) };
    }
    try {
      out = answer(url.pathname, { ...options.headers, name: url.searchParams.get("name") ?? "file" }, body)[1];
    } catch (e) {
      console.error(e);
      out = JSON.stringify({ error: BROKEN });
    }
    if (window.web.heard && !raw) window.web.heard(url.pathname, JSON.parse(text(body)), JSON.parse(typeof out === "string" ? out : text(out)));
    if (page_) follow(typeof out === "string" ? out : text(out));
    return new Response(out, { headers: { "Content-Type": "application/json" } });
  };

  // ---- a page on the web: each screen has an address, so going back and sharing work

  const slug = n => n.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().replace(/[^\p{L}\p{N}]+/gu, "-").replace(/^-|-$/g, "");
  const names = code => [...code.matchAll(/^screen "((?:[^"\\]|\\.)*)"/gm)].map(m => m[1]);
  const place_ = (of, page) => new URL(of.folder + (page && `${page}/`), base);
  const here = () => decodeURIComponent(site ? location.pathname.slice(base.pathname.length).replace(/(index\.html)?$/, "").replace(/\/$/, "").slice(Math.max(0, mine.folder.length)) : location.hash.slice(1));
  let shown = null, screens_ = [];
  function follow(out) {
    const j = JSON.parse(out);
    if (!j.screens) return;
    screens_ = site ? mine.pages : j.screens.map(s => slug(s.name));
    const now = screens_[j.at];
    if (now === shown) return;
    const first = shown === null;
    shown = now;
    const to = site ? place_(mine, now) : `#${now}`;
    // Opened from a folder of the computer, a page can't change its address.
    if (now !== here() && !(first && !j.at)) try { history[first ? "replaceState" : "pushState"](null, "", to); } catch { /* the screen changes anyway */ }
  }
  if (page_) {
    const back = () => {
      const at = Math.max(0, screens_.indexOf(here()));
      if (screens_.length && screens_[at] !== shown) goTo(at);
    };
    addEventListener("popstate", back);
    // What the app does from time to time.
    if (/^every |^ +database:/m.test(page_.source)) ready.then(() => setInterval(() => answer("/tick", {}, bytes("{}")), 1000));
  }

  // Files of the data become addresses the page can show.
  const places = new Map();
  function place(path) {
    if (page_ && path?.startsWith("/asset/")) {
      const at = page_.assets[decodeURIComponent(path.slice(7))] ?? "";
      return site && at ? new URL(at.split("/").map(encodeURIComponent).join("/"), base).href : at;
    }
    if (!path || !/^\/(file|remote)\//.test(path)) return path;
    if (!places.has(path)) {
      const [kind, all] = answer(path);
      if (!kind) return "";
      places.set(path, kind === "url" ? text(all) : URL.createObjectURL(new Blob([all], { type: kind })));
    }
    return places.get(path);
  }

  // Shown inside a page of the site, an app takes the height it needs.
  if (only && !quiet && window.frameElement?.dataset.fit != null) {
    const frame = window.frameElement, least = Number(frame.dataset.fit) || 120, main = document.getElementById("main");
    const fit = () => {
      const last = main.lastElementChild;
      if (last) frame.style.height = `${Math.min(640, Math.max(least, last.getBoundingClientRect().bottom + main.scrollTop + 24))}px`;
    };
    new MutationObserver(fit).observe(main, { childList: true, subtree: true, attributes: true });
    addEventListener("resize", fit);
  }

  /** The page as it is now, so it can be shown before rio arrives: how it looks, and what changes in the dark. */
  function picture() {
    const root = document.documentElement, main = document.getElementById("main"), tabs = document.getElementById("tabs"), was = root.dataset.theme;
    const still = document.head.appendChild(document.createElement("style"));
    still.textContent = "* { transition: none !important; animation: none !important; }";
    const all = [main, ...main.querySelectorAll("*")], LOOK = ["data-on", "data-faint", "data-kept", "style"];
    const see = mode => {
      root.dataset.theme = mode;
      looks.readable();
      return all.map(e => LOOK.map(n => e.getAttribute(n)));
    };
    const only = theme.forced, dark = see(only ?? "dark"), light = see(only ?? "light");
    const up = "../".repeat(location.pathname.slice(base.pathname.length).split("/").length - 1);
    const near = to => to.startsWith(base.href) ? `${up}${to.slice(base.href.length)}` || "./" : to;
    const copied = main.cloneNode(true), copies = [copied, ...copied.querySelectorAll("*")];
    all.forEach((e, i) => {
      const c = copies[i];
      for (const n of ["href", "src"]) if (c.hasAttribute(n)) c.setAttribute(n, near(c.getAttribute(n)));
      // The pages inside this one come later.
      if (c.tagName === "IFRAME") c.removeAttribute("src");
      if (e.tagName === "OPTION") c.toggleAttribute("selected", e.selected);
      if (e.tagName === "INPUT") e.type === "checkbox" ? c.toggleAttribute("checked", e.checked) : e.type !== "password" && c.setAttribute("value", e.value);
    });
    for (const d of copied.querySelectorAll("dialog")) d.remove();
    const out = { cls: [...document.body.classList].filter(c => c !== "started").join(" "), body: copied.outerHTML, tabs: tabs.hidden ? "" : tabs.outerHTML, css: looks.written().replaceAll(base.href, up), root: root.getAttribute("style") ?? "", forced: only,
      dark: copied.querySelectorAll("*").length + 1 === all.length ? dark.flatMap((d, i) => String(d) === String(light[i]) ? [] : [[i, ...d]]) : [] };
    root.dataset.theme = was;
    still.remove();
    looks.readable();
    return out;
  }

  return window.web = { place, picture, drawn: !!document.getElementById("drawn"), quiet, encode, only, code: () => editor.value(), write: code => editor.replace(code), original: () => opened, ready, say: text => told(text),
    /** The title of the page of a screen, when each one has its own. */
    title: at => mine?.titles[at],
    /** The address of a screen, and of a place outside the app. What is in the same site is found from here. */
    at: at => site ? place_(mine, mine.pages[at]).href : page_ && `#${slug(names(page_.source)[at])}`,
    away: to => !page_ || !/^(https?|mailto|tel):/.test(to ?? "") ? null : site?.site && `${to}/`.startsWith(site.site) ? new URL(to.slice(site.site.length), base).href : to,
    /** Opens the same page in another language. */
    speak: tag => {
      const other = site?.tongues[tag];
      if (!other || other === mine) return false;
      location.href = place_(other, other.pages[Math.max(0, mine.pages.indexOf(here()))]).href;
      return true;
    },
    /** The app as files for the web. */
    page: async () => {
      const blank = await (await real("page.html")).text();
      const icon = await (await real("icon.svg")).text();
      return JSON.parse(text(answer("/site", {}, bytes(JSON.stringify({ source: editor.value(), page: blank, icon, language: tongue.id })))[1]));
    } };
})();
// The assistant is part of the program only.
const assistant = { busy: () => false, open: () => false, toggle() {} };
