"use strict";
const $ = id => document.getElementById(id);
// The texts written in the page itself.
for (const e of document.querySelectorAll("body *:not(#main, #main *)")) {
  for (const name of ["aria-label", "title", "placeholder"]) if (e.hasAttribute(name)) e.setAttribute(name, t(e.getAttribute(name)));
  for (const n of e.childNodes) if (n.nodeType === 3 && /[a-z]/i.test(n.data) && e.tagName !== "SCRIPT") n.data = t(n.data);
}
// A project drawn small inside the first page: rio says how it looks, with made up records.
const LOOK = !window.web && new URLSearchParams(location.search).get("look");
if (LOOK) document.body.classList.add("small");
let S = null, screen = 0, queries = {};

function el(tag, props = {}, ...kids) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (v == null || v === false) continue;
    // Kept as properties, so a part of the page can take what its new version does.
    if (k.startsWith("on")) (e._on ??= {})[k] = e[k] = v;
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
const num = (n, money) => money && S.currency
  ? new Intl.NumberFormat(tongue.locale, { style: "currency", currency: S.currency }).format(n)
  : new Intl.NumberFormat(tongue.locale, { minimumFractionDigits: Number.isInteger(n) ? 0 : 2, maximumFractionDigits: 2 }).format(n);
const fieldsOf = data => S.data[data].fields.filter(f => f.kind !== "many");
const find = (data, id) => S.records[data].find(r => r.id === id);
const fieldOf = (data, name) => S.data[data].fields.find(f => f.name === name);
const kindOf = (data, name) => fieldOf(data, name)?.kind;
const isMedia = kind => ["image", "video", "audio", "file"].includes(kind);
const FILE = "nyx-file:";
const fileUrl = v => v?.startsWith(FILE) ? `/file/${encodeURIComponent(v.slice(FILE.length))}` : null;
function rows(b) {
  const all = new Map(S.records[b.data].map(r => [r.id, r]));
  return b.ids.map(id => all.get(id)).filter(Boolean);
}
function today(d = new Date()) {
  return [d.getFullYear(), String(d.getMonth() + 1).padStart(2, "0"), String(d.getDate()).padStart(2, "0")].join("-");
}
function show(data, r, name) {
  const v = r.values[name] ?? r.calcs[name];
  if (v == null || v === "") return "";
  const f = fieldOf(data, name), kind = f?.kind;
  if (name in r.numbers) return num(r.numbers[name], kind === "money");
  if (kind === "check") return v === "yes" ? "✓" : "";
  if (kind === "one") {
    const to = find(f.target, Number(v));
    return to ? title(f.target, to) : String(v);
  }
  if (isMedia(kind)) return v.startsWith(FILE) ? t(label(kind)) : v;
  if (typeof v === "boolean") return t(v ? "Yes" : "No");
  if (typeof v === "number") return num(v, S.data[data].money.includes(name));
  if (typeof v === "object") return JSON.stringify(v);
  if (/^\d{4}-\d{2}-\d{2}$/.test(v)) {
    const [y, m, d] = v.split("-").map(Number);
    return new Date(y, m - 1, d).toLocaleDateString(tongue.locale);
  }
  return monthName(v);
}
/** Like `show`, with pictures as pictures. */
function shown(data, r, name) {
  const url = fileUrl(r.values[name]);
  return url && kindOf(data, name) === "image" ? el("img", { class: "thumb", src: url, alt: label(name), loading: "lazy" }) : show(data, r, name);
}
// Months are kept as "2026-12".
const monthName = v => /^\d{4}-\d{2}$/.test(v)
  ? new Date(v.slice(0, 4), v.slice(5) - 1, 1).toLocaleDateString(tongue.locale, { month: "short", year: "numeric" }) : v;
const untitled = data => t("Untitled {}", words(data));
// A record without a name of its own goes by the one it belongs to: a check in, by its habit.
const around = r => {
  const [data, id] = Object.entries(r.owners ?? {})[0] ?? [], owner = S.records?.[data]?.find(x => x.id === id);
  return owner && show(data, owner, fieldsOf(data)[0].name);
};
const title = (data, r) => show(data, r, fieldsOf(data)[0].name) || untitled(data);

