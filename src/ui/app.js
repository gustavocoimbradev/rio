"use strict";
const $ = id => document.getElementById(id);
let S = null, screen = 0, queries = {};

function el(tag, props = {}, ...kids) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (v == null || v === false) continue;
    if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
    else if (k === "class") e.className = v;
    else if (k === "value") e.value = v;
    else e.setAttribute(k, v === true ? "" : v);
  }
  e.append(...kids.filter(k => k != null && k !== false));
  return e;
}
const words = n => n.replaceAll("_", " ");
const label = n => (n[0].toUpperCase() + n.slice(1)).replaceAll("_", " ");
const fold = t => t.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
const num = n => new Intl.NumberFormat(undefined, { minimumFractionDigits: Number.isInteger(n) ? 0 : 2, maximumFractionDigits: 2 }).format(n);
const fieldsOf = data => S.data[data].fields.filter(f => f.kind !== "many");
const find = (data, id) => S.records[data].find(r => r.id === id);
const kindOf = (data, name) => S.data[data].fields.find(f => f.name === name)?.kind;
function rows(b) {
  const all = new Map(S.records[b.data].map(r => [r.id, r]));
  return b.ids.map(id => all.get(id));
}
function today(d = new Date()) {
  return [d.getFullYear(), String(d.getMonth() + 1).padStart(2, "0"), String(d.getDate()).padStart(2, "0")].join("-");
}
function show(data, r, name) {
  const v = r.values[name] ?? r.calcs[name];
  if (v == null || v === "") return "";
  if (name in r.numbers) return num(r.numbers[name]);
  if (kindOf(data, name) === "check") return v === "yes" ? "✓" : "";
  if (typeof v === "boolean") return v ? "Yes" : "No";
  if (typeof v === "number") return num(v);
  if (/^\d{4}-\d{2}-\d{2}$/.test(v)) {
    const [y, m, d] = v.split("-").map(Number);
    return new Date(y, m - 1, d).toLocaleDateString();
  }
  return monthName(v);
}
// Months are kept as "2026-12".
const monthName = v => /^\d{4}-\d{2}$/.test(v)
  ? new Date(v.slice(0, 4), v.slice(5) - 1, 1).toLocaleDateString(undefined, { month: "short", year: "numeric" }) : v;
const title = (data, r) => show(data, r, fieldsOf(data)[0].name) || `Untitled ${words(data)}`;

let hide;
function say(text, bad) {
  $("message").textContent = text;
  $("message").className = bad ? "bad" : "";
  $("message").hidden = false;
  clearTimeout(hide);
  hide = setTimeout(() => $("message").hidden = true, 6000);
}
const complain = text => say(text, true);
function ask(text, yes) {
  return new Promise(done => {
    const d = $("ask");
    let answer = false;
    d.replaceChildren(el("p", {}, text), el("div", { class: "actions" },
      el("button", { class: "plain", onclick: () => d.close() }, "Cancel"),
      el("button", { class: "main-button", onclick: () => { answer = true; d.close(); } }, yes)));
    d.onclose = () => done(answer);
    d.showModal();
  });
}
async function call(path, body) {
  try {
    const res = await fetch(path, body && { method: "POST", headers: { "X-Nyx": "1" }, body: body instanceof Blob ? body : JSON.stringify(body) });
    const json = await res.json();
    if (json.error) throw new Error(json.error);
    S = json;
    draw();
    editor.follow();
    return true;
  } catch (e) {
    complain(e instanceof TypeError ? "Nyx is not running. Start it again." : e.message);
    return false;
  }
}

function choose() {
  $("tabs").replaceChildren();
  $("main").replaceChildren(el("div", { class: "choose" },
    el("h2", {}, "Is this an app you already use?"),
    el("p", { class: "note" }, "There is data on this computer that may belong to it. Nothing is deleted, whatever you choose."),
    ...S.choices.map((c, i) => el("button", { class: "card", onclick: () => call("/api/choose", { choice: i }) },
      el("b", {}, `Yes, use the data from ${c.name}`),
      el("span", {}, `${c.records} ${c.records === 1 ? "record" : "records"}, last used ${new Date(c.used).toLocaleDateString()}`),
      el("span", {}, c.file))),
    el("button", { class: "card", onclick: () => call("/api/choose", { choice: null }) },
      el("b", {}, "No, start empty"), el("span", {}, "This is a different app"))));
}

// ---- the top bar
const native = !!window.ipc;
const tell = what => window.ipc.postMessage(what);
document.body.classList.toggle("native", native);

