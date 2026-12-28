"use strict";
// What shows when no app is open: create a project, open one, or install rio.

const when = date => {
  const days = Math.floor((Date.now() - new Date(date)) / 864e5);
  return days < 1 ? t("today") : days < 2 ? t("yesterday") : days < 30 ? t("{} days ago", days) : new Date(date).toLocaleDateString(tongue.locale);
};
/** Leaving the app that is open, unless there is code that would be lost. */
const leaving = () => saved(t("The code has changes that aren't saved."), t("Save and leave"), t("Leave without saving"));
async function move(path, body) {
  try {
    // The page may be asked for once more before it goes, so it remembers by itself that the project is new.
    if (path.endsWith("/new")) sessionStorage.setItem("fresh", "1");
    await send(path, body);
    await motion.leave($("main"));
    location.reload();
    return true;
  } catch (e) {
    sessionStorage.removeItem("fresh");
    complain(trouble(e));
    return false;
  }
}
async function newProject() {
  if (!await leaving()) return;
  askFor(t("New project"), t("Give your app a name. You can change it later."), [["name", t("Name"), t("My app"), "text"]], t("Create"),
    v => v.name.trim() ? move("/api/hub/new", { name: v.name }) : (complain(t("Give the app a name.")), false));
}
async function openProject() {
  if (await leaving()) tell("open");
}
async function closeProject() {
  if (await leaving()) move("/api/hub/close");
}

const LOGO = (alt = "") => el("img", { class: "hub-logo", src: "/icon.svg", alt });
const SLOGAN = () => el("p", { class: "hub-slogan" }, "Made for vibe coders");

let settingUp = false;
function hub() {
  // The screen of an installation that is running or just ended stays as it is.
  if (settingUp) return;
  document.title = "rio";
  $("name").textContent = "";
  $("tabs").replaceChildren();
  $("tabs").hidden = true;
  looks.theme({});
  const main = $("main");
  main.className = "hub";
  document.body.classList.toggle("installing", !!S.install);
  if (S.install) return setup(main);
  main.classList.toggle("empty", !S.recent.length);
  const actions = small => el("div", { class: small ? "hub-tools" : "hub-actions" },
    el("button", { class: "first", onclick: newProject }, el("b", {}, t("New project")), !small && el("span", {}, t("Start with an empty app"))),
    native && el("button", { onclick: openProject }, el("b", {}, t("Open a project")), !small && el("span", {}, t("Choose a .rio file on this computer"))));
  const foot = el("p", { class: "hub-foot" }, `rio ${S.version}`, S.folder && ` · ${t("New projects are kept in {}", S.folder)}`);
  if (!S.recent.length) {
    return main.replaceChildren(el("div", { class: "hub-box" },
      el("div", { class: "hub-head" }, el("h1", {}, LOGO("rio")), SLOGAN(),
        el("p", {}, t("Make your own apps. They run on your computer, and your data stays here."))),
      actions(false), foot));
  }
  const grid = el("div", { class: "hub-grid" });
  const none = el("p", { class: "hub-none", role: "status" });
  const draw = () => {
    const asked = shelf.search.trim().toLowerCase();
    const list = S.recent.filter(p => `${p.name} ${p.file}`.toLowerCase().includes(asked));
    if (shelf.order === "name") list.sort((a, b) => a.name.localeCompare(b.name));
    grid.replaceChildren(...list.map(project));
    none.textContent = list.length ? "" : t("No project with this name.");
  };
  const order = el("select", { "aria-label": t("Order"), onchange: () => { shelf.order = order.value; draw(); } },
    el("option", { value: "used" }, t("Last opened")), el("option", { value: "name" }, t("Name")));
  order.value = shelf.order;
  main.replaceChildren(el("div", { class: "hub-shelf" },
    el("div", { class: "hub-top" }, LOGO(), el("div", {}, el("h1", {}, t("Your projects")),
      el("p", {}, S.recent.length === 1 ? t("1 project on this computer") : t("{} projects on this computer", S.recent.length))), actions(true)),
    S.recent.length > 1 && el("div", { class: "hub-find" },
      el("input", { type: "search", value: shelf.search, placeholder: t("Search projects"), "aria-label": t("Search projects"), oninput: e => { shelf.search = e.target.value; draw(); } }), order),
    grid, none, foot));
  draw();
}
/** What was searched and the order, kept while the page is drawn again. */
const shelf = { search: "", order: "used" };

