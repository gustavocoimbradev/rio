"use strict";
// Draws the parts of a screen, and changes only what is different from before.

const looks = (() => {
  const sheet = new CSSStyleSheet();
  document.adoptedStyleSheets = [sheet];
  const known = new Map();
  const PLAIN = /^(opacity|order|z-index|flex|flex-grow|flex-shrink|font-weight|line-height|zoom|scale|orphans|widows|column-count|columns|aspect-ratio|grid-(row|column|area)(-start|-end)?|animation-iteration-count)$/;
  const COLORS = { accent: "--amber", panel: "--panel", ink: "--ink", muted: "--soft", line: "--line", danger: "--danger", highlight: "--amber-bg", page: "--bg" };
  const SHORT = { size: "font-size", weight: "font-weight", radius: "border-radius", font: "font-family", rows: "grid-template-rows",
    justify: "justify-content", grow: "flex-grow", wrap: "flex-wrap", direction: "flex-direction", x: "left", y: "top" };
  const WHEN = { hover: (s, o) => `${s}:hover${o}`, focus: (s, o) => `${s}:focus-within${o}`, active: (s, o) => `${s}:active${o}`,
    dark: (s, o) => `:root[data-theme=dark] ${s}${o}` };
  const family = name => {
    const id = `f-${name.replace(/\W/g, "-")}`;
    if (![...document.fonts].some(f => f.family === id)) {
      const f = new FontFace(id, `url("/asset/${name}")`);
      document.fonts.add(f);
      f.load().catch(() => {});
    }
    return `"${id}", system-ui, sans-serif`;
  };

  /** Any CSS property works. A few have shorter names, and colors of the theme can be used by name. */
  function read(name, value, kind) {
    let prop = SHORT[name] ?? name.replaceAll("_", "-");
    const yes = value === true || value === "yes", no = value === false || value === "no";
    if (name === "bold") return ["font-weight", no ? "400" : "700"];
    if (name === "italic") return ["font-style", no ? "normal" : "italic"];
    if (name === "underline") return ["text-decoration", no ? "none" : "underline"];
    if (name === "scroll") return ["overflow", no ? "hidden" : "auto"];
    if (name === "align") prop = kind === "layout" ? "align-items" : "text-align";
    if (name === "columns") [prop, value] = ["grid-template-columns", typeof value === "number" ? `repeat(${value}, minmax(0, 1fr))` : value];
    if (name === "shadow") [prop, value] = ["box-shadow", yes ? "0 6px 22px #0002" : no ? "none" : value];
    if (value?.asset) {
      if (prop === "font-family") return [prop, family(value.asset)];
      value = `url("/asset/${value.asset}")${prop === "background" ? " center / cover" : ""}`;
    } else if (typeof value === "number") value = PLAIN.test(prop) ? String(value) : `${value}px`;
    else if (typeof value === "boolean") value = prop === "flex-wrap" ? (yes ? "wrap" : "nowrap") : yes ? "1" : "0";
    else value = String(value).replace(/(?<![\w-])(accent|panel|ink|muted|line|danger|highlight|page)(?![\w-])/g, c => `var(${COLORS[c]})`);
    return [prop, value];
  }

  function apply(list, kind) {
    if (!list?.length) return "";
    const key = kind + JSON.stringify(list);
    if (known.has(key)) return known.get(key);
    const cls = `look${known.size}`;
    known.set(key, cls);
    // Written three times to win over the default look.
    const me = `.${cls}.${cls}.${cls}`;
    for (const [full, value] of list) {
      const [, when, name] = full.match(/^(?:(hover|focus|active|dark|phone)_)?(.+)$/);
      const [prop, text] = read(name, value, kind);
      const rule = when === "phone" ? `@media (max-width: 700px) { ${me}${me} {} }` : `${when ? WHEN[when](me, me) : me} {}`;
      const made = sheet.cssRules[sheet.insertRule(rule, sheet.cssRules.length)];
      const style = (made.cssRules?.[0] ?? made).style;
      style.setProperty(prop, text);
      if (!style.length) editor.note(t("\"{}\" doesn't work with the value \"{}\"", full, typeof value === "object" ? value.asset : value), "bad");
    }
    return cls;
  }

  const brush = document.createElement("canvas").getContext("2d");
  /** Whether white or black text reads better on a color. */
  function isDark(color) {
    brush.fillStyle = "#fff";
    brush.fillStyle = color;
    brush.fillRect(0, 0, 1, 1);
    const [r, g, b] = [...brush.getImageData(0, 0, 1, 1).data].map(c => (c / 255) ** 2.2);
    return 0.2126 * r + 0.7152 * g + 0.0722 * b < 0.36;
  }
  const VARS = { accent: ["--amber", "--mark"], background: ["--bg"], panel: ["--panel"], text: ["--ink"], muted: ["--soft"], line: ["--line"],
    danger: ["--danger"], button: ["--button"], button_text: ["--button-ink"], highlight: ["--amber-bg"] };
  let last = "";
  function setTheme(t) {
    const now = JSON.stringify(t);
    if (now === last) return;
    last = now;
    const root = document.documentElement.style;
    for (const v of [...root].filter(v => v.startsWith("--"))) root.removeProperty(v);
    for (const [name, vars] of Object.entries(VARS)) if (t[name]) for (const v of vars) root.setProperty(v, t[name]);
    if (t.accent && !t.button) {
      root.setProperty("--button", t.accent);
      root.setProperty("--button-ink", isDark(t.accent) ? "#fff" : "#1b1a18");
    } else if (t.button && !t.button_text) root.setProperty("--button-ink", isDark(t.button) ? "#fff" : "#1b1a18");
    if (t.radius != null) root.setProperty("--radius", typeof t.radius === "number" ? `${t.radius}px` : t.radius);
    if (t.font) root.setProperty("--font", t.font.asset ? family(t.font.asset) : t.font);
    if (t.size) root.setProperty("--size", typeof t.size === "number" ? `${t.size}px` : t.size);
    if (t.width) root.setProperty("--width", typeof t.width === "number" ? `${t.width}px` : t.width);
    theme.forced = t.mode ?? (t.background || t.panel ? (isDark(t.background ?? t.panel) ? "dark" : "light") : null);
    theme.apply();
    document.body.dataset.tabs = [false, "no", "hidden", "none"].includes(t.tabs) ? "no" : t.tabs ?? "top";
  }
  return { apply, theme: setTheme };
})();

