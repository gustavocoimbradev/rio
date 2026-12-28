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
    // Letters smaller than this can't be read.
    if (prop === "font-size" && /^[\d.]+px$/.test(value) && parseFloat(value) < 12) value = "12px";
    if (prop === "font-size" && /^[\d.]+px$/.test(value) && parseFloat(value) > 36) value = `min(${value}, 12vw)`;
    return [prop, value];
  }

  const said = (list, ...names) => list.find(([n]) => names.includes(n.replace(/^(background_color|border_width)$/, x => x.split("_")[0])))?.[1];
  /** What was left unsaid, so a part never looks unfinished: lines close in big letters, and room inside of what has a background. */
  function finish(list, kind) {
    const more = [], text = kind === "text", put = (...rule) => more.push(rule);
    const size = parseFloat(said(list, "size", "font_size"));
    if (text && size && /^[\d.]+(px)?$/.test(String(said(list, "size", "font_size"))) && said(list, "line_height") == null) {
      put("line_height", size >= 40 ? 1.1 : size >= 26 ? 1.2 : size >= 19 ? 1.35 : 1.5);
      if (size >= 26 && said(list, "letter_spacing") == null) put("letter_spacing", "-0.02em");
    }
    const filled = [said(list, "background"), said(list, "border")].some(v => v != null && !/^(none|transparent|no|false|0.*)$/.test(String(v)));
    if (filled && (text || kind === "layout") && !list.some(([n]) => /^(padding|width|height|aspect_ratio)/.test(n))) put("padding", text ? "10px 14px" : "18px 20px");
    if (filled && (text || kind === "layout") && !list.some(([n]) => /radius/.test(n))) put("radius", "var(--radius, 9px)");
    if (text && /^center$/.test(said(list, "align", "text_align")) && !list.some(([n]) => /^margin/.test(n))) put("margin_inline", "auto");
    if (kind === "layout" && /auto/.test(said(list, "margin")) && said(list, "width") == null) put("width", "100%");
    if (kind === "layout" && said(list, "width") != null && !list.some(([n]) => /^(grow|flex)/.test(n))) put("flex", "0 1 auto");
    // Columns of a fixed width don't fit on a narrow window.
    if (/px.*fr|fr.*px/.test(said(list, "columns")) && !/auto-fi/.test(said(list, "columns")) && said(list, "phone_columns") == null) put("phone_columns", "minmax(0, 1fr)");
    return [...more, ...list];
  }

  function apply(list, kind) {
    if (!list?.length) return "";
    const key = kind + JSON.stringify(list);
    if (known.has(key)) return known.get(key);
    const cls = `look${known.size}`;
    known.set(key, cls);
    // Written three times to win over the default look.
    const me = `.${cls}.${cls}.${cls}`;
    for (const [full, value] of finish(list, kind)) {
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

  const brush = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  /** Red, green, blue and how solid it is. */
  function rgba(color) {
    brush.clearRect(0, 0, 1, 1);
    brush.fillStyle = "#fff";
    brush.fillStyle = color;
    brush.fillRect(0, 0, 1, 1);
    return [...brush.getImageData(0, 0, 1, 1).data];
  }
  function light(color) {
    const [r, g, b] = (Array.isArray(color) ? color : rgba(color)).map(c => (c / 255) ** 2.2);
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  }
  /** Whether white or black text reads better on a color. */
  const isDark = color => light(color) < 0.36;
  const contrast = (a, b) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
  /** The color behind what is written on an element with a background, or nothing when it can't be known. */
  function behind(style) {
    const image = style.backgroundImage;
    if (image !== "none") {
      const colors = image.includes("url(") ? [] : (image.match(/(?:rgba?|color|oklab|oklch|hsla?)\([^()]*\)/g) ?? []).map(rgba).filter(c => c[3] > 200);
      return colors.length ? [0, 1, 2].map(i => colors.reduce((sum, c) => sum + c[i], 0) / colors.length) : null;
    }
    const color = rgba(style.backgroundColor);
    return color[3] > 140 ? color.slice(0, 3) : undefined;
  }
  /** Nothing is written in a color that can't be read on what is behind it. */
  function readable() {
    const places = new Map(), root = rgba(getComputedStyle(document.body).backgroundColor);
    const under = e => { for (; e; e = e.parentElement) if (places.has(e)) return places.get(e); return root; };
    for (const e of $("main").querySelectorAll("[data-on]")) { delete e.dataset.on; e.style.removeProperty("--here"); }
    for (const e of $("main").querySelectorAll("[data-faint]")) { delete e.dataset.faint; e.style.removeProperty("color"); }
    for (const e of $("main").querySelectorAll("[data-kept]")) { delete e.dataset.kept; e.style.removeProperty("background-color"); }
    for (const e of [$("main"), ...$("main").querySelectorAll("[class*=look], .p-box, .numbers > section")]) {
      if (e.matches("img, video, input, select, textarea")) continue;
      const style = getComputedStyle(e), own = behind(style);
      if (own !== undefined) places.set(e, own);
      if (own && e !== $("main")) {
        const dark = isDark(own);
        if (contrast(light(own), light(style.getPropertyValue("--ink"))) < 4.5 && !e.matches("button")) {
          e.style.setProperty("--here", `rgb(${own.map(Math.round)})`);
          const was = style.backgroundColor;
          e.dataset.on = dark ? "dark" : "light";
          // The colors inside changed, not the one it was given.
          if (style.backgroundColor !== was) { e.dataset.kept = ""; e.style.backgroundColor = was; }
        }
      }
      const at = under(e);
      if (!at || !/(^| )look/.test(e.className)) continue;
      if (contrast(light(at), light(getComputedStyle(e).color)) < 2.6) {
        e.dataset.faint = "";
        e.style.color = isDark(at) ? "#fff" : "#1b1a18";
      }
    }
  }
  /** Everything apply() wrote, as the text of a style. */
  const written = () => [...sheet.cssRules].map(r => r.cssText).join("\n");
  new MutationObserver(() => { readable(); setTimeout(readable, 260); }).observe(document.documentElement, { attributeFilter: ["data-theme"] });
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
    // One color is enough: the others that go with it are made from it.
    const base = t.background, ink = t.text && (!base || contrast(light(base), light(t.text)) >= 4.5) ? t.text : base ? (isDark(base) ? "#f3f1ec" : "#1b1a18") : null;
    if (ink) root.setProperty("--ink", ink);
    if (base) {
      if (!t.panel) root.setProperty("--panel", isDark(base) ? `color-mix(in srgb, ${base} 91%, #fff)` : `color-mix(in srgb, ${base} 25%, #fff)`);
      if (!t.line) root.setProperty("--line", `color-mix(in srgb, ${base} 86%, ${ink})`);
      if (!t.muted) root.setProperty("--soft", `color-mix(in srgb, ${base} 34%, ${ink})`);
    }
    if (t.radius != null) root.setProperty("--radius", typeof t.radius === "number" ? `${t.radius}px` : t.radius);
    if (t.font) root.setProperty("--font", t.font.asset ? family(t.font.asset) : t.font);
    if (t.size) root.setProperty("--size", typeof t.size === "number" ? `${t.size}px` : t.size);
    if (t.width) root.setProperty("--width", typeof t.width === "number" ? `${t.width}px` : t.width);
    theme.forced = t.mode ?? (t.background || t.panel ? (isDark(t.background ?? t.panel) ? "dark" : "light") : null);
    theme.apply();
    document.body.dataset.tabs = [false, "no", "hidden", "none"].includes(t.tabs) ? "no" : t.tabs ?? "top";
  }
  return { written, apply, readable, theme: setTheme };
})();