function project(p) {
  const s = p.sketch;
  // The end of the path says more than its start, which is the same for every project.
  const folders = p.file.split(/[\\/]/).slice(0, -1);
  const folder = folders.slice(-2).join(p.file.includes("\\") ? "\\" : "/");
  return el("div", { class: `hub-card${p.missing ? " missing" : ""}` },
    el("button", { class: "hub-open", disabled: p.missing, title: p.file, onclick: () => move("/api/hub/open", { file: p.file }) },
      thumb(p),
      el("b", {}, p.name),
      el("span", {}, p.missing ? t("This file isn't there anymore") : folder),
      el("small", {}, [s && (s.screens === 1 ? t("1 screen") : t("{} screens", s.screens)), when(p.used)].filter(Boolean).join(" · "))),
    el("button", { class: "hub-forget", "aria-label": t("Remove {} from this list", p.name), title: t("Remove from this list. The file stays where it is."),
      onclick: async () => { try { await send("/api/hub/forget", { file: p.file }); call("/api/state"); } catch (e) { complain(trouble(e)); } } }, "×"));
}
// Every picture is the same page, made to fit the card.
const fits = new ResizeObserver(all => { for (const { target, contentRect: r } of all) target.style.setProperty("--fit", r.width / 1000); });
/** The app itself, small: its first screen, with made up records. The drawing under it is for while it comes, or when it can't. */
function thumb(p) {
  const box = el("div", { class: "hub-look", "aria-hidden": "true" }, sketch(p));
  if (p.look) {
    box.append(el("iframe", { src: `/?look=${p.look}`, loading: "lazy", tabindex: "-1", inert: true, title: "" }));
    fits.observe(box);
  }
  return box;
}
/** The first screen of an app, drawn small with its own colors. */
function sketch({ sketch: s }) {
  const box = el("div", { class: "sketch", "aria-hidden": "true" });
  if (s?.accent) box.style.setProperty("--tint", s.accent);
  if (s?.background) {
    box.style.setProperty("--paper", s.background);
    const [r, g, b] = (s.background.length < 7 ? [1, 2, 3].map(i => s.background[i] + s.background[i]) : [1, 3, 5].map(i => s.background.slice(i, i + 2))).map(x => parseInt(x, 16));
    box.style.setProperty("--pencil", r * .3 + g * .59 + b * .11 < 128 ? "#fff" : "#1b1a18");
  }
  if (!s?.parts.length) {
    // Nothing to draw yet: the shape of a window.
    box.classList.add("blank");
    box.append(el("i"), el("i"), el("i"));
    return box;
  }
  const bits = n => Array.from({ length: n }, () => el("i"));
  const inside = { table: 9, cards: 3, board: 3, calendar: 14, chart: 4 };
  // Numbers, buttons and images in a row share it, as in the app.
  let row = null;
  for (const [i, kind] of s.parts.entries()) {
    const part = el("div", { class: `s-${kind}` }, ...bits(inside[kind] ?? 0));
    if (!/number|button|image|chart/.test(kind)) { box.append(part); row = null; continue; }
    if (!row || s.parts[i - 1] !== kind || row.children.length === 3) box.append(row = el("div", { class: "s-row" }));
    row.append(part);
  }
  return box;
}

const SVG = (tag, props, ...kids) => {
  const e = document.createElementNS("http://www.w3.org/2000/svg", tag);
  for (const [k, v] of Object.entries(props)) e.setAttribute(k, v);
  e.append(...kids);
  return e;
};
function setup(main) {
  const i = S.install;
  const update = !!i.installed && i.installed !== i.version;
  const verb = t(update ? "Update" : "Install");
  const desk = el("input", { type: "checkbox", checked: true });
  const go = el("button", { class: "setup-go", onclick: async () => {
    settingUp = go.disabled = desk.disabled = true;
    go.textContent = t(update ? "Updating…" : "Installing…");
    box.classList.add("working");
    try {
      // Long enough to be seen, even on a fast computer.
      await Promise.all([send("/api/hub/install", { desktop: desk.checked }), new Promise(r => setTimeout(r, 1400))]);
    } catch (e) {
      settingUp = go.disabled = desk.disabled = false;
      go.textContent = verb;
      box.classList.remove("working");
      return complain(trouble(e));
    }
    await motion.leave(box);
    const open = el("button", { class: "setup-go", onclick: async () => {
      try {
        await send("/api/hub/launch");
        await motion.leave(box);
        tell("quit");
      } catch (e) { complain(trouble(e)); }
    } }, t("Open rio"));
    box.classList.remove("working");
    box.replaceChildren(
      SVG("svg", { class: "setup-done", viewBox: "0 0 104 104", "aria-hidden": "true" },
        SVG("circle", { cx: 52, cy: 52, r: 52 }), SVG("path", { d: "M33 54 46.5 67.5 72 39", pathLength: 1 })),
      el("h1", {}, t(update ? "rio is up to date" : "rio is installed")), SLOGAN(), open);
    for (const a of box.getAnimations()) a.cancel();
    motion.enter([...box.children].slice(1), { y: 14, step: 70, duration: 560 });
    open.focus({ focusVisible: false });
  } }, verb);
  const box = el("div", { class: "setup" },
    el("div", { class: "setup-mark" }, LOGO(), el("span", { class: "orbit", "aria-hidden": "true" })),
    el("h1", {}, update ? t("Update rio to {}", i.version) : t("Install rio")), SLOGAN(),
    el("label", { class: "setup-check" }, desk, t("Put a shortcut on the desktop")),
    go);
  main.replaceChildren(box);
  go.focus({ focusVisible: false });
}

call("/api/state");
