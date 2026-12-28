"use strict";
// The list on the side follows the reading, and the search leaves only what matches.
const box = document.querySelector(".glossary"), side = box.querySelector(".side nav"), find = document.getElementById("find");
const terms = [...box.querySelectorAll("dl > div")].map(e => ({ e, link: side.querySelector(`a[href="#${e.id}"]`), text: plain(e.textContent) }));
function plain(text) { return text.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase(); }

function mark(term) {
  side.querySelector("[aria-current]")?.removeAttribute("aria-current");
  term.link.setAttribute("aria-current", "true");
  // Only the list moves, never the page.
  const list = side.parentElement, top = term.link.getBoundingClientRect().top - list.getBoundingClientRect().top;
  if (top < 60 || top > list.clientHeight - 60) list.scrollTop += top - list.clientHeight / 2;
}
let chosen = 0;
side.addEventListener("click", x => {
  const term = terms.find(t => t.link === x.target);
  if (term) { chosen = Date.now(); mark(term); }
});
let waiting = false;
addEventListener("scroll", () => {
  if (waiting || Date.now() - chosen < 900) return;
  waiting = true;
  requestAnimationFrame(() => {
    waiting = false;
    const here = terms.find(t => !t.e.hidden && t.e.getBoundingClientRect().bottom > 110);
    if (here) mark(here);
  });
}, { passive: true });
const start = terms.find(t => `#${t.e.id}` === location.hash);
if (start) { chosen = Date.now(); mark(start); }

find.addEventListener("input", () => {
  const asked = plain(find.value.trim());
  for (const t of terms) t.e.hidden = t.link.hidden = !t.text.includes(asked);
  for (const s of box.querySelectorAll("section")) s.hidden = !s.querySelector("dl > div:not([hidden])");
  for (const i of side.querySelectorAll("i")) {
    let next = i.nextElementSibling;
    while (next?.hidden && next.tagName === "A") next = next.nextElementSibling;
    i.hidden = next?.tagName !== "A";
  }
  document.getElementById("none").hidden = terms.some(t => !t.e.hidden);
  if (asked) scrollTo({ top: 0 });
});