async function restore() {
  if (!await ask("Replace the current data with a copy you saved before?\n\nThe current data is kept in the data folder.", "Choose the copy")) return;
  if (native) tell("restore");
  else $("file").click();
}
$("file").onchange = async e => {
  const picked = e.target.files[0];
  if (picked && await call("/api/restore", picked)) say("Copy restored. The previous data was kept in the data folder.");
  e.target.value = "";
};
async function share() {
  if (editor.dirty() && !await ask("The code has changes that aren't saved. The program will use the last saved version.", "Continue")) return;
  if (await ask("This creates a program for Windows with this app inside. Whoever gets it can open it without installing anything.\n\nYour data does not go with it.", "Choose where to save")) tell("share");
}
// The window asks before closing when there is code to save.
async function closing() {
  if (!editor.dirty() || await ask("The code has changes that aren't saved. Close anyway?", "Close without saving")) tell("quit");
}
function about() {
  const d = $("dialog");
  d.replaceChildren(el("h2", {}, `Nyx ${S?.version ?? ""}`),
    el("p", {}, "Describe a personal app in one file and run it on your computer. Your data never leaves it."),
    el("div", { class: "actions" },
      el("button", { class: "main-button", onclick: () => d.close() }, "Close"),
      el("button", { class: "plain", onclick: () => call("/api/site", {}) }, "Open the website")));
  d.showModal();
}
const ready = () => S && !S.problem && !S.choices;
const MENUS = {
  File: () => [
    native && ["Open…", () => tell("open"), "Ctrl+O"],
    ["Edit this app", () => editor.toggle(), "Ctrl+E"],
    ["Reload", () => call("/api/state"), "F5"],
    native && ready() && !S.program && "-",
    native && ready() && !S.program && ["Create a program to share…", share],
    ready() && "-",
    ready() && ["Save a copy of the data…", () => native ? tell("export") : saveCopy()],
    ready() && ["Restore a copy…", restore],
    ready() && ["Open the data folder", () => call("/api/folder", {})],
    native && "-",
    native && ["Exit", () => tell("close"), "Alt+F4"],
  ],
  View: () => [
    ...[["light", "Light"], ["dark", "Dark"], ["system", "Same as the computer"]]
      .map(([id, text]) => [text, () => theme.set(id), theme.get() === id && "✓"]),
    native && "-",
    native && ["Zoom in", () => tell("zoom:in"), "Ctrl +"],
    native && ["Zoom out", () => tell("zoom:out"), "Ctrl −"],
    native && ["Actual size", () => tell("zoom:reset")],
  ],
  Help: () => [["Website", () => call("/api/site", {})], ["About Nyx", about]],
};
function closeMenu(focus) {
  const open = document.querySelector(".menu");
  if (!open) return;
  const button = open.previousElementSibling;
  open.remove();
  button.setAttribute("aria-expanded", "false");
  if (focus) button.focus();
}
function openMenu(button, name, focus) {
  closeMenu();
  const items = MENUS[name]().filter(Boolean);
  const menu = el("div", { class: "menu", role: "menu" }, ...items.map(i => i === "-" ? el("hr")
    : el("button", { role: "menuitem", tabindex: "-1", onclick: () => { closeMenu(); i[1](); } }, el("span", {}, i[0]), i[2] && el("kbd", {}, i[2]))));
  button.after(menu);
  button.setAttribute("aria-expanded", "true");
  if (focus) menu.querySelector("button").focus();
}
for (const name of Object.keys(MENUS).filter(n => MENUS[n])) {
  const button = el("button", { role: "menuitem", "aria-haspopup": "menu", "aria-expanded": "false",
    onclick: () => button.getAttribute("aria-expanded") === "true" ? closeMenu() : openMenu(button, name),
    onpointerenter: () => { if (document.querySelector(".menu")) openMenu(button, name); } }, name);
  $("menus").append(el("div", {}, button));
}
$("menus").addEventListener("keydown", e => {
  const step = { ArrowDown: 1, ArrowUp: -1, ArrowRight: 1, ArrowLeft: -1 }[e.key];
  if (e.key === "Escape") return closeMenu(true);
  if (!step) return;
  e.preventDefault();
  const buttons = [...document.querySelectorAll("#menus > div > button")];
  const menu = document.querySelector(".menu");
  const at = buttons.findIndex(b => b.parentElement.contains(document.activeElement));
  if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
    const next = buttons[(at + step + buttons.length) % buttons.length];
    if (menu) openMenu(next, next.textContent, true);
    else next.focus();
  } else if (!menu) openMenu(buttons[at], buttons[at].textContent, true);
  else {
    const items = [...menu.querySelectorAll("button")];
    items[(items.indexOf(document.activeElement) + step + items.length) % items.length].focus();
  }
});
addEventListener("pointerdown", e => { if (!e.target.closest("#menus")) closeMenu(); });
addEventListener("blur", () => closeMenu());
addEventListener("keydown", e => {
  const key = (e.ctrlKey ? "Ctrl+" : "") + e.key.toUpperCase();
  const run = { "F5": () => call("/api/state"), "Ctrl+R": () => call("/api/state"),
    "Ctrl+O": native && (() => tell("open")),
    "Ctrl+E": () => editor.toggle(), "Ctrl+S": () => editor.save() }[key];
  if (!run) return;
  e.preventDefault();
  if (!document.querySelector("dialog[open]")) run();
});