// ---- changing only what is different

const COPY = new Set(["open"]);
function patch(old, now) {
  if (old._sig !== undefined && old._sig === now._sig) {
    old.className = now.className;
    return;
  }
  for (const { name } of [...old.attributes]) if (!now.hasAttribute(name) && !COPY.has(name)) old.removeAttribute(name);
  for (const { name, value } of now.attributes) if (old.getAttribute(name) !== value) old.setAttribute(name, value);
  for (const k of Object.keys(old._on ?? {})) if (!now._on?.[k]) old[k] = null;
  for (const [k, f] of Object.entries(now._on ?? {})) old[k] = f;
  old._on = now._on;
  if (now._value !== undefined) {
    // What is being typed stays, unless the app itself changed it.
    const typing = document.activeElement === old && now._value === old._sent;
    if (old.type === "checkbox") old.checked = now._value === true;
    else if (!typing && !old._waiting && old.value !== now._value) old.value = now._value;
    if (!old._waiting) old._sent = now._value;
  }
  morph(old, [...now.childNodes]);
  if (old.nodeName === "SELECT" && now._value !== undefined) old.value = now._value;
}
const alike = (a, b) => a.nodeType === b.nodeType && a.nodeName === b.nodeName && a._part === b._part && a.type === b.type;
function morph(parent, kids) {
  kids.forEach((now, i) => {
    const old = parent.childNodes[i];
    if (!old) parent.append(now);
    else if (now.nodeType === 3 && old.nodeType === 3) { if (old.data !== now.data) old.data = now.data; }
    else if (alike(old, now) && (now._sig === undefined) === (old._sig === undefined) && (now._sig === undefined || now._sig === old._sig)) patch(old, now);
    else {
      const searching = old.contains?.(document.activeElement) && document.activeElement.type === "search" && document.activeElement.selectionStart;
      old.replaceWith(now);
      const field = typeof searching === "number" && now.querySelector?.("input[type=search]");
      if (field) { field.focus(); field.setSelectionRange(searching, searching); }
    }
  });
  while (parent.childNodes.length > kids.length) parent.lastChild.remove();
}