let hide;
function say(text, bad) {
  const m = $("message");
  m.textContent = text;
  m.className = bad ? "bad" : "";
  m.hidden = false;
  // Above any open dialog.
  if (m.matches(":popover-open")) m.hidePopover();
  m.showPopover();
  clearTimeout(hide);
  hide = setTimeout(() => m.hidePopover(), bad ? 9000 : 6000);
}
const complain = text => say(text, true);
/** The X that every dialog has. */
const cross = close => el("button", { type: "button", class: "cross", "aria-label": t("Close"), title: t("Close"), onclick: close });
/** Opens a dialog on its first field, or on what it is most likely for, and never on the X. */
function present(d) {
  // In the editor, a window of the app is one more part of it.
  if (d.matches(".p-dialog") && document.body.classList.contains("editing")) return d.show();
  if (!d.open) d.showModal();
  d.scrollTop = 0;
  (d.querySelector("input, select, textarea") ?? d.querySelector(".main-button") ?? d).focus({ preventScroll: true });
}
function ask(text, yes, no = t("Cancel"), other) {
  return new Promise(done => {
    const d = $("ask");
    let answer = false;
    // The question is the title, and what explains it goes below, smaller.
    const [, title, more] = text.match(/^([^\n]*?\?)\s+([^]+)$/) ?? text.match(/^([^\n]+)\n+([^]+)$/) ?? text.match(/^([^\n]*?\.)\s+([^]+)$/) ?? [, text];
    // With two ways to go on, the cross is the way to stay, so there are never three buttons.
    d.replaceChildren(cross(() => d.close()), el("h2", {}, title), more && el("p", {}, more), el("div", { class: "actions" },
      other ? el("button", { class: "plain", onclick: () => { answer = "other"; d.close(); } }, other) : el("button", { class: "plain", onclick: () => d.close() }, no),
      el("button", { class: "main-button", onclick: () => { answer = true; d.close(); } }, yes)));
    d.onclose = () => done(answer);
    present(d);
  });
}
/** Whether to go on when the code has changes that aren't saved: they can be saved first, left behind, or the person stays. */
async function saved(text, save, leave) {
  if (!editor.dirty()) return true;
  const go = await ask(`${t("Save your changes?")}\n${text}`, save, t("Cancel"), leave);
  if (go !== true) return go === "other";
  await editor.save();
  // What couldn't be saved keeps the person here, with the reason on the screen.
  return !editor.dirty();
}
/** Asks for texts. `run` gets them and says whether it worked, so a mistake can be fixed. */
function askFor(title, note, fields, yes, run, extra) {
  const d = $("ask");
  const f = el("form", { onsubmit: async e => {
    e.preventDefault();
    const button = f.querySelector("[type=submit]");
    button.disabled = true;
    const ok = await run(Object.fromEntries(new FormData(f)));
    button.disabled = false;
    if (ok) d.close();
  } }, el("h2", {}, title), note && el("p", { class: "note" }, note),
    ...fields.map(([name, text, hint, kind = "password"]) => el("label", {}, el("span", {}, text),
      el("input", { name, type: kind, placeholder: hint, autocomplete: kind === "password" ? "new-password" : "off", spellcheck: "false" }))),
    el("div", { class: "actions" }, extra, el("button", { class: "plain", type: "button", onclick: () => d.close() }, t("Cancel")),
      el("button", { class: "main-button", type: "submit" }, yes)));
  d.onclose = null;
  d.replaceChildren(cross(() => d.close()), f);
  present(d);
}
const trouble = e => e instanceof TypeError ? t("rio is not running. Start it again.") : told(e.message);
let asked = 0, drawn = 0, busy = 0;
/** Sends something to rio and gets what it answers. */
async function send(path, body, headers = {}) {
  if (LOOK) [path, body] = ["/api/hub/look", { look: LOOK }];
  const raw = body instanceof Blob;
  const res = await fetch(path, { method: "POST", body: raw ? body : JSON.stringify(body ?? {}),
    headers: { "X-rio": "1", ...(raw && body.type && { "Content-Type": body.type }), ...headers } });
  if (res.headers.get("Content-Type")?.startsWith("application/json")) {
    const json = await res.json();
    if (json.error) throw new Error(json.error);
    return json;
  }
  if (!res.ok) throw new Error("rio had a problem with this.");
  return res.blob();
}
/** Does something and draws the app as it became. */
async function call(path, body) {
  const mine = ++asked;
  busy++;
  const slow = setTimeout(() => document.body.classList.add("busy"), 250);
  try {
    const json = await send(path, body, { "X-Screen": String(screen), "X-Seen": String(S?.records ? S.changes : 0), "X-Language": tongue.locale });
    // A slow answer doesn't undo a newer one.
    if (mine > drawn) {
      drawn = mine;
      if (json.screen && !json.records) Object.assign(json, { records: S.records, data: S.data });
      S = json;
      draw();
      const followed = editor.follow();
      // A project that was just created starts in the editor.
      if (!json.hub && (json.fresh || sessionStorage.getItem("fresh"))) followed.then(() => sessionStorage.removeItem("fresh")).then(() => editor.see("editor"));
    } else if (json.records) S.changes = -1;
    for (const e of json.effects ?? []) await effects[e.do](e);
    return true;
  } catch (e) {
    if (!LOOK) complain(trouble(e));
    return false;
  } finally {
    clearTimeout(slow);
    if (!--busy) document.body.classList.remove("busy");
  }
}
function goTo(i) {
  screen = i;
  $("main").scrollTop = 0;
  scrollTo({ top: 0, behavior: "instant" });
  return call("/api/state");
}
function download(blob, name) {
  const url = URL.createObjectURL(blob);
  el("a", { href: url, download: name }).click();
  setTimeout(() => URL.revokeObjectURL(url), 10000);
}
const effects = {
  say: e => say(e.bad ? told(e.text) : e.text, e.bad),
  go: e => goTo(e.screen),
  open: e => edit(e.data, e.id),
  new: e => edit(e.data, null, e.values),
  visit: e => send("/api/visit", { url: e.url }).catch(x => complain(trouble(x))),
  copy: e => navigator.clipboard.writeText(e.text).then(() => say(t("Copied")), () => complain(t("Could not copy."))),
  // WebKit on Linux doesn't save by itself what a page gives.
  download: async e => native && /Linux/.test(navigator.userAgent)
    ? (await send("/api/give", { name: e.name, text: (/\.csv$/i.test(e.name) ? "\ufeff" : "") + e.text }), tell("made"))
    : download(new Blob([/\.csv$/i.test(e.name) ? "\ufeff" : "", e.text]), e.name),
  keys: () => keys(),
};

function choose() {
  $("tabs").replaceChildren();
  $("main").replaceChildren(el("div", { class: "choose" },
    el("h2", {}, t("Is this an app you already use?")),
    el("p", { class: "note" }, t("There is data on this computer that may belong to it. Only choose it if you know where this app came from. Nothing is deleted, whatever you choose.")),
    ...S.choices.map((c, i) => el("button", { class: "card", onclick: () => call("/api/choose", { choice: i }) },
      el("b", {}, t("Yes, use the data from {}", c.name)),
      el("span", {}, t("Last used {}", new Date(c.used).toLocaleDateString(tongue.locale))),
      el("span", {}, c.file.startsWith("program ") ? t("From a program") : c.file))),
    el("button", { class: "card", onclick: () => call("/api/choose", { choice: null }) },
      el("b", {}, t("No, start empty")), el("span", {}, t("This is a different app")))));
}
function unlock() {
  $("tabs").replaceChildren();
  if ($("unlock")) return;
  const f = el("form", { id: "unlock", class: "choose", onsubmit: async e => {
    e.preventDefault();
    const field = f.querySelector("input");
    if (!await call("/api/unlock", { password: field.value })) { field.value = ""; field.focus(); }
  } }, el("h2", {}, t("Type the password to open it")),
    el("label", {}, el("span", {}, t("Password")), el("input", { type: "password", name: "password", autocomplete: "off" })),
    el("button", { class: "main-button", type: "submit" }, t("Open")));
  $("main").replaceChildren(f);
  f.querySelector("input").focus();
}