if (native) {
  for (const b of document.querySelectorAll("#window button")) b.onclick = () => tell(b.dataset.do);
  $("top").addEventListener("mousedown", e => {
    if (e.button !== 0 || e.target.closest("button, .menu") || edge(e)) return;
    tell(e.detail === 2 ? "maximize" : "drag");
  });
  addEventListener("contextmenu", e => { if (!e.target.closest("input, textarea")) e.preventDefault(); });
  // The window has no border of its own, so its edges are handled here.
  const edge = e => {
    if (document.body.classList.contains("maximized")) return "";
    const near = 5;
    return (e.clientY < near ? "n" : e.clientY >= innerHeight - near ? "s" : "")
      + (e.clientX < near ? "w" : e.clientX >= innerWidth - near ? "e" : "");
  };
  addEventListener("mousemove", e => {
    const side = edge(e);
    document.documentElement.style.cursor = side ? `${side}-resize` : "";
    document.body.style.pointerEvents = side ? "none" : "";
  });
  addEventListener("mousedown", e => {
    const side = edge(e);
    if (e.button === 0 && side) { e.preventDefault(); e.stopPropagation(); tell(`resize:${side}`); }
  }, true);
}
async function saveCopy() {
  try {
    const res = await fetch("/api/copy", { method: "POST", headers: { "X-Nyx": "1" } });
    if (!res.ok) throw new Error((await res.json()).error);
    const url = URL.createObjectURL(await res.blob());
    el("a", { href: url, download: `${S.app} ${today()}.db` }).click();
    setTimeout(() => URL.revokeObjectURL(url), 10000);
  } catch (e) {
    complain(e instanceof TypeError ? "Nyx is not running. Start it again." : e.message);
  }
}

function problem() {
  document.title = "Nyx";
  $("name").textContent = "This app has a problem";
  $("main").replaceChildren(el("div", { class: "choose" },
    el("p", {}, "Nyx could not open the file. Your data is safe. Fix it in File → Edit this app, or copy the message below and ask your AI. This window updates when the file is fixed."),
    el("pre", {}, S.problem),
    el("button", { class: "main-button", onclick: async e => {
      await navigator.clipboard.writeText(S.problem);
      e.target.textContent = "Copied";
    } }, "Copy the message")));
}

function draw() {
  if (native) tell(`title:${S.app ?? "Nyx"}`);
  $("tabs").hidden = !S.screens || S.screens.length < 2;
  if (S.problem) return problem();
  screen = Math.min(screen, (S.screens?.length ?? 1) - 1);
  document.title = $("name").textContent = S.app;
  if (S.choices) return choose();
  $("tabs").replaceChildren(...S.screens.map((s, i) =>
    el("button", { "aria-current": i === screen && "page", onclick: () => { screen = i; draw(); } }, s.name)));
  // Numbers and charts that come together share a row.
  const parts = [];
  let row, last;
  S.screens[screen].blocks.forEach((b, i) => {
    const part = el("section", {}, ...blocks[b.type](b, `${screen}.${i}`));
    if (b.type !== "number" && b.type !== "chart") {
      last = null;
      parts.push(part);
      return;
    }
    if (last !== b.type) parts.push(row = el("div", { class: `row ${b.type}s` }));
    last = b.type;
    row.append(part);
  });
  $("main").replaceChildren(...parts);
}
const addButton = data => el("button", { class: "main-button add", onclick: () => edit(data) }, `Add ${words(data)}`);

