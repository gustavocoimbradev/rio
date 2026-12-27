"use strict";
// The assistant beside the app: a model that runs on this computer and changes the code when asked.
const assistant = (() => {
  const chat = $("chat"), wish = $("wish"), form = $("say");
  let A = null;          // what Rio says about the models
  let picking = false;   // the list of models is showing
  let job = null;        // the request being answered
  let watching = null;
  let showing = false;
  let warmed = 0;
  const said = [];       // [request, answer] of what was asked before
  const KEY = "rio-model";

  const size = b => b >= 1e9 ? `${(b / 1e9).toFixed(1)} GB` : `${Math.round(b / 1e6)} MB`;
  const here = () => A.models.filter(m => m.installed);
  function chosen() {
    const mine = here();
    return mine.find(m => m.id === localStorage.getItem(KEY)) ?? mine.find(m => m.id === A.best) ?? mine[0];
  }

  async function ask(path, body) {
    A = await send(`/api/ai/${path}`, body);
    draw();
  }
  async function refresh() {
    try { await ask("state"); } catch (e) { /* the next one will try again */ }
    clearTimeout(watching);
    if (A?.models.some(m => m.coming) && showing) watching = setTimeout(refresh, 700);
  }
  const act = (path, model) => ask(path, { model }).then(refresh, e => complain(trouble(e)));

  // ---- choosing a model

  // The page's rules don't allow styles written in the page, so the width is set from here.
  function bar(part) {
    const i = el("i");
    i.style.width = `${(100 * part).toFixed(1)}%`;
    return i;
  }
  function card(m) {
    const coming = m.coming;
    const using = chosen()?.id === m.id;
    return el("div", { class: "model" },
      el("div", { class: "model-top" },
        el("b", {}, m.name), el("span", {}, `${m.model} · ${size(m.size)}`),
        m.id === A.best && !m.installed && el("em", {}, t("Good for this computer")),
        m.installed && using && el("em", {}, t("In use"))),
      el("p", {}, told(m.about), " ", m.tight
        ? el("span", { class: "danger" }, t("It needs {} GB of memory, and this computer has {}: it may be slow or not start.", m.memory, A.memory))
        : t("For computers with {} GB of memory or more.", m.memory)),
      m.problem && el("p", { class: "danger" }, told(m.problem)),
      coming && el("div", { class: "meter", role: "progressbar", "aria-valuenow": Math.round(100 * coming.done / coming.total) }, bar(coming.done / coming.total)),
      el("div", { class: "model-actions" },
        coming && el("span", { class: "note" }, t("{} of {}", size(coming.done), size(coming.total))),
        coming && el("button", { class: "plain", onclick: () => act("cancel", m.id) }, t("Cancel")),
        !coming && !m.installed && el("button", { class: "main-button", onclick: () => act("download", m.id) }, t(m.problem ? "Try again" : "Download")),
        m.installed && !using && el("button", { class: "main-button", onclick: () => { localStorage.setItem(KEY, m.id); picking = false; draw(); } }, t("Use")),
        m.installed && el("button", { class: "plain", onclick: async () => {
          if (await window.ask(t("Delete the {} model from this computer? You can download it again.", m.name), t("Delete"))) act("remove", m.id);
        } }, t("Delete"))));
  }
  function models() {
    const first = !here().length;
    return el("div", { class: "models" },
      el("p", {}, t(first
        ? "This is optional. A small model runs on this computer and helps with the code: what you write never leaves it, and it works without internet. Nothing is downloaded unless you choose one:"
        : "Models on this computer, and the ones you can download:")),
      ...A.models.map(card),
      el("p", { class: "note" }, t("Models this small make many mistakes, and are slow on some computers. Rio checks what they write, and nothing is saved until you save.")),
      !first && el("button", { class: "plain", onclick: () => { picking = false; draw(); } }, t("Back to the chat")));
  }

  // ---- talking

  function bubble(who, ...kids) {
    const b = el("div", { class: `said ${who}` }, ...kids);
    chat.append(b);
    chat.scrollTop = chat.scrollHeight;
    return b;
  }
  const hello = () => el("div", { class: "said rio" },
    t('Say what you want to change, one thing at a time. For example: "add a phone field to clients", or "create a screen with a chart by month".'));

  function draw() {
    if (!A) return;
    // An extra: its button is there only for who has a model, or has it open. The View menu always has it.
    $("see-ai").hidden = !here().length && !showing;
    const mine = here();
    const blocked = A.problem;
    const talking = !blocked && mine.length > 0 && !picking;
    $("ai-tools").replaceChildren(...[
      talking && el("button", { class: "link", onclick: () => { picking = true; draw(); refresh(); } }, t("{} model", chosen().name)),
      talking && chat.childElementCount > 1 && job === null && el("button", { class: "link", onclick: () => { said.length = 0; chat.replaceChildren(hello()); draw(); } }, t("Clear")),
    ].filter(Boolean));
    const list = $("models");
    if (blocked) {
      list.hidden = false;
      form.hidden = chat.hidden = true;
      return list.replaceChildren(el("p", { class: "note" },
        `${told(A.problem)} ${t("You can still ask any AI: send it the guide at {} with your request, and paste the code it gives you here.", "gustavocoimbradev.github.io/rio-lang/llms-full.txt")}`));
    }
    const choose = picking || !mine.length;
    list.hidden = !choose;
    form.hidden = chat.hidden = choose;
    if (choose) return list.replaceChildren(models());
    if (!chat.childElementCount) chat.append(hello());
  }

  function finish(wait, request, before, r) {
    wait.classList.remove("waiting");
    if (r.stopped) return wait.replaceChildren(t("Stopped."));
    if (r.problem) {
      wait.classList.add("bad");
      if (!r.source) return wait.replaceChildren(told(r.problem));
      // What was written isn't lost: it can be kept and fixed, by hand or by asking again.
      const keep = el("small", {}, el("button", { class: "link", onclick: () => {
        editor.replace(r.source);
        editor.see("code");
        keep.replaceChildren(t("The code is in the editor, not saved. Fix the line marked, or ask me to fix it."));
      } }, t("Keep the code and fix it")));
      return wait.replaceChildren(told(r.problem), keep);
    }
    const note = r.note || (r.source ? t("Done.") : "");
    said.push([request, note]);
    if (!r.source) return wait.replaceChildren(note);
    if (r.source === before) return wait.replaceChildren(note, el("small", {}, t("Nothing changed in the code.")));
    const lines = editor.replace(r.source);
    const after = r.source;
    // The app already shows it, but nothing is saved until the person says so.
    const done = el("small", {}, `${lines === 1 ? t("1 line changed, not saved yet.") : t("{} lines changed, not saved yet.", lines)} `,
      el("button", { class: "link", onclick: async () => {
        await editor.save();
        if (!editor.dirty()) done.replaceChildren(t("Saved."));
      } }, t("Save")), " · ",
      el("button", { class: "link", onclick: () => {
        if (editor.value() !== after && editor.value() !== before) return complain(t("The code changed after this answer, so it can't be undone from here."));
        editor.replace(before);
        done.replaceChildren(t("Undone."));
      } }, t("Undo")));
    wait.replaceChildren(note, done);
  }

  async function follow(wait, request, before) {
    let seen = 0, round = 0, written = "";
    const stage = el("b", {}, t("Starting")), words = el("span", {});
    wait.replaceChildren(stage, words);
    while (job !== null) {
      await new Promise(r => setTimeout(r, 120));
      let f;
      try {
        f = await send("/api/ai/follow", { job, seen, round });
      } catch (e) {
        f = { done: true, result: { problem: trouble(e) } };
      }
      if (f.text != null) {
        written = f.restarted ? f.text : written + f.text;
        seen = f.at;
        round = f.round;
        // The code goes to the editor as it is written. The chat has only the words.
        const code = written.match(/```[^\n]*\n([\s\S]*?)(\n```|$)/);
        if (code && (f.text || f.restarted)) editor.write(code[1]);
        stage.textContent = t(code && f.stage === "Thinking" ? "Writing the code" : f.stage || "Starting");
        words.textContent = code || written.startsWith("`") ? "" : written;
      }
      if (f.done) {
        job = null;
        editor.written();
        finish(wait, request, before, f.result ?? { problem: "The assistant stopped." });
      }
      chat.scrollTop = chat.scrollHeight;
    }
    $("send-wish").textContent = t("Send");
    wish.disabled = false;
    wish.focus();
  }

  form.onsubmit = async e => {
    e.preventDefault();
    if (job !== null) {
      send("/api/ai/stop", { job }).catch(() => {});
      return;
    }
    const request = wish.value.trim();
    if (!request) return;
    const before = editor.value();
    bubble("me", request);
    const wait = bubble("rio waiting", t("Starting"));
    try {
      job = (await send("/api/ai/ask", { model: chosen().id, source: before, text: request, before: said.slice(-3) })).job;
    } catch (x) {
      wait.classList.remove("waiting");
      wait.classList.add("bad");
      return wait.replaceChildren(trouble(x));
    }
    wish.value = "";
    wish.disabled = true;
    wish.style.height = "";
    $("send-wish").textContent = t("Stop");
    follow(wait, request, before);
  };
  wish.addEventListener("keydown", e => {
    if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); form.requestSubmit(); }
  });
  wish.addEventListener("input", () => {
    // Someone writing a request is about to need the model: it loads while they type.
    if (Date.now() - warmed > 60000 && chosen()) {
      warmed = Date.now();
      send("/api/ai/warm", { model: chosen().id }).catch(() => {});
    }
    wish.style.height = "";
    wish.style.height = `${Math.min(wish.scrollHeight, 120)}px`;
  });

  // ---- showing and hiding

  function show(on) {
    showing = on;
    motion.pane($("ai"), on);
    $("see-ai").setAttribute("aria-pressed", String(on));
    draw();
    if (!on) return clearTimeout(watching);
    refresh().then(() => { if (!wish.disabled && !form.hidden) wish.focus({ preventScroll: true }); });
  }
  $("see-ai").onclick = () => show(!showing);
  $("close-ai").onclick = () => show(false);

  refresh();

  return { busy: () => job !== null, open: () => showing, toggle: () => show(!showing) };
})();