// ---- changing only what is different

const COPY = new Set(["open"]);
function patch(old, now) {
  old._line = now._line;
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

/** Whether the app itself says the room between the parts. */
const gapped = css => css?.some(([n]) => /^(gap|row_gap|display|direction|flex_direction)$/.test(n));

/** Texts in Markdown: headings, lists, tables, code, links, bold and italic. Everything in them is only text, never HTML. */
const markdown = (() => {
  const INLINE = /`([^`]+)`|\[((?:[^\]`]|`[^`]*`)+)\]\(([^)\s]+)\)|\*\*(.+?)\*\*|\*([^*\s](?:[^*]*[^*\s])?)\*/;
  function link(text, to) {
    const at = S.screens?.findIndex(s => s.name === to) ?? -1, inside = to.startsWith("#");
    if (at < 0 && !inside && !/^(https?|mailto|tel):/.test(to)) return el("span", {}, ...inline(text));
    const out = window.web?.away?.(to);
    return el("a", { href: inside ? to : (at < 0 ? out : window.web?.at?.(at)) ?? "#", onclick: e => {
      e.stopPropagation();
      if (e.ctrlKey || e.metaKey || e.shiftKey || out) return;
      if (inside && window.rioSite) return;
      e.preventDefault();
      if (inside) document.getElementById(to.slice(1))?.scrollIntoView({ behavior: "smooth" });
      else if (at < 0) call("/api/visit", { url: to });
      else goTo(at);
    } }, ...inline(text));
  }
  function inline(text) {
    const out = [];
    for (let m; (m = text.match(INLINE)); text = text.slice(m.index + m[0].length)) {
      if (m.index) out.push(text.slice(0, m.index));
      out.push(m[1] != null ? el("code", {}, m[1]) : m[2] != null ? link(m[2], m[3]) : m[4] != null ? el("strong", {}, ...inline(m[4])) : el("em", {}, ...inline(m[5])));
    }
    return text ? [...out, text] : out;
  }
  const name = text => text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().replace(/[^\p{L}\p{N}]+/gu, "-").replace(/^-|-$/g, "");
  const cells = l => l.trim().replace(/^\||\|$/g, "").split(/(?<!\\)\|/).map(c => c.trim().replaceAll("\\|", "|"));
  return text => {
    const out = [], lines = text.split("\n"), used = new Set();
    const START = /^\s*(```|#{1,4} |\||- |\d+\. |> |---+\s*$)/;
    for (let i = 0; i < lines.length;) {
      const l = lines[i].trim(), take = rule => { const all = []; while (i < lines.length && rule.test(lines[i])) all.push(lines[i++]); return all; };
      if (!l) i++;
      else if (l.startsWith("```")) {
        const code = [];
        for (i++; i < lines.length && !lines[i].trim().startsWith("```"); i++) code.push(lines[i]);
        i++;
        const painted = l === "```rio" ? paintCode(code.join("\n")).flatMap((p, k) => k ? ["\n", ...p] : p) : [code.join("\n")];
        out.push(el("pre", {}, el("code", {}, ...painted)));
      } else if (/^#{1,4} /.test(l)) {
        const [, marks, said] = l.match(/^(#+) (.+)/), kids = inline(said), e = el(`h${marks.length}`, {}, ...kids);
        const id = name(e.textContent);
        if (id && !used.has(id)) { used.add(id); e.id = id; }
        out.push(e);
        i++;
      } else if (l.startsWith("|")) {
        const rows = take(/^\s*\|/).map(cells), ruled = rows[1]?.every(c => /^:?-+:?$/.test(c));
        const head = ruled && rows[0].some(Boolean) ? [el("thead", {}, el("tr", {}, ...rows[0].map(c => el("th", {}, ...inline(c)))))] : [];
        out.push(el("div", { class: "p-lines" }, el("table", {}, ...head, el("tbody", {}, ...rows.slice(ruled ? 2 : 0).map(r => el("tr", {}, ...r.map(c => el("td", {}, ...inline(c)))))))));
      } else if (/^- /.test(l)) out.push(el("ul", {}, ...take(/^\s*- /).map(x => el("li", {}, ...inline(x.replace(/^\s*- /, ""))))));
      else if (/^\d+\. /.test(l)) out.push(el("ol", {}, ...take(/^\s*\d+\. /).map(x => el("li", {}, ...inline(x.replace(/^\s*\d+\. /, ""))))));
      else if (l.startsWith("> ")) out.push(el("blockquote", {}, ...inline(take(/^\s*> /).map(x => x.trim().slice(2)).join(" "))));
      else if (/^---+$/.test(l)) { out.push(el("hr", {})); i++; }
      else {
        const all = [lines[i++].trim()];
        while (i < lines.length && lines[i].trim() && !START.test(lines[i])) all.push(lines[i++].trim());
        out.push(el("p", {}, ...inline(all.join(" "))));
      }
    }
    return out;
  };
})();