const nothing = (b, q) => q ? `No ${words(b.data)} matches your search.`
  : b.filtered && S.records[b.data].length ? "Nothing here right now." : `No ${words(b.data)} yet. Add the first one.`;
const listBar = (b, key, fill) => el("div", { class: "bar" },
  b.search.length > 0 && el("input", { type: "search", value: queries[key] ?? "", placeholder: `Search by ${words(b.search.join(", "))}`,
    "aria-label": "Search", oninput: e => { queries[key] = e.target.value; fill(); } }), addButton(b.data));
const matches = (b, key) => {
  const q = fold(queries[key] ?? "").trim();
  return [q, rows(b).filter(r => !q || b.search.some(f => fold(r.values[f] ?? "").includes(q)))];
};
function tick(data, r, name) {
  return el("input", { type: "checkbox", "aria-label": `${label(name)}: ${title(data, r)}`, checked: r.values[name] === "yes",
    onclick: e => e.stopPropagation(),
    onchange: e => call("/api/save", { data, id: r.id, values: { [name]: e.target.checked ? "yes" : "no" } }) });
}
const months = {};

const blocks = {
  chart(b) {
    let bars = b.bars.map(([k, v]) => [k, v ?? 0]);
    const place = k => b.options ? (b.options.indexOf(k) + 1 || 999) : 0;
    const time = b.by === "month" || b.by === "year";
    bars.sort((x, y) => place(x[0]) - place(y[0]) || (time ? x[0].localeCompare(y[0]) : y[1] - x[1]));
    if (time) bars = bars.slice(-12);
    const low = Math.min(0, ...bars.map(x => x[1])), size = Math.max(0, ...bars.map(x => x[1])) - low || 1;
    return [el("div", { class: "chart" }, el("h2", {}, `${label(b.title)} by ${words(b.by)}`),
      bars.length ? el("dl", {}, ...bars.flatMap(([k, v]) => {
        const name = k ? monthName(k) : `No ${words(b.by)}`;
        const bar = el("i");
        bar.style.left = `${(Math.min(v, 0) - low) / size * 100}%`;
        bar.style.width = `${Math.abs(v) / size * 100}%`;
        return [el("dt", { title: name }, name), el("dd", { title: `${name}: ${num(v)}` }, el("span", { class: "track" }, bar), el("b", {}, num(v)))];
      })) : el("p", { class: "note" }, "Nothing to show yet."))];
  },
  cards(b, key) {
    const grid = el("div", { class: "grid" }), none = el("div", { class: "empty" });
    const fill = () => {
      const [q, list] = matches(b, key);
      grid.replaceChildren(...list.map(r => {
        const lit = b.highlight.filter(h => r.calcs[h]);
        const [first, ...rest] = b.columns;
        return el("button", { class: `card${lit.length ? " lit" : ""}`, onclick: () => edit(b.data, r.id) },
          el("b", {}, show(b.data, r, first) || `Untitled ${words(b.data)}`), ...lines(b.data, r, rest),
          ...lit.map(h => el("em", { class: "tag" }, label(h))));
      }));
      none.hidden = list.length > 0;
      none.textContent = nothing(b, q);
    };
    fill();
    return [listBar(b, key, fill), grid, none];
  },
  calendar(b, key) {
    const box = el("div");
    const fill = () => {
      const now = new Date(), month = months[key] ?? 0;
      const first = new Date(now.getFullYear(), now.getMonth() + month, 1);
      // Weeks start on the day the person's country uses.
      const locale = new Intl.Locale(navigator.language);
      const start = ((locale.getWeekInfo?.() ?? locale.weekInfo)?.firstDay ?? 7) % 7;
      const day = i => new Date(first.getFullYear(), first.getMonth(), 1 - (first.getDay() - start + 7) % 7 + i);
      const weeks = day(35).getMonth() === first.getMonth() ? 6 : 5;
      const list = rows(b), go = step => () => { months[key] = step ? month + step : 0; fill(); };
      const field = kindOf(b.data, b.by);
      box.replaceChildren(el("div", { class: "bar" },
        el("button", { class: "plain", "aria-label": "Previous month", onclick: go(-1) }, "‹"),
        el("button", { class: "plain", onclick: go(0) }, "Today"),
        el("button", { class: "plain", "aria-label": "Next month", onclick: go(1) }, "›"),
        el("h2", {}, first.toLocaleDateString(undefined, { month: "long", year: "numeric" })), addButton(b.data)),
        el("div", { class: "month" },
          ...[...Array(7).keys()].map(i => el("b", {}, day(i).toLocaleDateString(undefined, { weekday: "short" }))),
          ...[...Array(weeks * 7).keys()].map(i => {
            const d = day(i), date = today(d);
            return el("div", { class: `day${d.getMonth() !== first.getMonth() ? " out" : ""}${date === today() ? " now" : ""}`,
              onclick: e => { if (field && e.target === e.currentTarget) edit(b.data, null, { [b.by]: date }); } },
              el("span", {}, String(d.getDate())),
              ...list.filter(r => (r.values[b.by] ?? r.calcs[b.by]) === date).map(r =>
                el("button", { onclick: () => edit(b.data, r.id) }, b.columns.slice(0, 2).filter(c => c !== b.by).map(c => show(b.data, r, c)).filter(Boolean).join(" · ") || `Untitled ${words(b.data)}`)));
          })));
    };
    fill();
    return [box];
  },
  number(b) {
    const t = S.totals[b.total];
    const value = t.value == null ? "–" : typeof t.value === "number" ? num(t.value) : String(t.value);
    return [el("div", { class: "total" }, el("span", {}, label(b.total)), el("strong", {}, value),
      t.skipped > 0 && el("small", {}, `${t.skipped} left out: the value isn't a number`))];
  },
  board(b) {
    const options = S.data[b.data].fields.find(f => f.name === b.by).options;
    const all = rows(b);
    const other = all.filter(r => !options.includes(r.values[b.by]));
    const column = (name, list, drop) => {
      const c = el("div", { class: "column" }, el("h2", {}, name, el("span", {}, String(list.length))),
        ...list.map(r => card(b, r)));
      if (drop) {
        c.addEventListener("dragover", e => { e.preventDefault(); c.classList.add("over"); });
        c.addEventListener("dragleave", e => { if (!c.contains(e.relatedTarget)) c.classList.remove("over"); });
        c.addEventListener("drop", e => {
          e.preventDefault();
          c.classList.remove("over");
          const id = Number(e.dataTransfer.getData("text/plain"));
          const r = find(b.data, id);
          if (r && r.values[b.by] !== name) call("/api/save", { data: b.data, id, values: { [b.by]: name } });
        });
      }
      return c;
    };
    return [el("div", { class: "bar" }, addButton(b.data)),
      el("div", { class: "board" }, ...options.map(o => column(o, all.filter(r => r.values[b.by] === o), true)),
        other.length > 0 && column(`No ${words(b.by)}`, other, false))];
  },
  table(b, key) {
    const kinds = Object.fromEntries(S.data[b.data].fields.map(f => [f.name, f.kind]));
    const cls = c => kinds[c] === "number" ? "num" : null;
    const body = el("tbody");
    const none = el("div", { class: "empty" });
    const fill = () => {
      const [q, list] = matches(b, key);
      body.replaceChildren(...list.map(r => {
        const lit = b.highlight.filter(h => r.calcs[h]);
        return el("tr", { class: lit.length > 0 && "lit", onclick: () => edit(b.data, r.id) },
          ...b.columns.map((c, i) => i ? el("td", { class: cls(c) }, kinds[c] === "check" ? tick(b.data, r, c) : show(b.data, r, c))
            : el("td", { class: cls(c) }, kinds[c] === "check" && tick(b.data, r, c), el("button", {}, show(b.data, r, c) || `Untitled ${words(b.data)}`),
              ...lit.map(h => el("span", { class: "tag" }, label(h))))));
      }));
      none.hidden = list.length > 0;
      none.textContent = nothing(b, q);
    };
    fill();
    return [listBar(b, key, fill),
      el("div", { class: "scroll" }, el("table", {}, el("thead", {}, el("tr", {}, ...b.columns.map(c => el("th", { class: cls(c) }, label(c))))), body), none)];
  },
};

