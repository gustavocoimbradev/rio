"use strict";
// What shows when no app is open: create a project, open one, or install Nyx.

const when = t => {
  const days = Math.floor((Date.now() - new Date(t)) / 864e5);
  return days < 1 ? "today" : days < 2 ? "yesterday" : days < 30 ? `${days} days ago` : new Date(t).toLocaleDateString();
};
/** Leaving the app that is open, unless there is code that would be lost. */
const leaving = async () => !editor.dirty() || await ask("The code has changes that aren't saved. Leave without saving?", "Leave");
async function move(path, body) {
  try {
    await send(path, body);
    await motion.leave($("main"));
    location.reload();
    return true;
  } catch (e) {
    complain(trouble(e));
    return false;
  }
}
async function newProject() {
  if (!await leaving()) return;
  askFor("New project", "Give your app a name. You can change it later.", [["name", "Name", "My app", "text"]], "Create",
    v => v.name.trim() ? move("/api/hub/new", { name: v.name }) : (complain("Give the app a name."), false));
}
async function openProject() {
  if (await leaving()) tell("open");
}
async function closeProject() {
  if (await leaving()) move("/api/hub/close");
}

const LOGO = () => el("img", { class: "hub-logo", src: "/icon.svg", alt: "" });
const SLOGAN = () => el("p", { class: "hub-slogan" }, "Made for vibe coders");

let settingUp = false;
function hub() {
  // The screen of an installation that is running or just ended stays as it is.
  if (settingUp) return;
  document.title = "Nyx";
  $("name").textContent = "";
  $("tabs").replaceChildren();
  $("tabs").hidden = true;
  looks.theme({});
  const main = $("main");
  main.className = "hub";
  document.body.classList.toggle("installing", !!S.install);
  if (S.install) return setup(main);
  const recent = p => el("div", { class: "hub-row" },
    el("button", { class: "hub-item", disabled: p.missing, onclick: () => move("/api/hub/open", { file: p.file }) },
      el("b", {}, p.name), el("span", {}, p.missing ? "This file isn't there anymore" : p.file), el("small", {}, when(p.used))),
    el("button", { class: "hub-forget", "aria-label": `Remove ${p.name} from this list`, title: "Remove from this list",
      onclick: async () => { try { await send("/api/hub/forget", { file: p.file }); call("/api/state"); } catch (e) { complain(trouble(e)); } } }, "×"));
  main.replaceChildren(el("div", { class: "hub-box" },
    el("div", { class: "hub-head" }, LOGO(), el("h1", {}, "Nyx"), SLOGAN(),
      el("p", {}, "Make your own apps. They run on your computer, and your data stays here.")),
    el("div", { class: "hub-actions" },
      el("button", { class: "first", onclick: newProject }, el("b", {}, "New project"), el("span", {}, "Start an empty app, then write it or ask the assistant")),
      native && el("button", { onclick: openProject }, el("b", {}, "Open a project"), el("span", {}, "Choose a .nyx file on this computer"))),
    S.recent.length > 0 && el("h2", {}, "Recent"),
    ...S.recent.map(recent),
    el("p", { class: "hub-foot" }, `Nyx ${S.version}`, S.folder && ` · New projects are kept in ${S.folder}`)));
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
  const verb = update ? "Update" : "Install";
  const desk = el("input", { type: "checkbox", checked: true });
  const go = el("button", { class: "setup-go", onclick: async () => {
    settingUp = go.disabled = desk.disabled = true;
    go.textContent = update ? "Updating…" : "Installing…";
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
    } }, "Open Nyx");
    box.classList.remove("working");
    box.replaceChildren(
      SVG("svg", { class: "setup-done", viewBox: "0 0 104 104", "aria-hidden": "true" },
        SVG("circle", { cx: 52, cy: 52, r: 52 }), SVG("path", { d: "M33 54 46.5 67.5 72 39", pathLength: 1 })),
      el("h1", {}, update ? "Nyx is up to date" : "Nyx is installed"), SLOGAN(), open);
    for (const a of box.getAnimations()) a.cancel();
    motion.enter([...box.children].slice(1), { y: 14, step: 70, duration: 560 });
    open.focus({ focusVisible: false });
  } }, verb);
  const box = el("div", { class: "setup" },
    el("div", { class: "setup-mark" }, LOGO(), el("span", { class: "orbit", "aria-hidden": "true" })),
    el("h1", {}, update ? `Update Nyx to ${i.version}` : "Install Nyx"), SLOGAN(),
    el("label", { class: "setup-check" }, desk, "Put a shortcut on the desktop"),
    go);
  main.replaceChildren(box);
  go.focus({ focusVisible: false });
}

call("/api/state");