/** Rio's own sign in, for an app whose data is in Firebase, and what may come before its first screen. */
let joining = false;
function account() {
  const a = S.account, main = $("main");
  $("tabs").replaceChildren();
  const post = v => call("/api/account", v);
  const show = (...parts) => main.replaceChildren(el("div", { class: "choose", id: "account" }, ...parts));
  if (a.needs === "permission") {
    show(el("h2", {}, t("This app keeps its data in Firebase")), el("p", { class: "note" }, t("To open it, let the app use the internet.")),
      el("button", { class: "main-button", onclick: () => permission(true) }, t("Permissions…")));
    return wonder();
  }
  if (a.needs === "again") return show(el("h2", {}, t("Could not open your data")), el("p", {}, told(a.problem)),
    a.rules && el("p", { class: "note" }, t("If this app is yours, put these rules in Firebase, in Firestore Database, Rules:")),
    a.rules && el("pre", {}, a.rules),
    el("div", { class: "actions" },
      el("button", { class: "main-button", onclick: () => post({ what: "again" }) }, t("Try again")),
      a.rules && el("button", { class: "plain", onclick: () => effects.copy({ text: a.rules }) }, t("Copy the rules")),
      el("button", { class: "plain", onclick: () => post({ what: "out" }) }, t("Sign out"))));
  if (a.needs === "move") return show(el("h2", {}, t("Send your data to this account?")),
    el("p", { class: "note" }, t("Records on this computer: {}. They can go to Firebase, so you see them wherever you sign in. They also stay here, encrypted.", a.count)),
    el("button", { class: "card", onclick: () => post({ what: "move" }) }, el("b", {}, t("Yes, send them"))),
    el("button", { class: "card", onclick: () => post({ what: "stay" }) }, el("b", {}, t("No, start without them")), el("span", {}, t("They stay only on this computer"))));
  // What was typed stays when only something else changed.
  if ($("account")?.dataset.joining === String(joining)) return;
  const f = el("form", { onsubmit: async e => {
    e.preventDefault();
    const [email, password] = [...f.querySelectorAll("input")].map(i => i.value);
    if (!await post({ what: joining ? "up" : "in", email, password })) f.querySelector("[type=password]").select();
  } }, el("label", {}, el("span", {}, t("Email")), el("input", { type: "email", name: "email", autocomplete: "username", required: true, value: main.querySelector("[name=email]")?.value ?? "" })),
    el("label", {}, el("span", {}, t("Password")), el("input", { type: "password", name: "password", autocomplete: joining ? "new-password" : "current-password", required: true })),
    el("div", { class: "actions" }, el("button", { class: "main-button", type: "submit" }, t(joining ? "Create account" : "Sign in")),
      el("button", { class: "plain", type: "button", onclick: () => { joining = !joining; account(); } }, t(joining ? "I already have an account" : "Create account")),
      !joining && el("button", { class: "plain", type: "button", onclick: async () => {
        const email = f.querySelector("[type=email]");
        if (email.reportValidity() && await post({ what: "reset", email: email.value })) say(t("Open the message sent to your email to choose another password."));
      } }, t("I forgot my password"))));
  show(el("h2", {}, t(joining ? "Create your account" : "Sign in to {}", S.app)), el("p", { class: "note" }, t("Your data is yours alone, on any computer where you sign in.")), f);
  $("account").dataset.joining = String(joining);
  f.querySelector("input").focus();
}

const signOut = async () => await ask(t("Sign out of {}?", S.signed), t("Sign out")) && call("/api/account", { what: "out" });
/** A page on the web has no menu, so who is signed in shows above the app. */
function drawWho() {
  document.getElementById("who")?.remove();
  if (S.signed && document.body.classList.contains("page")) $("tabs").before(el("div", { id: "who" }, el("span", {}, S.signed), el("button", { class: "plain", onclick: signOut }, t("Sign out"))));
}

// ---- the top bar
const native = !!window.ipc && !LOOK;
const tell = what => window.ipc.postMessage(what);
document.body.classList.toggle("native", native);

