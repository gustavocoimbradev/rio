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

function setup(main) {
  const i = S.install;
  const update = !!i.installed && i.installed !== i.version;
  const go = el("button", { class: "setup-go", onclick: async () => {
    settingUp = true;
    go.disabled = later.disabled = desk.disabled = true;
    go.textContent = update ? "Updating…" : "Installing…";
    box.classList.add("working");
    try {
      await send("/api/hub/install", { desktop: desk.checked });
    } catch (e) {
      go.disabled = later.disabled = desk.disabled = false;
      go.textContent = update ? "Update" : "Install";
      box.classList.remove("working");
      settingUp = false;
      return complain(trouble(e));
    }
    box.classList.remove("working");
    box.replaceChildren(el("div", { class: "setup-done", "aria-hidden": "true" }, "✓"), el("h1", {}, update ? "Nyx is up to date" : "Nyx is installed"),
      el("p", {}, "It is in the Start menu, and any .nyx file opens with a double-click."),
      el("button", { class: "setup-go", onclick: async () => {
        try { await send("/api/hub/launch"); tell("quit"); } catch (e) { complain(trouble(e)); }
      } }, "Open Nyx"));
    box.querySelector("button").focus();
  } }, update ? "Update" : i.installed ? "Install again" : "Install");
  const later = el("button", { class: "link", onclick: async () => {
    if (i.asked) return tell("quit");
    try { await send("/api/hub/skip"); tell("roomy"); call("/api/state"); } catch (e) { complain(trouble(e)); }
  } }, i.asked ? "Cancel" : "Not now, just open Nyx");
  const desk = el("input", { type: "checkbox", checked: true });
  const box = el("div", { class: "setup" }, LOGO(),
    el("h1", {}, update ? `Update Nyx to ${i.version}` : "Install Nyx"), SLOGAN(),
    el("p", {}, update ? `This computer has version ${i.installed}. Your apps and their data are kept.`
      : "Make your own apps and run them on your computer."),
    el("ul", {}, el("li", {}, "Adds Nyx to the Start menu"), el("li", {}, "Opens .nyx files with a double-click"),
      el("li", {}, "Doesn't need administrator rights")),
    el("label", { class: "setup-check" }, desk, "Put a shortcut on the desktop"),
    go, native && later);
  main.replaceChildren(box);
  go.focus();
}

call("/api/state");