// ---- the parts

// Changes go in the order they were typed, and all of them before a button works.
let queue = Promise.resolve();
const waiting = new Set();
const later = f => queue = queue.then(f, f);
function typed(field, on, act) {
  field._waiting = true;
  waiting.add(field);
  clearTimeout(field._timer);
  const go = () => {
    clearTimeout(field._timer);
    if (!waiting.delete(field)) return;
    const value = field.type === "checkbox" ? field.checked : field.value;
    field._waiting = false;
    field._sent = value;
    later(() => call("/api/use", { set: on(), act: act?.(), value }));
  };
  field._go = go;
  field._timer = setTimeout(go, 150);
}
async function use(act, button) {
  for (const f of [...waiting]) f._go();
  await queue;
  if (button) button.disabled = true;
  await call("/api/use", { act: act() });
  if (button?.isConnected) button.disabled = false;
}

const parts = {
  text(n) {
    if (n.tag === "code") return el("pre", { class: "p-code" }, n.text);
    return el({ title: "h1", subtitle: "h2" }[n.tag] ?? "p", { class: `p-${n.tag}` }, n.text);
  },
  media(n) {
    const e = !n.src ? el("div", { class: "p-nothing", "aria-hidden": "true" }) : n.kind === "image" ? el("img", { src: n.src, alt: "", class: "p-image" })
      : el(n.kind, { src: n.src, controls: true, preload: "metadata", class: `p-${n.kind}` });
    e._sig = `${n.kind}${n.src}`;
    return e;
  },
  link: n => el("a", { href: "#", class: "p-link", onclick: e => {
    e.preventDefault();
    if (n.go != null) goTo(n.go);
    else call("/api/use", { act: n.visit });
  } }, n.text),
  button: n => el("button", { type: "button", class: "main-button p-button", onclick: e => { e.stopPropagation(); use(() => n.act, e.currentTarget); } }, n.text),
  input(n) {
    const field = props => {
      const now = () => n.on, act = n.act == null ? undefined : () => n.act;
      const instant = n.kind === "check" || n.kind === "select";
      const e = el(n.kind === "area" ? "textarea" : n.kind === "select" ? "select" : "input", { placeholder: n.hint, "aria-label": n.hint, class: "p-input", autocomplete: "off",
        [instant ? "onchange" : "oninput"]: x => { typed(x.target, now, instant ? act : undefined); if (instant) x.target._go(); },
        onkeydown: act && !instant && (x => {
          if (x.key !== "Enter" || x.isComposing || (n.kind === "area" && x.shiftKey)) return;
          x.preventDefault();
          use(act);
        }), ...props });
      e._value = n.value;
      return e;
    };
    if (n.kind === "check") {
      const e = field({ type: "checkbox", checked: n.value === true, placeholder: null });
      return el("label", { class: "check p-check" }, el("span", {}, n.hint ?? ""), e);
    }
    if (n.kind === "select") {
      const known = n.options.some(([v]) => v === n.value);
      const e = field({ placeholder: null });
      e.append(...(known ? [] : [el("option", { value: n.value }, n.value || n.hint || t("Choose"))]), ...n.options.map(([v, t]) => el("option", { value: v }, t)));
      e.value = n.value;
      return e;
    }
    if (n.kind === "upload") {
      const e = fileInput("file", n.value, {}, v => call("/api/use", { set: n.on, act: n.act, value: v }));
      return e;
    }
    const e = field({ type: n.kind === "area" ? null : /password/i.test(n.hint ?? "") ? "password" : "text", inputmode: n.number ? "decimal" : null });
    e.value = n.value;
    e._sent = n.value;
    return e;
  },
  layout(n, key) {
    const e = el("div", { class: `p-${n.kind}` }, ...drawAll(n.kids ?? [], key));
    if (n.columns) e.classList.add(looks.apply([["columns", n.columns]], "layout"));
    return e;
  },
  dialog(n, key) {
    const e = el("dialog", { class: "p-dialog", oncancel: x => { x.preventDefault(); call("/api/use", { set: n.on, value: false }); } },
      n.title && el("h2", {}, n.title), ...drawAll(n.kids, key));
    return e;
  },
  form(n) {
    const r = n.id != null ? find(n.data, n.id) : null;
    const make = () => {
      const f = form(n.data, r ? r.values : blank(n.data), async values => {
        if (!await call("/api/save", { data: n.data, id: n.id, values })) return;
        say(t("Saved"));
        if (!r && f.isConnected) f.replaceWith(make());
      }, [el("button", { class: "main-button", type: "submit" }, r ? t("Save") : t("Add {}", words(n.data)))]);
      f._sig = `form${n.data}${n.id ?? ""}${r ? JSON.stringify(r.values) : ""}`;
      f._part = "form";
      f.className = "p-form";
      return f;
    };
    return make();
  },
};