// ---- copies, passwords, keys and permissions
const LOST = t("Write it down somewhere safe. rio doesn't keep it, and without it nobody can recover what it protects.");
function twice(v) {
  if (v.password === v.again) return true;
  complain(t("The two passwords aren't the same."));
}
function saveCopy() {
  askFor(t("Save a copy of the data"), `${t("The copy is encrypted with this password and can be opened on another computer.")} ${LOST}`,
    [["password", t("New password"), t("At least 10 characters")], ["again", t("The same password again")]], t("Save the copy"), async v => {
      if (!twice(v)) return;
      try {
        const made = await send("/api/export", { password: v.password }, { "X-Window": native ? "1" : "0" });
        if (native) tell("export");
        else download(made, `${S.app} ${today()}.riodata`);
        return true;
      } catch (e) { complain(trouble(e)); }
    });
}
async function restore() {
  if (!await ask(t("Replace the current data with a copy you saved before?\n\nThe current data is kept, encrypted, in the data folder."), t("Choose the copy"))) return;
  if (native) tell("restore");
  else $("file").click();
}
/** The copy is already with rio. Only its password is missing. */
function openCopy() {
  askFor(t("Open the copy"), null, [["password", t("Password of the copy")]], t("Restore"), async v => {
    const ok = await call("/api/import", v);
    if (ok) say(t("Copy restored."));
    return ok;
  });
}
$("file").onchange = async e => {
  const picked = e.target.files[0];
  e.target.value = "";
  if (!picked) return;
  try {
    await send("/api/parcel", new Blob([picked]));
    openCopy();
  } catch (x) { complain(trouble(x)); }
};
function password() {
  const has = S.password;
  const set = async (now, value) => {
    const ok = await call("/api/password", { now, new: value });
    if (ok) say(t(value ? "From now on the app asks for this password." : "The app opens without a password now."));
    return ok;
  };
  askFor(t(has ? "Change the password" : "Create a password"), `${t("The app will ask for it every time it opens.")} ${LOST}`,
    [has && ["now", t("Current password")], ["password", t("New password"), t("At least 10 characters")], ["again", t("The same password again")]].filter(Boolean),
    t("Save"), v => twice(v) && set(v.now ?? "", v.password),
    has && el("button", { class: "plain danger", type: "button", onclick: async () => {
      if (await set($("ask").querySelector("[name=now]").value, "")) $("ask").close();
    } }, t("Remove it")));
}
function keys() {
  if ($("ask").open) return;
  askFor(t("Keys for services"), t("They are kept encrypted with your data. They never appear again, not even here, and don't go in copies or programs you share."),
    S.secrets.map(k => [k.name, label(k.name), t(k.set ? "Saved. Type to replace it" : "Paste it here")]), t("Save"), async v => {
      for (const [name, value] of Object.entries(v)) if (value.trim() && !await call("/api/secret", { name, value })) return;
      return true;
    });
}
async function permission(again) {
  const p = S.permission;
  if ($("ask").open) return;
  const list = [p.connects.length && `${t("Send and receive information on the internet, only with:")}\n${p.connects.map(c => `  ${c}`).join("\n")}`,
    p.api && t(p.network ? "Answer other programs on port {}, from any computer in your network" : "Answer other programs on port {}, only on this computer", p.api)].filter(Boolean);
  const yes = await ask([t("\"{}\" wants to:", S.app), ...list, t("Only allow it if you trust who made it."),
    again && p.answer !== null && t(p.answer ? "Now it is allowed." : "Now it is not allowed.")].filter(Boolean).join("\n\n"), t("Allow"), t("Don't allow"));
  await call("/api/permit", { yes });
}
async function apiKey(renew) {
  try {
    const { key } = await send("/api/key", { renew: renew === true });
    const d = $("dialog");
    d.replaceChildren(cross(() => d.close()), el("h2", {}, t("API key")),
      el("p", {}, S.permission?.answer ? t("The API answers at {}", `http://localhost:${S.api}`) : t("The API is off. Turn it on in File, Permissions.")),
      S.api_problem && el("p", { class: "danger" }, told(S.api_problem)),
      el("p", { class: "note" }, t("Other programs send this key in the header Authorization: Bearer KEY. Whoever has it can use the API, so treat it as a password.")),
      el("pre", { class: "key" }, key),
      el("div", { class: "actions" },
        el("button", { class: "main-button", onclick: () => effects.copy({ text: key }) }, t("Copy")),
        el("button", { class: "plain", onclick: () => d.close() }, t("Close")),
        el("button", { class: "plain danger", onclick: async () => {
          if (await ask(t("Create another key? Programs that use this one stop working until they get the new one."), t("Create another"))) apiKey(true);
        } }, t("Create another"))));
    if (!d.open) present(d);
  } catch (e) { complain(trouble(e)); }
}

