"use strict";
// The course: what was already done stays in this browser, and a lesson knows by itself when each thing is done.
const done = (() => {
  let list = [];
  try { list = JSON.parse(localStorage.getItem("learned")) ?? []; } catch { /* starts from zero */ }
  return { has: s => list.includes(s), size: () => list.length, add(s) {
    if (!list.includes(s)) list.push(s);
    try { localStorage.setItem("learned", JSON.stringify(list)); } catch { /* not kept */ }
  } };
})();

// ---- the river, with all the lessons
const river = document.getElementById("river");
if (river) {
  const stops = [...river.querySelectorAll("[data-lesson]")];
  let next;
  for (const s of stops) {
    const did = done.has(s.dataset.lesson);
    s.classList.toggle("done", did);
    if (did) s.querySelector(".was").hidden = false;
    else next ??= s;
  }
  next?.classList.add("next");
  if (done.size()) {
    const go = document.getElementById("go");
    go.textContent = next ? go.dataset.on : go.dataset.again;
    if (next) go.href = next.querySelector("a").href;
  }
}

// ---- one lesson
const box = document.getElementById("lesson");
if (box) {
  const about = JSON.parse(box.textContent), work = document.getElementById("work");
  const goals = [...document.querySelectorAll(".goals > li")], page = document.body;
  const met = goals.map(() => false);
  function tick(i) {
    if (met[i]) return;
    met[i] = true;
    goals[i].classList.add("met");
    goals[i].querySelector(".tick").setAttribute("aria-label", about.done);
    const n = met.filter(Boolean).length;
    page.style.setProperty("--rise", n / met.length);
    if (n < met.length) return;
    done.add(about.slug);
    page.classList.add("passed");
    document.getElementById("well").textContent = about.well;
    document.getElementById("end")?.removeAttribute("hidden");
  }
  const did = {
    add: (path, b) => path === "/api/save" && b.id == null,
    edit: (path, b) => path === "/api/save" && b.id != null,
    check: (path, b) => path === "/api/use" && b.value === true,
    press: (path, b) => path === "/api/use" && b.act != null,
  };
  /** Hears everything the app does. Code only counts when rio accepts it. */
  function heard(path, body, answer) {
    if (answer.error) return;
    about.goals.forEach((g, i) => {
      if (did[g] ? did[g](path, body) : path === "/api/draft" && !answer.problem && new RegExp(g, "mu").test(body.source)) tick(i);
    });
  }
  const listen = () => { const web = work.contentWindow.web; if (web) web.heard = heard; };
  work.addEventListener("load", listen);
  listen();

  document.getElementById("show").onclick = () => work.contentWindow.web.write(about.answer);
  document.getElementById("reset").onclick = () => work.contentWindow.location.reload();
  const code = () => work.contentWindow.web?.code() ?? about.answer;
  const save = document.getElementById("keep");
  if (save) save.onclick = () => {
    const a = el("a", { href: URL.createObjectURL(new Blob([code()], { type: "text/plain" })), download: about.file });
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 5000);
  };
  const play = document.getElementById("play-it");
  if (play) play.onclick = async e => { e.preventDefault(); location.href = `${play.href}#code=${await pack(code())}`; };
}