function drawOne(n, key) {
  const make = parts[n.t];
  let e;
  if (make) e = make(n, key);
  else {
    e = el("section", {}, ...blocks[n.t](n, key));
    // Lists look at every record of their data, and at the ones those point to.
    const { act, css, ...rest } = n;
    e._sig = `${key}${JSON.stringify(rest)}${n.data ? version : ""}`;
  }
  e._part = n.t;
  if (n.css?.length) e.classList.add(looks.apply(n.css, n.t === "layout" ? "layout" : ""));
  if (n.act != null && n.t !== "button" && n.t !== "input") {
    e.classList.add("p-acts");
    (e._on ??= {}).onclick = e.onclick = x => { if (!x.target.closest("button, a, input, select, textarea, label") || x.target === e) use(() => n.act); };
    e._on.onkeydown = e.onkeydown = x => { if (x.target === e && x.key === "Enter") use(() => n.act); };
    e.tabIndex = 0;
    e.setAttribute("role", "button");
  }
  return e;
}
/** Numbers and charts that come together share a row. */
function drawAll(nodes, key) {
  const out = [];
  let row, last;
  nodes.forEach((n, i) => {
    const e = drawOne(n, `${key}.${i}`);
    if (n.t !== "number" && n.t !== "chart") {
      last = null;
      out.push(e);
      return;
    }
    if (last !== n.t) {
      out.push(row = el("div", { class: `row ${n.t}s` }));
      row._part = `row ${n.t}`;
    }
    last = n.t;
    row.append(e);
  });
  return out;
}

let version = 0, seen = null;
function drawScreen(s) {
  if (seen !== S.records) { seen = S.records; version++; }
  const main = $("main");
  main.className = looks.apply(s.css, "layout");
  const kids = drawAll(s.nodes, String(screen));
  // A different screen starts from nothing.
  if (main._screen !== screen || main._parts !== true) main.replaceChildren(...kids);
  else morph(main, kids);
  main._screen = screen;
  main._parts = true;
  for (const d of main.querySelectorAll("dialog.p-dialog:not([open])")) d.showModal();
}