const TARGETS = [
  ["windows", "Windows", "One .exe that opens with a double-click, on Windows 10 and 11.",
    '<path d="M1 3.2 7.2 2.300v5.500H1zM8 2.2 15 1.200v6.600H8zM1 8.600h6.200v5.500L1 13.200zM8 8.600h7v6.600l-7-1z"/>'],
  ["linux", "Linux", "One .AppImage that opens in its own window, on Ubuntu, Fedora, Mint and others.",
    '<path d="M1.5 2.500h13v11h-13zM3 4v8h10V4zM4 5.3 6.8 8 4 10.700l-.8-.9L5.1 8 3.2 6.200zM7.3 9.800h4v1.200h-4z" fill-rule="evenodd"/>'],
  ["web", "Web", "A site ready for Vercel, Netlify, GitHub Pages or any host. Each screen is a page.",
    '<path d="M8 1a7 7 0 1 0 0 14A7 7 0 0 0 8 1zm4.9 4.300h-2.200a9 9 0 0 0-.9-2.3 5.6 5.6 0 0 1 3.1 2.300zM8 2.400c.5.7 1 1.6 1.3 2.900H6.700C7 4 7.5 3.1 8 2.400zM2.6 9.300a5.5 5.5 0 0 1 0-2.600h2.500a14 14 0 0 0 0 2.600zm.5 1.400h2.200c.2.9.5 1.7.9 2.300a5.6 5.6 0 0 1-3.1-2.300zM5.3 5.300H3.100A5.6 5.6 0 0 1 6.2 3c-.4.6-.7 1.4-.9 2.300zM8 13.600c-.5-.7-1-1.6-1.3-2.900h2.600C9 12 8.5 12.9 8 13.600zm1.5-4.300h-3a12 12 0 0 1 0-2.600h3a12 12 0 0 1 0 2.600zm.3 3.700c.4-.6.7-1.4.9-2.300h2.200A5.6 5.6 0 0 1 9.8 13zm1.1-3.700a14 14 0 0 0 0-2.600h2.500a5.5 5.5 0 0 1 0 2.600z" fill-rule="evenodd"/>'],
];
/** The picture of the app in the sizes that systems use, always square and never cut. */
async function iconSizes(url) {
  const img = new Image();
  img.src = url;
  await img.decode();
  return [256, 128, 64, 48, 32, 16].map(size => {
    const c = Object.assign(document.createElement("canvas"), { width: size, height: size }), g = c.getContext("2d");
    const [w, h] = [img.naturalWidth || size, img.naturalHeight || size], k = size / Math.max(w, h);
    g.imageSmoothingQuality = "high";
    g.drawImage(img, (size - w * k) / 2, (size - h * k) / 2, w * k, h * k);
    return [size, c.toDataURL("image/png").split(",")[1]];
  });
}
/** Turns the app into a program or a page, and asks how. */
async function share() {
  if (editor.dirty()) {
    if (!await ask(t("The code has changes that aren't saved. The export has only what is saved."), t("Save and continue"))) return;
    await editor.save();
    if (editor.dirty()) return;
  }
  const d = $("dialog"), mine = `icon ${S.app}`;
  let web, sizes = null, target = "windows";
  try {
    ({ web } = await send("/api/make", {}));
    sizes = JSON.parse(localStorage.getItem(mine));
  } catch (e) { if (web === undefined) return complain(trouble(e)); }
  const look = el("img", { alt: "" }), back = el("button", { type: "button", class: "plain", onclick: () => pick(null) }, t("Use the icon of rio"));
  const pick = s => {
    sizes = s;
    look.src = s ? `data:image/png;base64,${s[0][1]}` : "/icon.svg";
    back.hidden = !s;
    try { s ? localStorage.setItem(mine, JSON.stringify(s)) : localStorage.removeItem(mine); } catch { /* only not remembered */ }
  };
  const file = el("input", { type: "file", accept: "image/*", hidden: true, onchange: async () => {
    const [picked] = file.files;
    file.value = "";
    if (!picked) return;
    const url = await new Promise(done => { const r = new FileReader(); r.onload = () => done(r.result); r.readAsDataURL(picked); });
    try { pick(await iconSizes(url)); } catch { complain(t("This picture could not be read. Try a PNG or a JPG.")); }
  } });
  const why = el("p", { class: "why", role: "status" }), go = el("button", { class: "main-button", type: "submit" }, t("Export"));
  const choose = id => {
    target = id;
    why.hidden = id !== "web" || !web;
    why.textContent = web ? told(web) : "";
    go.disabled = !why.hidden;
  };
  const f = el("form", { class: "export", onsubmit: async e => {
    e.preventDefault();
    go.disabled = true;
    go.textContent = t("Exporting…");
    try {
      const { ready } = await send("/api/make", { target, icon: sizes ?? [], language: tongue.id });
      d.close();
      if (native) tell("made");
      else download(await send("/api/made", {}), ready);
    } catch (x) {
      why.textContent = trouble(x);
      why.hidden = false;
    }
    go.disabled = false;
    go.textContent = t("Export");
  } }, el("h2", {}, t("Export the app")),
    el("div", { class: "targets", role: "radiogroup", "aria-label": t("Export the app") }, ...TARGETS.map(([id, name, note, art]) => {
      const mark = el("span", { class: "art", "aria-hidden": "true" });
      mark.innerHTML = `<svg viewBox="0 0 16 16">${art}</svg>`;
      return el("label", {}, el("input", { type: "radio", name: "target", value: id, checked: id === target, onchange: () => choose(id) }), mark, el("b", {}, name), el("small", {}, t(note)));
    })),
    why,
    el("div", { class: "icon-choice" }, look, el("div", {}, el("b", {}, t("Icon")),
      el("div", { class: "both" }, el("button", { type: "button", class: "plain", onclick: () => file.click() }, t("Choose a picture…")), back)), file),
    el("p", { class: "note" }, t("Your data never goes along.")),
    el("div", { class: "actions" }, el("button", { class: "plain", type: "button", onclick: () => d.close() }, t("Cancel")), go));
  pick(sizes);
  choose(target);
  d.replaceChildren(cross(() => d.close()), f);
  present(d);
}
// The window asks before closing when there is code to save.
async function closing() {
  if (await saved(t("The code has changes that aren't saved."), t("Save and close"), t("Close without saving"))) tell("quit");
}
function about() {
  const d = $("dialog");
  d.replaceChildren(
    cross(() => d.close()),
    el("div", { class: "about" }, el("img", { src: "/icon.svg", alt: "" }),
      el("div", {}, el("h2", {}, "rio"), el("p", { class: "hub-slogan" }, "Made for vibe coders"))),
    el("p", { class: "about-lead" }, t("Your ideas, running as apps.")),
    el("p", {}, t("Say what you need and watch it become a real app: a CRM, a budget, a planner, anything you can describe. No setup, no servers, no subscriptions.")),
    el("p", {}, t("Everything runs on your computer. Your data is encrypted, stays with you and works offline.")),
    el("p", { class: "note" }, t("Version {}", S?.version ?? "")),
    el("div", { class: "actions" },
      el("button", { class: "main-button", onclick: () => d.close() }, t("Close")),
      el("button", { class: "plain", onclick: () => call("/api/site", {}) }, t("Open the website"))));
  present(d);
}
const ready = () => S && !S.hub && !S.problem && !S.choices && !S.locked && !S.account;
const inApp = () => S && !S.hub;
const MENUS = {
  File: () => [
    !S?.program && ["New project…", newProject, "Ctrl+N"],
    native && !S?.program && ["Open…", openProject, "Ctrl+O"],
    inApp() && !S.program && ["Close project", closeProject],
    inApp() && "-",
    inApp() && !S.program && [editor.label(), () => editor.toggle(), "Ctrl+E"],
    inApp() && ["Reload", () => call("/api/state"), "F5"],
    ready() && !S.program && "-",
    ready() && !S.program && ["Export the app…", share],
    ready() && "-",
    ready() && !S.online && ["Save a copy of the data…", saveCopy],
    ready() && !S.online && ["Restore a copy…", restore],
    ready() && ["Open the data folder", () => call("/api/folder", {})],
    ready() && "-",
    ready() && [S.password ? "Change the password…" : "Create a password…", password],
    ready() && S.secrets.length > 0 && ["Keys for services…", keys],
    (ready() || S?.account) && S.permission && ["Permissions…", () => permission(true)],
    ready() && S.signed && ["Sign out", signOut],
    ready() && S.api && ["API key…", () => apiKey()],
    native && "-",
    native && ["Exit", () => tell("close"), "Alt+F4"],
  ],
  View: () => [
    ...(inApp() && !S.program ? [["Assistant", assistant.toggle, assistant.open() && "✓"], "-"] : []),
    ...[["light", "Light"], ["dark", "Dark"], ["system", "Same as the computer"]]
      .map(([id, text]) => [text, () => theme.set(id), theme.get() === id && "✓"]),
    "-",
    ...[["system", "Language of the computer"], ...Object.entries(tongue.TONGUES)].map(([id, text]) => [text, () => speak(id), tongue.chosen() === id && "✓"]),
    native && "-",
    native && ["Zoom in", () => tell("zoom:in"), "Ctrl +"],
    native && ["Zoom out", () => tell("zoom:out"), "Ctrl −"],
    native && ["Actual size", () => tell("zoom:reset")],
  ],
  Help: () => [["Website", () => call("/api/site", {})], ["About rio", about]],
};
/** Changes the language of the window, which is drawn again. */
async function speak(id) {
  if (id === tongue.chosen()) return;
  if (!await saved(t("Changing the language reloads the window, and the code has changes that aren't saved."), t("Save and change"), t("Change without saving"))) return;
  tongue.set(id);
  if (native) tell("saved");
  location.reload();
}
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
    : el("button", { role: "menuitem", tabindex: "-1", onclick: () => { closeMenu(); i[1](); } }, el("span", {}, meaning(i[0]) ?? i[0]), i[2] && el("kbd", {}, i[2]))));
  button.after(menu);
  button.setAttribute("aria-expanded", "true");
  if (focus) menu.querySelector("button").focus();
}
for (const name of Object.keys(MENUS).filter(n => MENUS[n])) {
  const button = el("button", { role: "menuitem", "aria-haspopup": "menu", "aria-expanded": "false",
    onclick: () => button.getAttribute("aria-expanded") === "true" ? closeMenu() : openMenu(button, name),
    onpointerenter: () => { if (document.querySelector(".menu")) openMenu(button, name); } }, t(name));
  button.dataset.menu = name;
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
    if (menu) openMenu(next, next.dataset.menu, true);
    else next.focus();
  } else if (!menu) openMenu(buttons[at], buttons[at].dataset.menu, true);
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
    "Ctrl+N": !S?.program && !S?.install && newProject, "Ctrl+O": native && !S?.program && !S?.install && openProject,
    "Ctrl+E": inApp() && !S.program && (() => editor.toggle()), "Ctrl+S": () => editor.save() }[key];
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

