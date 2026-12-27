"use strict";
// Lets the page of rio run without the program: what it asks for is answered by rio itself, in WebAssembly.
// The address says what to open: ?example=crm, ?part=board or #code=…, and how: &only shows just the app.
const web = (() => {
  const asked = new URLSearchParams(location.search);
  const only = asked.has("only"), quiet = asked.has("quiet");
  document.body.classList.add("web", only ? "only" : "split");
  document.body.classList.toggle("quiet", quiet);
  const bytes = t => new TextEncoder().encode(t), text = b => new TextDecoder().decode(b);
  let rio = null;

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
    if (what === "visit") return void open(body, "_blank", "noopener"), 0n;
    // The code of an app goes on only when the answer arrives, so this request waits for it.
    const r = JSON.parse(body), x = new XMLHttpRequest();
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

  async function load() {
    let made;
    // The pages of the site show many apps, and compile rio only once for all of them.
    try { made = await parent.rioEngine(); } catch { made = await WebAssembly.compile(await (await fetch("rio.wasm")).arrayBuffer()); }
    const imports = {};
    for (const { module, name } of WebAssembly.Module.imports(made)) (imports[module] ??= {})[name] = module === "rio" ? page : none[name];
    rio = (await WebAssembly.instantiate(made, imports)).exports;
    rio._initialize?.();
  }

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
  const decode = async t => text(await through(Uint8Array.from(atob(t.replace(/-/g, "+").replace(/_/g, "/")), c => c.charCodeAt(0)), pack.from("deflate-raw")));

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
  const EMPTY = `app "${t("My app")}"\n\nscreen "${t("Home")}"\n  title: "${t("rio, lovely as ever")}"\n  text: "${t("Change the code and see it here.")}"\n`;
  async function app() {
    const name = (asked.get("example") ?? asked.get("part") ?? "").replace(/[^a-z_-]/g, "");
    const shared = location.hash.match(/^#code=([\w-]+)$/)?.[1];
    try {
      if (shared) return { source: await decode(shared), seed: [] };
      if (name) return await (await real(`apps/${asked.has("part") ? "part-" : ""}${name}.json`)).json();
    } catch { return { source: EMPTY, seed: [] }; }
    return { source: EMPTY, seed: [] };
  }
  let opened = "";
  const real = window.fetch.bind(window);
  const ready = (async () => {
    const [a] = await Promise.all([app(), load()]);
    opened = a.source;
    answer("/start", { "X-Language": tongue.locale }, bytes(JSON.stringify({ source: a.source, seed: dated(a.seed) })));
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
    try {
      out = answer(url.pathname, { ...options.headers, name: url.searchParams.get("name") ?? "file" }, body)[1];
    } catch (e) {
      console.error(e);
      out = JSON.stringify({ error: BROKEN });
    }
    if (window.web.heard && !raw) window.web.heard(url.pathname, JSON.parse(text(body)), JSON.parse(typeof out === "string" ? out : text(out)));
    return new Response(out, { headers: { "Content-Type": "application/json" } });
  };

  // Files of the data become addresses the page can show.
  const places = new Map();
  function place(path) {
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

  return window.web = { place, quiet, encode, only, code: () => editor.value(), write: code => editor.replace(code), original: () => opened, ready };
})();
// The assistant is part of the program only.
const assistant = { busy: () => false, open: () => false, toggle() {} };
