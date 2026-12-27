"use strict";
// The assistant beside the app: free models online, or one that runs on this computer. It changes the code when asked.
const assistant = (() => {
  const chat = $("chat"), wish = $("wish"), form = $("say");
  let A = null;          // what Nyx says about the models
  let picking = false;   // the list of models is showing
  let job = null;        // the request being answered
  let watching = null;
  let showing = false;
  let warmed = 0;
  const said = [];       // [request, answer] of what was asked before
  const KEY = "nyx-model";

  const size = b => b >= 1e9 ? `${(b / 1e9).toFixed(1)} GB` : `${Math.round(b / 1e6)} MB`;
  const ONLINE = { id: "online", name: "Online" };
  const here = () => [...(A.online.connected ? [ONLINE] : []), ...(A.problem ? [] : A.models.filter(m => m.installed))];
  function chosen() {
    const mine = here();
    return mine.find(m => m.id === localStorage.getItem(KEY)) ?? mine.find(m => m === ONLINE) ?? mine.find(m => m.id === A.best) ?? mine[0];
  }

  async function ask(path, body) {
    const waited = A?.online.waiting;
    A = await send(`/api/ai/${path}`, body);
    if (waited && A.online.connected) {
      localStorage.setItem(KEY, ONLINE.id);
      picking = false;
    }
    draw();
  }
  async function refresh() {
    try { await ask("state"); } catch (e) { /* the next one will try again */ }
    clearTimeout(watching);
    if ((A?.online.waiting || A?.models.some(m => m.coming)) && showing) watching = setTimeout(refresh, 700);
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
        m.id === A.best && !m.installed && el("em", {}, "Good for this computer"),
        m.installed && using && el("em", {}, "In use")),
      el("p", {}, m.about, " ", m.tight
        ? el("span", { class: "danger" }, `It needs ${m.memory} GB of memory, and this computer has ${A.memory}: it may be slow or not start.`)
        : `For computers with ${m.memory} GB of memory or more.`),
      m.problem && el("p", { class: "danger" }, m.problem),
      coming && el("div", { class: "meter", role: "progressbar", "aria-valuenow": Math.round(100 * coming.done / coming.total) }, bar(coming.done / coming.total)),
      el("div", { class: "model-actions" },
        coming && el("span", { class: "note" }, `${size(coming.done)} of ${size(coming.total)}`),
        coming && el("button", { class: "plain", onclick: () => act("cancel", m.id) }, "Cancel"),
        !coming && !m.installed && el("button", { class: "main-button", onclick: () => act("download", m.id) }, m.problem ? "Try again" : "Download"),
        m.installed && !using && el("button", { class: "main-button", onclick: () => { localStorage.setItem(KEY, m.id); picking = false; draw(); } }, "Use"),
        m.installed && el("button", { class: "plain", onclick: async () => {
          if (await window.ask(`Delete the ${m.name} model from this computer? You can download it again.`, "Delete")) act("remove", m.id);
        } }, "Delete")));
  }
  function online() {
    const o = A.online, using = chosen()?.id === ONLINE.id;
    return el("div", { class: "model" },
      el("div", { class: "model-top" }, el("b", {}, "Online"), el("span", {}, "OpenRouter · free"),
        el("em", {}, using ? "In use" : "Recommended")),
      el("p", {}, "Much stronger models, with nothing to download. You sign in once in your browser. No card, and about 50 requests a day."),
      el("p", {}, "Your requests and the code of the app go to OpenRouter and to the free model that answers, which may use them to improve itself. The data saved in your apps is never sent."),
      o.problem && el("p", { class: "danger" }, o.problem),
      el("div", { class: "model-actions" },
        o.waiting && el("span", { class: "note" }, "Waiting for you in the browser…"),
        o.waiting && el("button", { class: "plain", onclick: () => navigator.clipboard.writeText(o.link).then(() => say("Address copied. Paste it in your browser.")) }, "Copy the address"),
        o.waiting && el("button", { class: "plain", onclick: () => act("disconnect") }, "Cancel"),
        !o.waiting && !o.connected && el("button", { class: "main-button", onclick: () => act("connect") }, "Connect for free"),
        o.connected && !using && el("button", { class: "main-button", onclick: () => { localStorage.setItem(KEY, ONLINE.id); picking = false; draw(); } }, "Use"),
        o.connected && el("button", { class: "plain", onclick: async () => {
          if (await window.ask("Disconnect the online assistant? You can connect again when you want.", "Disconnect")) act("disconnect");
        } }, "Disconnect")));
  }
  function models() {
    const first = !here().length;
    return el("div", { class: "models" },
      el("p", {}, first
        ? "The assistant changes the code for you. Choose how it works:"
        : "How the assistant works:"),
      online(),
      el("h3", {}, "On this computer"),
      el("p", {}, "Weaker and slower, but private: nothing you write leaves the computer, and it works without internet."),
      ...(A.problem ? [el("p", { class: "note" }, A.problem)] : A.models.map(card)),
      el("p", { class: "note" }, "Any model makes mistakes. Nyx checks what they write, and nothing is saved until you save."),
      !first && el("button", { class: "plain", onclick: () => { picking = false; draw(); } }, "Back to the chat"));
  }

  // ---- talking

  function bubble(who, ...kids) {
    const b = el("div", { class: `said ${who}` }, ...kids);
    chat.append(b);
    chat.scrollTop = chat.scrollHeight;
    return b;
  }
  const hello = () => el("div", { class: "said nyx" },
    "Say what you want to change, one thing at a time. For example: ", el("i", {}, "add a phone field to clients"), ", or ", el("i", {}, "create a screen with a chart by month"), ".");

  function draw() {
    if (!A) return;
    const mine = here();
    const talking = mine.length > 0 && !picking;
    $("ai-tools").replaceChildren(...[
      talking && el("button", { class: "link", onclick: () => { picking = true; draw(); refresh(); } }, chosen() === ONLINE ? "Online" : `${chosen().name} model`),
      talking && chat.childElementCount > 1 && job === null && el("button", { class: "link", onclick: () => { said.length = 0; chat.replaceChildren(hello()); draw(); } }, "Clear"),
    ].filter(Boolean));
    const list = $("models");
    const choose = picking || !mine.length;
    list.hidden = !choose;
    form.hidden = chat.hidden = choose;
    if (choose) return list.replaceChildren(models());
    if (!chat.childElementCount) chat.append(hello());
  }

  function finish(wait, request, before, r) {
    wait.classList.remove("waiting");
    if (r.stopped) return wait.replaceChildren("Stopped.");
    if (r.problem) {
      wait.classList.add("bad");
      if (!r.source) return wait.replaceChildren(r.problem);
      // What was written isn't lost: it can be kept and fixed, by hand or by asking again.
      const keep = el("small", {}, el("button", { class: "link", onclick: () => {
        editor.replace(r.source);
        editor.see("code");
        keep.replaceChildren("The code is in the editor, not saved. Fix the line marked, or ask me to fix it.");
      } }, "Keep the code and fix it"));
      return wait.replaceChildren(r.problem, keep);
    }
    const note = r.note || (r.source ? "Done." : "");
    said.push([request, note]);
    if (!r.source) return wait.replaceChildren(note);
    if (r.source === before) return wait.replaceChildren(note, el("small", {}, "Nothing changed in the code."));
    const lines = editor.replace(r.source);
    const after = r.source;
    // The app already shows it, but nothing is saved until the person says so.
    const done = el("small", {}, `${lines} ${lines === 1 ? "line" : "lines"} changed, not saved yet. `,
      el("button", { class: "link", onclick: async () => {
        await editor.save();
        if (!editor.dirty()) done.replaceChildren("Saved.");
      } }, "Save"), " · ",
      el("button", { class: "link", onclick: () => {
        if (editor.value() !== after && editor.value() !== before) return complain("The code changed after this answer, so it can't be undone from here.");
        editor.replace(before);
        done.replaceChildren("Undone.");
      } }, "Undo"));
    wait.replaceChildren(note, done);
  }

  async function follow(wait, request, before) {
    let seen = 0, round = 0, written = "";
    const stage = el("b", {}, "Starting"), words = el("span", {});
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
        stage.textContent = code && f.stage === "Thinking" ? "Writing the code" : f.stage || "Starting";
        words.textContent = code || written.startsWith("`") ? "" : written;
      }
      if (f.done) {
        job = null;
        editor.written();
        finish(wait, request, before, f.result ?? { problem: "The assistant stopped." });
      }
      chat.scrollTop = chat.scrollHeight;
    }
    $("send-wish").textContent = "Send";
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
    const wait = bubble("nyx waiting", "Starting");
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
    $("send-wish").textContent = "Stop";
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
    if (!on) return clearTimeout(watching);
    refresh().then(() => { if (!wish.disabled && !form.hidden) wish.focus({ preventScroll: true }); });
  }
  $("see-ai").onclick = () => show(!showing);
  $("close-ai").onclick = () => show(false);

  return { busy: () => job !== null };
})();
