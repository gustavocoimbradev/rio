"use strict";
// The search over all the docs, the list of pages on a phone, and the place in the page.
const find = document.getElementById("find"), found = document.getElementById("found"), pages = document.getElementById("pages");
const plain = text => text.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
let all, chosen = 0;
const ready = () => all ??= fetch(`${up}docs/${document.querySelector("[data-old]") ? location.pathname.match(/docs\/([\d.]+)\//)[1] + "/" : ""}find.json`).then(r => r.json()).then(list => list.map(([name, where, about, to]) => ({ name, where, about, to, key: plain(name), text: plain(`${name} ${where} ${about}`) })));

/** The best first: what starts with the words, then a word that starts with them, then the rest. */
function best(list, asked) {
  const words = asked.split(/\s+/), points = x => x.key === asked ? 0 : x.key.startsWith(asked) ? 1 : x.key.split(/[^\p{L}\p{N}]+/u).some(w => w.startsWith(asked)) ? 2 : x.key.includes(asked) ? 3 : 4;
  return list.filter(x => words.every(w => x.text.includes(w))).map((x, i) => [points(x), i, x]).sort((a, b) => a[0] - b[0] || a[1] - b[1]).slice(0, 12).map(x => x[2]);
}
function choose(n) {
  const links = found.querySelectorAll("a");
  if (!links.length) return;
  chosen = (n + links.length) % links.length;
  links.forEach((a, i) => a.setAttribute("aria-selected", i === chosen));
  links[chosen].scrollIntoView({ block: "nearest" });
}
function close() { found.hidden = true; find.setAttribute("aria-expanded", "false"); }
async function search() {
  const asked = plain(find.value.trim());
  if (!asked) return close();
  const list = best(await ready(), asked);
  if (plain(find.value.trim()) !== asked) return;
  found.replaceChildren(...list.map(x => el("a", { href: up + x.to, role: "option", onclick: close }, el("b", {}, x.name), el("small", {}, x.where), ...(x.about ? [el("span", {}, x.about)] : []))));
  if (!list.length) found.textContent = found.dataset.none;
  found.hidden = false;
  find.setAttribute("aria-expanded", "true");
  choose(0);
}
find.addEventListener("focus", ready);
find.addEventListener("input", search);
find.addEventListener("keydown", x => {
  if (x.key === "ArrowDown" || x.key === "ArrowUp") { x.preventDefault(); choose(chosen + (x.key === "ArrowDown" ? 1 : -1)); }
  else if (x.key === "Enter") found.querySelector("[aria-selected=true]")?.click();
  else if (x.key === "Escape") { find.value = ""; close(); }
});
addEventListener("keydown", x => {
  if (x.key === "/" && !x.ctrlKey && !x.metaKey && !/^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement.tagName)) { x.preventDefault(); find.focus(); }
});
addEventListener("click", x => { if (!x.target.closest(".find")) close(); });

const version = document.getElementById("version");
if (version) version.onchange = () => { location.href = version.value; };
// Coming back to the page, the browser would keep the one that was chosen.
addEventListener("pageshow", () => { if (version) version.value = [...version.options].find(o => o.defaultSelected).value; });

pages.onclick = () => pages.setAttribute("aria-expanded", pages.parentElement.classList.toggle("open"));
// The page being read is in sight in a long list.
const list = document.querySelector(".guide"), here = list.querySelector("nav [aria-current]");
if (here && here.offsetTop > list.clientHeight - 80) list.scrollTop = here.offsetTop - list.clientHeight / 2;

const toc = [...document.querySelectorAll(".toc a")].map(a => [a, document.getElementById(decodeURIComponent(a.hash.slice(1)))]);
if (toc.length) {
  const follow = () => {
    const end = innerHeight + scrollY >= document.documentElement.scrollHeight - 4;
    const now = end ? toc.at(-1) : toc.findLast(([, h]) => h.getBoundingClientRect().top < 130) ?? toc[0];
    for (const [a] of toc) a.toggleAttribute("aria-current", a === now[0]);
  };
  addEventListener("scroll", follow, { passive: true });
  follow();
}
