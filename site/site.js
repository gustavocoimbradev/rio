"use strict";
function el(tag, props = {}, ...kids) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) k.startsWith("on") ? (e[k] = v) : k === "class" ? (e.className = v) : e.setAttribute(k, v);
  e.append(...kids);
  return e;
}
const { up, root } = document.body.dataset, words = JSON.parse(document.body.dataset.say);
const tongue = document.getElementById("tongue");
tongue.onchange = () => { location.href = tongue.value + location.search + location.hash; };
// Going back brings the page as it was left, with the other language chosen.
addEventListener("pageshow", () => { for (const o of tongue.options) o.selected = o.defaultSelected; });
document.getElementById("look").onclick = () => theme.set(document.documentElement.dataset.theme === "dark" ? "light" : "dark");

/** Puts code in a link, small enough to send to someone. */
async function pack(code) {
  const small = new Blob([code]).stream().pipeThrough(new CompressionStream("deflate-raw"));
  const bytes = new Uint8Array(await new Response(small).arrayBuffer());
  return btoa(String.fromCharCode(...bytes)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}
async function copy(text, button) {
  const was = button.textContent;
  try { await navigator.clipboard.writeText(text); button.textContent = words["Copied"]; } catch { button.textContent = words["Could not copy"]; }
  setTimeout(() => { button.textContent = was; }, 1600);
}

// Code gets its colors, a way to copy it and, when it is a whole app, a way to run it.
for (const box of document.querySelectorAll(".code")) {
  const code = box.querySelector("code"), text = code.textContent;
  if (!box.closest("[data-old]") && /^(app|memory|display|logic|design|words)\b/m.test(text) && !/^(irm|curl|https?:|&)/.test(text)) {
    code.replaceChildren(...paintCode(text).flatMap((parts, i) => [i ? "\n" : "", ...(parts.block ? [el("span", { class: `in-${parts.block}` }, ...parts)] : parts)]));
  }
  const tools = el("div", { class: "tools" }, el("button", { type: "button", onclick: e => copy(text, e.target) }, words["Copy"]));
  if (box.dataset.run != null) {
    const link = el("a", { href: `${up}playground/${box.dataset.run ? `?${box.dataset.run}` : ""}` }, words["Open in the playground"]);
    if (!box.dataset.run) pack(text).then(p => { link.href = `${up}playground/#code=${p}`; });
    tools.append(link);
  }
  box.append(tools);
}

for (const code of document.querySelectorAll("[data-paint]")) code.replaceChildren(...paintCode(code.textContent).flatMap((parts, i) => i ? ["\n", ...parts] : parts));

// Made here and not in a frame, because what a frame makes is lost when it goes away.
let engine;
window.rioEngine = () => engine ??= fetch(`${root}app/rio.wasm`).then(r => r.arrayBuffer()).then(b => WebAssembly.compile(b));

// Apps run only while they are near the window, so a page with many of them stays light.
const near = new IntersectionObserver(all => {
  for (const { target: f, isIntersecting: on } of all) {
    if (on && !f.src) f.src = f.dataset.src;
    else if (!on && f.src && f.classList.contains("small")) f.removeAttribute("src");
  }
}, { rootMargin: "250px" });
for (const f of document.querySelectorAll("iframe.live")) near.observe(f);

// The download page shows which system the person is on.
const system = document.querySelector(`[data-system="${/Windows/.test(navigator.userAgent) ? "windows" : /Linux/.test(navigator.userAgent) && !/Android/.test(navigator.userAgent) ? "linux" : ""}"]`);
if (system) {
  system.classList.add("mine");
  system.querySelector("h2").append(" ", el("small", {}, words["Your system"]));
}