const lines = (data, r, names) => names.map(c => [c, show(data, r, c)]).filter(([, t]) => t)
  .map(([c, t]) => {
    const kind = kindOf(data, c);
    if (kind === "check") return el("span", {}, `${t} ${label(c)}`);
    // A number or a date alone doesn't say what it is.
    const alone = !kind || kind === "number" || (kind === "date" && c !== "date");
    return el("span", {}, alone ? `${label(c)}: ${t}` : t);
  });
function card(b, r) {
  const [first, ...rest] = b.columns;
  return el("button", { class: "card", draggable: "true", onclick: () => edit(b.data, r.id),
    ondragstart: e => e.dataTransfer.setData("text/plain", String(r.id)) },
    el("b", {}, show(b.data, r, first) || `Untitled ${words(b.data)}`),
    ...lines(b.data, r, rest.filter(c => c !== b.by && kindOf(b.data, c) !== "long")));
}

function input(f, value) {
  const name = { name: f.name };
  if (f.kind === "choice") {
    const options = value && !f.options.includes(value) ? [value, ...f.options] : f.options;
    const s = el("select", name, ...options.map(o => el("option", { value: o }, o)));
    s.value = value || f.options[0];
    return s;
  }
  if (f.kind === "check") return el("input", { ...name, type: "checkbox", value: "yes", checked: value === "yes" });
  if (f.kind === "long") {
    const t = el("textarea", name);
    t.value = value ?? "";
    return t;
  }
  // Anything can be typed, so a date that isn't a date stays visible as text.
  const date = f.kind === "date" && (!value || /^\d{4}-\d{2}-\d{2}$/.test(value));
  return el("input", { ...name, type: date ? "date" : f.kind === "phone" ? "tel" : "text",
    inputmode: { number: "decimal", email: "email" }[f.kind], autocomplete: "off", value: value ?? "" });
}
function form(data, values, onsave, kids) {
  const f = el("form", { onsubmit: async e => {
    e.preventDefault();
    const out = Object.fromEntries(new FormData(f));
    for (const x of fieldsOf(data)) if (x.kind === "check") out[x.name] ??= "no";
    // A date that came filled in only counts when it is what the record is about.
    const own = fieldsOf(data).filter((x, i) => x.kind !== "choice" && x.kind !== "check" && (x.name !== "date" || i === 0));
    if (own.length && !own.some(x => out[x.name].trim())) return complain("Fill in at least one field.");
    const button = f.querySelector("[type=submit]");
    button.disabled = true;
    await onsave(out, f);
    button.disabled = false;
  } }, ...fieldsOf(data).map(x => el("label", { class: x.kind === "check" && "check" }, el("span", {}, label(x.name)), input(x, values[x.name]))), ...kids);
  return f;
}
const blank = data => Object.fromEntries(fieldsOf(data).filter(f => f.name === "date").map(f => [f.name, today()]));