function problem() {
  document.title = "rio";
  $("name").textContent = t("This app has a problem");
  $("main").replaceChildren(el("div", { class: "choose" },
    el("p", {}, t("rio could not open the app. Your data is safe."), !S.program && ` ${t("Fix it in Code. This window updates when the file is fixed.")}`),
    ...(([where, line, why, ...example]) => [el("pre", {}, told([where, line].filter(Boolean).join("\n\n"))),
      why && el("p", {}, told(why)), why && el("p", { class: "note" }, t("Like this")), why && el("pre", {}, example.join("\n\n"))])(S.problem.split("\n\n")),
    el("button", { class: "main-button", onclick: async e => {
      await navigator.clipboard.writeText(S.problem);
      e.target.textContent = t("Copied");
    } }, t("Copy the message"))));
}

let wondered = false, place = null;
/** Draws what there is now. Only a place that wasn't on the screen moves in: the rest changes where it is. */
function draw() {
  drawPlace();
  const now = S.hub ? "hub" : S.problem ? "problem" : S.choices ? "choices" : S.locked ? "locked" : S.account ? `account ${S.account.needs}` : `screen ${S.at}`;
  if (now === place) return;
  // A page that came already drawn doesn't move when rio takes over.
  const still = place === null && (window.web?.drawn || LOOK);
  place = now;
  if (LOOK && !S.problem) window.frameElement?.classList.add("seen");
  if (still) return;
  motion.enter(S.hub ? $("main").firstElementChild.children : $("main").children, S.hub ? { y: 16, step: 60, duration: 620 } : {});
}
function drawPlace() {
  if (native) tell(`title:${S.app ?? "rio"}`);
  const tabs = (S.screens ?? []).map((s, i) => [s, i]).filter(([s]) => !s.hidden);
  $("tabs").hidden = tabs.length < 2;
  drawWho();
  $("main").removeAttribute("class");
  if (S.hub) return hub();
  if (S.problem) return problem();
  document.title = $("name").textContent = S.app;
  // On the web, a page for each screen has its own title.
  document.title = window.web?.title?.(S.at) ?? S.app;
  looks.theme(S.theme ?? {});
  if (S.choices) return choose();
  if (S.locked) return unlock();
  if (S.account) return account();
  screen = S.at;
  $("tabs").replaceChildren(...tabs.map(([s, i]) =>
    el("button", { "aria-current": i === screen && "page", onclick: () => goTo(i) }, s.name)));
  document.getElementById("drawn")?.remove();
  drawScreen(S.screen);
  wonder();
}
/** Asks for the permission the first time. */
function wonder() {
  if (S.permission?.answer === null && !wondered) {
    wondered = true;
    setTimeout(permission);
  }
}
const addButton = (data, start) => S.data[data].add && el("button", { class: "main-button add", onclick: () => edit(data, null, start) }, t("Add {}", words(data)));

const nothing = (b, q) => q ? t("No {} matches your search.", words(b.data))
  : b.filtered && S.records[b.data].length ? t("Nothing here right now.") : t("No {} yet. Add the first one.", words(b.data));
const listBar = (b, key, fill) => el("div", { class: "bar" },
  b.search.length > 0 && el("input", { type: "search", value: queries[key] ?? "", placeholder: t("Search by {}", words(b.search.join(", "))),
    "aria-label": t("Search"), oninput: e => { queries[key] = e.target.value; fill(); } }), addButton(b.data));
