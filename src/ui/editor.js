"use strict";
// The bar of an app that can be changed: its code, with highlighting and checks while typing, or the app itself.
// The app always shows the code as it is in the editor. Only saving changes the file.
const editor = (() => {
  const text = $("text"), log = $("log");
  let saved = null;       // the file as last read or saved
  let revision = null;    // which version of the file `saved` is
  let problem = null;     // { line, message }
  let timer, checks = 0;
  let fresh = new Set();  // the lines the assistant just changed
  let replacing = false;
  let writing = null;     // while the assistant writes: { old, line }
  let view = "app";       // what is on the screen: the app, the editor with no code or the code
  let loading = false;

  const post = send;
  const isOpen = () => !$("editbar").hidden;
  const dirty = () => saved !== null && text.value !== saved;
  let warned = false;
  function tellWindow() {
    if (native && dirty() !== warned) tell((warned = dirty()) ? "unsaved" : "saved");
  }

  // ---- drawing the code

  function paint() {
    const painted = paintCode(text.value).map((parts, i) => {
      const mark = writing?.line === i + 1 ? "fresh writing" : problem?.line === i + 1 ? "bad" : fresh.has(i + 1) && "fresh";
      // One block for each line: a long line wraps, and its number stays beside its start.
      return el("div", { class: [mark, parts.block && `in-${parts.block}`].filter(Boolean).join(" ") }, ...parts);
    });
    $("paint").replaceChildren(...painted);
    const state = $("file-state");
    state.className = problem ? "bad" : "";
    state.textContent = writing ? t("The assistant is writing") : problem ? t("Line {}: {}", problem.line, told(problem.message)) : dirty() ? t("Not saved") : "";
    state.title = state.textContent;
    $("why").hidden = !problem?.why || !!writing;
    if (!$("why").hidden) {
      const lines = paintCode(problem.example).map(parts => el("div", {}, ...parts));
      $("why").replaceChildren(el("p", {}, el("b", {}, told(problem.message)), " ", told(problem.why)), el("div", { class: "like" }, el("small", {}, t("Like this")), el("pre", {}, ...lines)));
    }
    $("save-code").disabled = !dirty() || !!writing;
    tellWindow();
  }

  /** Checks the code and, when it works, has the app show it. Nothing is saved. */
  async function check() {
    const mine = ++checks;
    try {
      const found = (await post("/api/draft", { source: text.value })).problem;
      if (mine !== checks) return;
      problem = found;
      paint();
      if (!found) await call("/api/state");
    } catch (e) { /* saving will say it */ }
  }
  function changed(wait = 300) {
    // The mark would point at the wrong line until the next check.
    problem = null;
    paint();
    clearTimeout(timer);
    timer = setTimeout(check, wait);
  }

  /** Brings a line to the middle of what is showing. */
  function reveal(line) {
    const row = $("paint").children[line - 1];
    if (row) $("editor").scrollTop = Math.max(0, row.offsetTop - $("editor").clientHeight / 2);
  }
  function goTo(line) {
    show("code");
    const lines = text.value.split("\n");
    const start = lines.slice(0, line - 1).join("\n").length + (line > 1 ? 1 : 0);
    text.focus({ preventScroll: true });
    text.setSelectionRange(start, start + (lines[line - 1] ?? "").length);
    reveal(line);
  }

  // ---- the file

  function load(file) {
    saved = file.source;
    revision = file.revision;
    text.value = saved;
    problem = null;
    fresh = new Set();
    paint();
    text.dispatchEvent(new Event("loaded"));
  }
  /** Puts the app, the editor or the code on the screen. */
  function show(what) {
    if (what === "editor" && !window.visual) what = "app";
    if (what !== view && (what === "code" || view === "code")) motion.enter([what === "code" ? $("code") : $("main")], { x: what === "code" ? 18 : -18, y: 0, duration: 340 });
    view = what;
    $("code").hidden = what !== "code";
    document.body.classList.toggle("coding", what === "code");
    document.body.classList.toggle("editing", what === "editor");
    $("see-editor").setAttribute("aria-pressed", String(what === "editor"));
    window.visual?.(what === "editor");
    $("see-app").setAttribute("aria-pressed", String(what === "app"));
    $("see-code").setAttribute("aria-pressed", String(what === "code"));
    if (what === "code") {
      $("see-code").classList.remove("alert");
      text.focus({ preventScroll: true });
    }
  }
  async function save(force) {
    if (!isOpen() || !dirty() || writing) return;
    const source = text.value;
    try {
      const done = await post("/api/write", { source, base: saved, force: force === true });
      if (done.conflict) {
        if (await ask(t("The file was changed outside this window. Replace it with what is here?"), t("Replace"))) await save(true);
        return;
      }
      saved = source;
      revision = done.revision;
      paint();
      await call("/api/state");
      report(S.problem);
    } catch (e) {
      complain(trouble(e));
    }
  }
  /**
   * Runs each time the state of the app arrives. Brings the code of an app that can be changed, and brings it
   * again when another program wrote the file, unless there is work here that would be lost.
   */
  async function follow() {
    if (!S || S.hub || S.program || S.locked || S.choices) return void ($("editbar").hidden = true);
    if (loading || writing || (isOpen() && (dirty() || S.revision === revision))) return;
    loading = true;
    try {
      const file = await post("/api/source");
      const first = !isOpen();
      if (!first && (dirty() || file.revision === revision)) return;
      load(file);
      $("editbar").hidden = false;
      if (!first) say(t("{} was changed outside this window", file.name));
      // The page was opened again with changes that weren't saved: the app goes back to the file too.
      if (file.dropped) await call("/api/state");
      report(S.problem);
      // A file that doesn't work gets its line marked.
      if (S.problem) check();
    } catch (e) { /* the next one will try again */ } finally {
      loading = false;
    }
  }

  /** Puts new code in the editor without saving it, as if it had been typed, so undoing works. */
  function replace(source) {
    const old = new Set(text.value.split("\n"));
    // With no code on the screen, nothing may take the place of the field that is being typed in.
    if (view === "editor") {
      text.value = source;
      changed(60);
      return;
    }
    replacing = true;
    text.focus({ preventScroll: true });
    text.select();
    if (!document.execCommand("insertText", false, source) || text.value !== source) text.value = source;
    replacing = false;
    text.setSelectionRange(0, 0);
    fresh = new Set(source.split("\n").map((l, i) => old.has(l) ? 0 : i + 1).filter(Boolean));
    changed();
    if (fresh.size) reveal(Math.min(...fresh));
    return fresh.size;
  }

  /** Shows the code while the assistant writes it: what is new so far, and under it what it hasn't reached yet. */
  function write(code) {
    if (!writing) {
      writing = { old: text.value, line: 0 };
      text.readOnly = true;
      ++checks;
      clearTimeout(timer);
      problem = null;
      show("code");
    }
    const old = writing.old.split("\n"), lines = code.split("\n");
    const now = lines.pop();
    let reached = 0;
    for (const l of lines) {
      const at = l.trim() ? old.indexOf(l, reached) : old[reached] === l ? reached : -1;
      if (at >= 0) reached = at + 1;
    }
    const rest = old.slice(now && old[reached]?.startsWith(now) ? reached + 1 : reached);
    writing.line = lines.length + 1;
    const known = new Set(old);
    fresh = new Set(lines.map((l, i) => known.has(l) ? 0 : i + 1).filter(Boolean));
    text.value = [...lines, now, ...rest].join("\n");
    paint();
    reveal(writing.line);
  }
  /** Ends it, with the code as it was before. What the assistant wrote comes after, as one change. */
  function written() {
    if (!writing) return;
    text.value = writing.old;
    writing = null;
    text.readOnly = false;
    fresh = new Set();
    changed();
  }

  // ---- notes under the code: what went wrong, and what the app writes with log

  function note(what, cls) {
    log.append(el("div", { class: cls }, ...[what].flat()));
    while (log.childElementCount > 100) log.firstChild.remove();
    $("notes").hidden = false;
    log.scrollTop = log.scrollHeight;
    if (cls?.includes("bad") && view !== "code") $("see-code").classList.add("alert");
  }
  function forget(which) {
    for (const n of log.querySelectorAll(which)) n.remove();
    $("notes").hidden = !log.childElementCount;
  }
  /** The problem that keeps the app from opening, or none. Only the latest one stays. */
  function report(message) {
    forget(".stuck");
    if (!message) return;
    const line = Number(message.match(/, line (\d+):/)?.[1]);
    // "file.rio, line 3: what is wrong", and the line itself under it.
    const rest = message.replace(/^.*?, line \d+: /s, "").split(/\n\n([^]*)/);
    note(line ? [el("button", { type: "button", onclick: () => goTo(line) }, t("Line {}", line)), `: ${told(rest[0])}${rest[1] ? `\n\n${rest[1].split("\n\n")[0]}` : ""}`] : told(message), "bad stuck");
  }

  // ---- keys and buttons

  // execCommand keeps the browser's undo history, which setting the value would erase.
  const type = t => document.execCommand("insertText", false, t);
  let leave = false;
  text.addEventListener("input", () => {
    if (!replacing) fresh = new Set();
    changed();
  });
  text.addEventListener("keydown", e => {
    if (e.key === "Escape") return void (leave = true);
    if (e.key === "Tab" && !leave && !e.ctrlKey) {
      e.preventDefault();
      const { selectionStart: a, selectionEnd: b, value } = text;
      if (a === b && !e.shiftKey) type("  ");
      else {
        const from = value.lastIndexOf("\n", a - 1) + 1;
        const block = value.slice(from, b);
        const moved = e.shiftKey ? block.replace(/^ {1,2}/gm, "") : block.replace(/^(?=.)/gm, "  ");
        text.setSelectionRange(from, b);
        type(moved) || text.setRangeText(moved, from, b);
        text.setSelectionRange(a === b ? Math.max(from, a - (block.length - moved.length)) : from, from + moved.length);
        if (a === b) text.selectionEnd = text.selectionStart;
      }
    } else if (e.key === "Enter" && !e.ctrlKey) {
      e.preventDefault();
      const line = text.value.slice(text.value.lastIndexOf("\n", text.selectionStart - 1) + 1, text.selectionStart);
      type("\n" + (/^(memory|display|logic|design|words|  (list|screen|formula|action|every|start|route)|\s+(if|else|for|while|try|otherwise|row|column|box|grid|popup|table|cards|board|calendar|hover|focus|active|phone|dark))\b(?!\s*[-+*/]?=)/.test(line) ? line.match(/^ */)[0] + "  " : line.match(/^ */)[0]));
    }
    leave = false;
  });
  $("save-code").onclick = () => save();
  $("see-app").onclick = () => show("app");
  $("see-editor").onclick = () => show("editor");
  $("see-code").onclick = () => show("code");
  $("clear").onclick = () => forget("div");
  // The empty space under a short file belongs to the code too.
  $("editor").addEventListener("mousedown", e => { if (e.target === $("editor")) { e.preventDefault(); text.focus(); } });
  addEventListener("beforeunload", e => { if (!native && dirty()) e.preventDefault(); });

  return {
    /** Goes from the app to its code and back. */
    toggle: () => show(view === "code" ? "app" : "code"),
    label: () => view === "code" ? "Show the app" : "Show the code",
    see: show, goTo, save, dirty, follow, note, isOpen, replace, write, written, value: () => text.value,
  };
})();