function edit(data, id, start) {
  const r = id != null ? find(data, id) : null;
  const d = $("dialog");
  const lists = r ? S.data[data].fields.filter(f => f.kind === "many").map(f => many(data, id, f)) : [];
  d.replaceChildren(el("h2", {}, r ? title(data, r) : `Add ${words(data)}`),
    form(data, r ? r.values : { ...blank(data), ...start }, async values => {
      if (await call("/api/save", { data, id, values })) d.close();
    }, [el("div", { class: "actions" },
      el("button", { class: "main-button", type: "submit" }, "Save"),
      el("button", { class: "plain", type: "button", onclick: () => d.close() }, "Cancel"),
      r && el("button", { class: "plain danger", type: "button", onclick: async () => {
        if (await ask(`Delete "${title(data, r)}"? This can't be undone.`, "Delete") && await call("/api/delete", { data, id })) d.close();
      } }, "Delete"))]), ...lists);
  if (!d.open) d.showModal();
}

function many(data, id, f) {
  const box = el("div");
  const fill = () => {
    const mine = S.records[f.target].filter(r => r.owners[data] === id).reverse();
    const [first, ...rest] = fieldsOf(f.target);
    box.replaceChildren(el("h3", {}, label(f.name)),
      ...mine.map(r => el("div", { class: "item" },
        el("div", {}, el("p", {}, show(f.target, r, first.name) || `Untitled ${words(f.target)}`),
          el("small", {}, rest.map(x => show(f.target, r, x.name)).filter(Boolean).join(" · "))),
        el("button", { type: "button", class: "danger", "aria-label": `Delete ${words(f.target)}`, onclick: async () => {
          if (await ask(`Delete this ${words(f.target)}? This can't be undone.`, "Delete") && await call("/api/delete", { data: f.target, id: r.id })) fill();
        } }, "Delete"))),
      el("div", { class: "sub" }, form(f.target, blank(f.target), async values => {
        if (await call("/api/save", { data: f.target, values, owner: { data, id } })) fill();
      }, [el("button", { class: "plain", type: "submit" }, `Add ${words(f.target)}`)])));
  };
  fill();
  return box;
}

// The file or the data may have changed outside this window.
addEventListener("focus", () => { if (S && !document.querySelector("dialog[open]") && document.activeElement.type !== "search") call("/api/state"); });