const matches = (b, key) => {
  const q = fold(queries[key] ?? "").trim();
  return [q, rows(b).filter(r => !q || b.search.some(f => fold(show(b.data, r, f)).includes(q)))];
};
/** What happens when a record is chosen: the app's own action, or its form. */
const pick = (b, id) => b.click != null ? call("/api/click", { action: b.click, data: b.data, id }) : edit(b.data, id);
function tick(data, r, name) {
  return el("input", { type: "checkbox", "aria-label": `${label(name)}: ${title(data, r)}`, checked: r.values[name] === "yes", disabled: r.can.change === false,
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
    return [el("div", { class: "chart" }, el("h2", {}, t("{} by {}", label(b.title), words(b.by))),
      bars.length ? el("dl", {}, ...bars.flatMap(([k, v]) => {
        const name = k ? monthName(k) : t("No {}", words(b.by));
        const bar = el("i");
        bar.style.left = `${(Math.min(v, 0) - low) / size * 100}%`;
        bar.style.width = `${Math.abs(v) / size * 100}%`;
        return [el("dt", { title: name }, name), el("dd", { title: `${name}: ${num(v, b.money)}` }, el("span", { class: "track" }, bar), el("b", {}, num(v, b.money)))];
      })) : el("p", { class: "note" }, t("Nothing to show yet.")))];
  },
  cards(b, key) {
    const grid = el("div", { class: "grid" }), none = el("div", { class: "empty" });
    const fill = () => {
      const [q, list] = matches(b, key);
      grid.replaceChildren(...list.map(r => {
        const lit = b.highlight.filter(h => r.calcs[h]);
        const [first, ...rest] = b.columns;
        return el("button", { class: `card${lit.length ? " lit" : ""}`, onclick: () => pick(b, r.id) },
          el("b", {}, show(b.data, r, first) || untitled(b.data)), ...lines(b.data, r, rest),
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
        el("button", { class: "plain", "aria-label": t("Previous month"), onclick: go(-1) }, "‹"),
        el("button", { class: "plain", onclick: go(0) }, t("Today")),
        el("button", { class: "plain", "aria-label": t("Next month"), onclick: go(1) }, "›"),
        el("h2", {}, first.toLocaleDateString(tongue.locale, { month: "long", year: "numeric" })), addButton(b.data)),
        el("div", { class: "month" },
          ...[...Array(7).keys()].map(i => el("b", {}, day(i).toLocaleDateString(tongue.locale, { weekday: "short" }))),
          ...[...Array(weeks * 7).keys()].map(i => {
            const d = day(i), date = today(d);
            return el("div", { class: `day${d.getMonth() !== first.getMonth() ? " out" : ""}${date === today() ? " now" : ""}`,
              onclick: e => { if (field && e.target === e.currentTarget) edit(b.data, null, { [b.by]: date }); } },
              el("span", {}, String(d.getDate())),
              ...list.filter(r => (r.values[b.by] ?? r.calcs[b.by]) === date).map(r =>
                el("button", { onclick: () => pick(b, r.id) }, b.columns.slice(0, 2).filter(c => c !== b.by).map(c => show(b.data, r, c)).filter(Boolean).join(" · ") || around(r) || untitled(b.data))));
          })));
    };
    fill();
    return [box];
  },
  number(b) {
    const value = b.value === "" || b.value == null ? "–" : typeof b.value === "number" ? num(b.value, b.money) : b.value;
    return [el("div", { class: "total" }, el("span", {}, b.title), el("strong", {}, value),
      b.skipped > 0 && el("small", {}, t("{} left out: the value isn't a number", b.skipped)))];
  },
  rows(b) {
    const cells = r => r.map(v => v.length > 300 ? `${v.slice(0, 300)}…` : v);
    if (!b.rows.length) return [el("div", { class: "empty" }, t("Nothing here right now."))];
    if (b.cards) return [el("div", { class: "grid" }, ...b.rows.map(r => el("div", { class: "card" },
      ...cells(r).map((v, i) => i ? v && el("span", {}, `${label(b.columns[i])}: ${v}`) : el("b", {}, v)))))];
    return [el("div", { class: "scroll" }, el("table", { class: "still" }, el("thead", {}, el("tr", {}, ...b.columns.map(c => el("th", {}, label(c))))),
      el("tbody", {}, ...b.rows.map(r => el("tr", {}, ...cells(r).map(v => el("td", {}, v)))))))];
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
        other.length > 0 && column(t("No {}", words(b.by)), other, false))];
  },
  table(b, key) {
    const kinds = Object.fromEntries(S.data[b.data].fields.map(f => [f.name, f.kind]));
    const cls = c => ["number", "money"].includes(kinds[c]) || S.data[b.data].money.includes(c) ? "num" : null;
    const body = el("tbody");
    const none = el("div", { class: "empty" });
    const fill = () => {
      const [q, list] = matches(b, key);
      body.replaceChildren(...list.map(r => {
        const lit = b.highlight.filter(h => r.calcs[h]);
        return el("tr", { class: lit.length > 0 && "lit", onclick: () => pick(b, r.id) },
          ...b.columns.map((c, i) => i ? el("td", { class: cls(c) }, kinds[c] === "check" ? tick(b.data, r, c) : shown(b.data, r, c))
            : el("td", { class: cls(c) }, kinds[c] === "check" && tick(b.data, r, c), el("button", {}, shown(b.data, r, c) || untitled(b.data)),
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
    if (kind === "image" && fileUrl(r.values[c])) return el("img", { class: "cover", src: fileUrl(r.values[c]), alt: label(c), loading: "lazy" });
    // A number or a date alone doesn't say what it is.
    const alone = !kind || kind === "number" || kind === "money" || (kind === "date" && c !== "date");
    return el("span", {}, alone ? `${label(c)}: ${t}` : t);
  });
function card(b, r) {
  const [first, ...rest] = b.columns;
  return el("button", { class: "card", draggable: "true", onclick: () => pick(b, r.id),
    ondragstart: e => e.dataTransfer.setData("text/plain", String(r.id)) },
    el("b", {}, show(b.data, r, first) || untitled(b.data)),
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
  if (f.kind === "one") {
    const list = S.records[f.target].map(r => [String(r.id), title(f.target, r)]).sort((a, b) => a[1].localeCompare(b[1]));
    if (value && !list.some(([id]) => id === value)) list.unshift([value, value]);
    const s = el("select", name, el("option", { value: "" }, t("None")), ...list.map(([id, t]) => el("option", { value: id }, t)));
    s.value = value ?? "";
    return s;
  }
  if (f.kind === "password") return el("input", { ...name, type: "password", autocomplete: "new-password" });
  if (isMedia(f.kind)) return fileInput(f.kind, value, name);
  if (f.kind === "check") return el("input", { ...name, type: "checkbox", value: "yes", checked: value === "yes" });
  if (f.kind === "long") {
    const t = el("textarea", name);
    t.value = value ?? "";
    return t;
  }
  // Anything can be typed, so a date that isn't a date stays visible as text.
  const date = f.kind === "date" && (!value || /^\d{4}-\d{2}-\d{2}$/.test(value));
  return el("input", { ...name, type: date ? "date" : f.kind === "phone" ? "tel" : "text",
    inputmode: { number: "decimal", money: "decimal", email: "email" }[f.kind], autocomplete: "off", value: value ?? "" });
}
/** Keeps the file inside the encrypted data as soon as it is chosen. */
function fileInput(kind, value, name = {}, onset) {
  const box = el("div", { class: "file" });
  const set = v => {
    const url = fileUrl(v);
    const picker = el("input", { type: "file", hidden: true, accept: kind === "file" ? null : `${kind}/*`, onchange: async e => {
      const f = e.target.files[0];
      if (!f) return;
      try {
        const { file } = await send(`/api/upload?name=${encodeURIComponent(f.name)}`, f);
        set(file);
        onset?.(file);
      } catch (x) { complain(trouble(x)); }
    } });
    box.replaceChildren(el("input", { ...name, type: "hidden", value: v ?? "" }), picker,
      ...[url && kind === "image" && el("img", { src: url, alt: "" }),
        url && kind === "video" && el("video", { src: url, controls: true }),
        url && kind === "audio" && el("audio", { src: url, controls: true }),
        url && kind === "file" && el("button", { class: "plain", type: "button", onclick: () => el("a", { href: url, download: "" }).click() }, t("Save it")),
        el("button", { class: "plain", type: "button", onclick: () => picker.click() }, t(url ? "Change" : { image: "Choose an image", video: "Choose a video", audio: "Choose an audio" }[kind] ?? "Choose a file")),
        url && el("button", { class: "plain danger", type: "button", onclick: () => { set(""); onset?.(""); } }, t("Remove"))].filter(Boolean));
  };
  set(value);
  return box;
}
function form(data, values, onsave, kids, hidden) {
  const f = el("form", { onsubmit: async e => {
    e.preventDefault();
    const out = Object.fromEntries(new FormData(f));
    for (const x of fieldsOf(data)) if (x.kind === "check") out[x.name] ??= "no";
    // A date that came filled in only counts when it is what the record is about.
    const own = fieldsOf(data).filter((x, i) => x.kind !== "choice" && x.kind !== "check" && x.name !== hidden && (x.name !== "date" || i === 0));
    if (!hidden && own.length && !own.some(x => out[x.name]?.trim())) return complain(t("Fill in at least one field."));
    const button = f.querySelector("[type=submit]");
    button.disabled = true;
    await onsave(out, f);
    button.disabled = false;
  } }, ...fieldsOf(data).filter(x => x.name !== hidden).map(x => el(isMedia(x.kind) ? "div" : "label", { class: x.kind === "check" ? "check" : isMedia(x.kind) && "label" }, el("span", {}, label(x.name)), input(x, values[x.name]))), ...kids);
  return f;
}
const blank = data => Object.fromEntries(fieldsOf(data).filter(f => f.name === "date").map(f => [f.name, today()]));

function edit(data, id, start) {
  const r = id != null ? find(data, id) : null;
  const d = $("dialog");
  const lists = r ? S.data[data].fields.filter(f => f.kind === "many").map(f => many(data, id, f)) : [];
  d.replaceChildren(cross(() => d.close()), el("h2", {}, r ? title(data, r) : t("Add {}", words(data))),
    form(data, r ? r.values : { ...blank(data), ...start }, async values => {
      if (await call("/api/save", { data, id, values })) d.close();
    }, [el("div", { class: "actions" },
      r?.can.change !== false && el("button", { class: "main-button", type: "submit" }, t("Save")),
      el("button", { class: "plain", type: "button", onclick: () => d.close() }, r?.can.change === false ? t("Close") : t("Cancel")),
      r && r.can.delete !== false && el("button", { class: "plain danger", type: "button", onclick: async () => {
        if (await ask(t("Delete \"{}\"? This can't be undone.", title(data, r)), t("Delete")) && await call("/api/delete", { data, id })) d.close();
      } }, t("Delete")))]), ...lists);
  if (r?.can.change === false) for (const x of d.querySelectorAll(":scope > form :is(input, select, textarea)")) x.disabled = true;
  if (!d.open) present(d);
}

function many(data, id, f) {
  const box = el("div");
  const fill = () => {
    const mine = S.records[f.target].filter(r => f.link && r.values[f.link] ? r.values[f.link] === String(id) : r.owners[data] === id).reverse();
    const [first, ...rest] = fieldsOf(f.target).filter(x => x.name !== f.link);
    box.replaceChildren(el("h3", {}, label(f.name)),
      ...mine.map(r => el("div", { class: "item" },
        el("div", {}, el("p", {}, shown(f.target, r, first.name) || untitled(f.target)),
          el("small", {}, rest.map(x => show(f.target, r, x.name)).filter(Boolean).join(" · "))),
        r.can.delete !== false && el("button", { type: "button", class: "danger", "aria-label": t("Delete {}", words(f.target)), onclick: async () => {
          if (await ask(t("Delete this {}? This can't be undone.", words(f.target)), t("Delete")) && await call("/api/delete", { data: f.target, id: r.id })) fill();
        } }, t("Delete")))),
      S.data[f.target].add && el("div", { class: "sub" }, form(f.target, blank(f.target), async values => {
        if (await call("/api/save", { data: f.target, values, owner: { data, id } })) fill();
      }, [el("button", { class: "plain", type: "submit" }, t("Add {}", words(f.target)))], f.link)));
  };
  fill();
  return box;
}


// The file or the data may have changed outside this window.
addEventListener("focus", () => { if (S && !S.locked && !$("dialog").open && !$("ask").open) call("/api/state"); });
let heard = 0;
/** What happened behind the window: the API, or what runs from time to time. */
async function news() {
  if (!(S?.live || editor.isOpen()) || S.problem || S.hub) return;
  try {
    const n = await send("/api/news", { log: heard });
    for (const [i, text] of n.log) { heard = i; editor.note(text); }
    if (n.changes !== S.changes && !busy && !$("dialog").open) await call("/api/state");
  } catch (e) { /* the next one will try again */ }
}
setInterval(news, 2000);