const parts = {
  text(n) {
    if (n.tag === "code") return el("pre", { class: "p-code" }, n.text);
    if (n.tag === "markdown") {
      const e = el("div", { class: "p-markdown" }, ...markdown(n.text));
      e._sig = `markdown${n.text}`;
      return e;
    }
    return el({ title: "h1", subtitle: "h2" }[n.tag] ?? "p", { class: `p-${n.tag}` }, n.text);
  },
  media(n) {
    const e = !n.src ? el("div", { class: "p-nothing", "aria-hidden": "true" }) : n.kind === "image" ? el("img", { src: n.src, alt: "", class: "p-image" })
      : el(n.kind, { src: n.src, controls: true, preload: "metadata", class: `p-${n.kind}` });
    e._sig = `${n.kind}${n.src}`;
    return e;
  },
  link: n => el("a", { href: (n.go != null ? window.web?.at?.(n.go) : window.web?.away?.(n.url)) ?? "#", class: "p-link", onclick: e => {
    // On the web, a link to another place is a common link.
    if (e.ctrlKey || e.metaKey || e.shiftKey || (n.go == null && window.web?.away?.(n.url))) return;
    e.preventDefault();
    if (n.go != null) goTo(n.go);
    else call("/api/use", { act: n.visit });
  } }, n.text),
  /** Another page inside this one, only on the web. In a window it is a link. */
  frame(n) {
    const to = window.web?.away?.(n.src);
    const e = to ? el("iframe", { class: "p-frame", loading: "lazy", title: new URL(to).hostname, src: to })
      : el("a", { href: "#", class: "p-frame p-link", onclick: x => { x.preventDefault(); call("/api/use", { act: n.visit }); } }, n.src);
    e._sig = `frame${n.src}`;
    return e;
  },
  dark() {
    const e = el("button", { type: "button", class: "p-dark", "aria-label": t("Light or dark"), title: t("Light or dark"),
      onclick: x => { x.stopPropagation(); theme.set(document.documentElement.dataset.theme === "dark" ? "light" : "dark"); } });
    e.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zm0 2v14a7 7 0 0 1 0-14z"/></svg>';
    e._sig = "dark";
    return e;
  },
  languages(n) {
    const name = tag => { const w = new Intl.DisplayNames([tag], { type: "language" }).of(tag); return w[0].toUpperCase() + w.slice(1); };
    const e = el("select", { class: "p-input p-languages", "aria-label": t("Language"), onchange: x => {
      if (window.web?.speak?.(x.target.value)) return;
      call("/api/tongue", { tongue: x.target.value });
    } }, ...n.all.map(tag => el("option", { value: tag, lang: tag }, name(tag))));
    e.value = n.now;
    e._sig = `languages${n.now}${n.all}`;
    return e;
  },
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
    const e = field({ type: n.kind === "area" ? null : n.hide || /password|senha|contraseña/i.test(n.hint ?? "") ? "password" : "text", inputmode: n.number ? "decimal" : null });
    e.value = n.value;
    e._sent = n.value;
    return e;
  },
  layout(n, key) {
    const e = el("div", { class: `p-${n.kind}` }, ...drawAll(n.kids ?? [], key, n.kind === "box" && !gapped(n.css)));
    if (!gapped(n.css)) e.classList.add("flow");
    if (n.columns) {
      const small = n.columns > 1 && n.kids?.some(k => !["button", "text"].includes(k.t));
      e.classList.add(looks.apply([["columns", n.columns], ...(small ? [["phone_columns", "repeat(auto-fit, minmax(min(210px, 100%), 1fr))"]] : [])], "layout"));
    }
    return e;
  },
  dialog(n, key) {
    const shut = () => call("/api/use", { set: n.on, value: false });
    const e = el("dialog", { class: "p-dialog", oncancel: x => { x.preventDefault(); shut(); } }, cross(shut),
      n.title && el("h2", {}, n.title), ...drawAll(n.kids, key, true));
    return e;
  },
  form(n) {
    const r = n.id != null ? find(n.data, n.id) : null;
    if (r ? r.can.change === false : !S.data[n.data].add) return el("p", { class: "p-text" }, t("You don't have permission to do this."));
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
    const { act, css, line, ...rest } = n;
    e._sig = `${key}${JSON.stringify(rest)}${n.data ? version : ""}`;
  }
  e._part = n.t;
  // The line of the code it comes from.
  e._line = n.line;
  if (n.css?.length) e.classList.add(looks.apply(n.css, n.t === "layout" || n.t === "text" ? n.t : ""));
  if (n.act != null && n.t !== "button" && n.t !== "input") {
    e.classList.add("p-acts");
    (e._on ??= {}).onclick = e.onclick = x => { if (!x.target.closest("button, a, input, select, textarea, label") || x.target === e) use(() => n.act); };
    e._on.onkeydown = e.onkeydown = x => { if (x.target === e && x.key === "Enter") use(() => n.act); };
    e.tabIndex = 0;
    e.setAttribute("role", "button");
  }
  return e;
}
/** Numbers and charts that come together share a row, and so do buttons when nothing else places them. */
function drawAll(nodes, key, loose) {
  const out = [];
  let row, last;
  nodes.forEach((n, i) => {
    const e = drawOne(n, `${key}.${i}`);
    const near = loose && n.t === "button" && [nodes[i - 1], nodes[i + 1]].some(x => x?.t === "button");
    if (n.t !== "number" && n.t !== "chart" && !near) {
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
  const own = gapped(s.css);
  if (!own) main.classList.add("flow");
  main.toggleAttribute("data-own", !!s.css?.some(([n]) => /^(max_)?width$|^display$|^padding/.test(n)));
  const kids = drawAll(s.nodes, String(screen), !own);
  // A different screen starts from nothing.
  if (main._screen !== screen || main._parts !== true) main.replaceChildren(...kids);
  else morph(main, kids);
  main._screen = screen;
  main._parts = true;
  looks.readable();
  for (const d of main.querySelectorAll("dialog.p-dialog:not([open])")) present(d);
}
