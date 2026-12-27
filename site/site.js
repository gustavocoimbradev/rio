"use strict";
function el(tag, props = {}, ...kids) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) k.startsWith("on") ? (e[k] = v) : k === "class" ? (e.className = v) : e.setAttribute(k, v);
  e.append(...kids);
  return e;
}
const up = document.body.dataset.up;
document.getElementById("look").onclick = () => theme.set(document.documentElement.dataset.theme === "dark" ? "light" : "dark");

/** Puts code in a link, small enough to send to someone. */
async function pack(code) {
  const small = new Blob([code]).stream().pipeThrough(new CompressionStream("deflate-raw"));
  const bytes = new Uint8Array(await new Response(small).arrayBuffer());
  return btoa(String.fromCharCode(...bytes)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}
async function copy(text, button) {
  const was = button.textContent;
  try { await navigator.clipboard.writeText(text); button.textContent = "Copied"; } catch { button.textContent = "Could not copy"; }
  setTimeout(() => { button.textContent = was; }, 1600);
}

// Code gets its colors, a way to copy it and, when it is a whole app, a way to run it.
for (const box of document.querySelectorAll(".code")) {
  const code = box.querySelector("code"), text = code.textContent;
  if (/^(app|data|screen|theme|style|every|total|state|function|action|route) ?/m.test(text) && !/^(irm|https?:|&)/.test(text)) {
    code.replaceChildren(...paintCode(text).flatMap((parts, i) => i ? ["\n", ...parts] : parts));
  }
  const tools = el("div", { class: "tools" }, el("button", { type: "button", onclick: e => copy(text, e.target) }, "Copy"));
  if (box.dataset.run != null) {
    const link = el("a", { href: `${up}playground/${box.dataset.run ? `?${box.dataset.run}` : ""}` }, "Open in the playground");
    if (!box.dataset.run) pack(text).then(p => { link.href = `${up}playground/#code=${p}`; });
    tools.append(link);
  }
  box.append(tools);
}

// Made here and not in a frame, because what a frame makes is lost when it goes away.
let engine;
window.nyxEngine = () => engine ??= fetch(`${up}app/nyx.wasm`).then(r => r.arrayBuffer()).then(b => WebAssembly.compile(b));

// Apps run only while they are near the window, so a page with many of them stays light.
const near = new IntersectionObserver(all => {
  for (const { target: f, isIntersecting: on } of all) {
    if (on && !f.src) f.src = f.dataset.src;
    else if (!on && f.src && f.classList.contains("small")) f.removeAttribute("src");
  }
}, { rootMargin: "250px" });
for (const f of document.querySelectorAll("iframe.live")) near.observe(f);
