"use strict";
// The editor for .nyx files, with its own highlighting, checks while typing and a console.
const editor = (() => {
  const text = $("text"), log = $("log"), command = $("command");
  let saved = null;       // the file as last read or saved
  let revision = null;    // which version of the file `saved` is
  let problem = null;     // { line, message }
  let timer, checks = 0;
  const history = [];
  let at = 0;

  const post = send;
  const isOpen = () => !$("code").hidden;
  const dirty = () => saved !== null && text.value !== saved;
  let told = false;
  function tellWindow() {
    if (native && dirty() !== told) tell((told = dirty()) ? "unsaved" : "saved");
  }

  // ---- highlighting

  const TOP = /^(app|data|total|state|function|action|every|route|theme|style|screen)$/;
  const BLOCKS = /^(text|title|subtitle|code|image|video|audio|link|button|input|area|check|select|upload|row|column|box|grid|divider|space|dialog|form|number|chart|table|cards|board|calendar|search|highlight|sort|click)$/;
  const WORDS = /^(in|and|or|not|where|by|today|now|days?|down|limit|if|then|else|for|while|break|continue|return|try|otherwise|add|delete|show|log|stop|go|open|new|as|with|do|from|to|public|hidden|yes|no|empty|this)$/;
  const PIECES = /("(?:[^"\\]|\\.)*"?)|(\d+(?:\.\d+)*)|([\p{L}_][\p{L}\p{N}_]*)|(\s+)|(.)/gu;

  let long = false;
  function paintLine(line, inside) {
    const out = [];
    if (long || line.includes('"""')) {
      // Texts of many lines.
      const marks = line.split('"""').length - 1;
      const before = long ? "" : line.slice(0, line.indexOf('"""'));
      long = marks % 2 ? !long : long;
      return [...(before ? paintLine(before, inside) : []), el("span", { class: "str" }, line.slice(before.length))];
    }
    const put = (cls, t) => out.push(cls ? el("span", { class: cls }, t) : t);
    const top = !line.startsWith(" ");
    const colon = line.indexOf(":"), equals = line.search(/(?<![<>=!])=(?!=)/);
    const listing = inside === "data" && !top && equals < 0;
    let words = 0;
    for (const m of line.matchAll(PIECES)) {
      const [t, str, num, word, space] = m;
      const rest = line.slice(m.index + t.length);
      if (str) put("str", t);
      else if (num) put("num", t);
      else if (space) put("", t);
      else if (word) {
        words++;
        if (top && words === 1 && TOP.test(t)) put("block", t);
        else if (top && words === 2) put("def", t);
        else if (!top && inside === "screen" && words === 1 && BLOCKS.test(t)) put("kw", t);
        else if (inside === "app" && !top && words === 1) put("def", t);
        else if (/^(theme|style)$/.test(inside) && !top && m.index < colon) put("def", t);
        else if (listing && colon >= 0 && m.index > colon) put("opt", t);
        else if (listing || (inside === "data" && !top && words === 1)) put("def", t);
        else if (WORDS.test(t)) put("kw", t);
        else if (/^\(/.test(rest)) put("fn", t);
        else if (/^\p{Lu}/u.test(t)) put("opt", t);
        else put("", t);
      } else put("op", t);
    }
    return out;
  }

  function paint() {
    const lines = text.value.split("\n");
    let inside = "";
    long = false;
    const painted = [], numbers = [];
    lines.forEach((line, i) => {
      if (line.trim() && !line.startsWith(" ")) inside = line.match(/^\w*/)[0];
      const bad = problem?.line === i + 1;
      painted.push(el("span", { class: bad && "bad" }, ...paintLine(line, inside)), "\n");
      numbers.push(el("div", { class: bad && "bad" }, String(i + 1)));
    });
    $("paint").replaceChildren(...painted);
    $("gutter").replaceChildren(...numbers);
    const state = $("file-state");
    state.className = problem ? "bad" : "";
    state.textContent = S?.program ? "Read only" : problem ? `Line ${problem.line}: ${problem.message}` : dirty() ? "Not saved" : "";
    state.title = state.textContent;
    $("save-code").disabled = !dirty();
    tellWindow();
  }

  async function check() {
    const mine = ++checks;
    try {
      const found = (await post("/api/check", { source: text.value })).problem;
      if (mine !== checks) return;
      problem = found;
      paint();
    } catch (e) { /* saving will say it */ }
  }
  function changed() {
    // The mark would point at the wrong line until the next check.
    problem = null;
    paint();
    clearTimeout(timer);
    timer = setTimeout(check, 300);
  }

  function goTo(line) {
    const lines = text.value.split("\n");
    const start = lines.slice(0, line - 1).join("\n").length + (line > 1 ? 1 : 0);
    text.focus();
    text.setSelectionRange(start, start + (lines[line - 1] ?? "").length);
    $("editor").scrollTop = Math.max(0, line * 22 - $("editor").clientHeight / 2);
  }

  // ---- the file

  function load(file) {
    saved = file.source;
    revision = file.revision;
    text.value = saved;
    text.readOnly = !!S?.program;
    $("save-code").hidden = !!S?.program;
    $("file-name").textContent = file.name;
    problem = null;
    paint();
    check();
  }
  async function open() {
    try {
      const file = await post("/api/source");
      if (!dirty()) load(file);
    } catch (e) {
      return complain(trouble(e));
    }
    $("code").hidden = false;
    document.body.classList.add("coding");
    if (!log.childElementCount) print("Changes appear in the app when you save. Type help to see what the console does.");
    text.focus({ preventScroll: true });
    if (S?.problem) report(S.problem);
  }
  async function close() {
    if (dirty()) {
      if (!await ask("Discard the changes that aren't saved?", "Discard")) return;
      text.value = saved;
      problem = null;
      paint();
    }
    $("code").hidden = true;
    document.body.classList.remove("coding");
  }
  async function save(force) {
    if (!isOpen() || S?.program || !dirty()) return;
    const source = text.value;
    try {
      const done = await post("/api/write", { source, base: saved, force: force === true });
      if (done.conflict) {
        if (await ask("The file was changed outside this window. Replace it with what is here?", "Replace")) await save(true);
        return;
      }
      saved = source;
      revision = done.revision;
      paint();
      await call("/api/state");
      if (S.problem) report(S.problem);
      else print(`Saved ${$("file-name").textContent}`, "good");
    } catch (e) {
      print(trouble(e), "bad");
    }
  }
  /** Shows what another editor or an AI wrote, unless there is work here that would be lost. */
  async function follow() {
    if (!isOpen() || dirty() || S.revision === revision) return;
    try {
      const file = await post("/api/source");
      if (dirty() || file.revision === revision) return;
      load(file);
      print(`${file.name} was changed outside this window`);
      if (S.problem) report(S.problem);
    } catch (e) { /* the next one will try again */ }
  }

  // ---- the console

  function print(what, cls) {
    log.append(el("div", { class: cls }, ...[what].flat()));
    while (log.childElementCount > 300) log.firstChild.remove();
    log.scrollTop = log.scrollHeight;
  }
  function report(message) {
    const line = Number(message.match(/, line (\d+):/)?.[1]);
    print(line ? [el("button", { type: "button", onclick: () => goTo(line) }, `Line ${line}`), message.replace(/^.*?, line \d+/s, "")] : message, "bad");
  }
  const HELP = `Type a calculation to see its result, using the names in your code:
  forecast                                 a total
  sum(client.value)                        adds a field of every record
  count(client where stage == "Won")       counts the ones that match
  today - 14 days                          dates
  client where stage == "Won"              shows the records
What the app writes with log appears here too.
clear   empties the console
check   checks the code as it is now`;

  async function run(line) {
    print(`> ${line}`, "in");
    if (line === "help") return print(HELP);
    if (line === "clear") return log.replaceChildren();
    if (line === "check") {
      await check();
      return problem ? report(`code, line ${problem.line}: ${problem.message}`) : print("No problems found", "good");
    }
    try {
      const r = await post("/api/eval", { text: line });
      const v = r.value;
      print(v === null ? "empty" : typeof v === "number" ? num(v) : v === true ? "yes" : v === false ? "no" : typeof v === "object" ? JSON.stringify(v, null, 2) : v, "good");
      if (r.skipped > 0) print(`${r.skipped} left out: the value isn't a number`);
    } catch (e) {
      print(trouble(e), "bad");
    }
  }

  // ---- keys and buttons

  // execCommand keeps the browser's undo history, which setting the value would erase.
  const type = t => document.execCommand("insertText", false, t);
  let leave = false;
  text.addEventListener("input", changed);
  text.addEventListener("keydown", e => {
    if (e.key === "Escape") return void (leave = true);
    if (e.key === "Tab" && !leave && !e.ctrlKey && !text.readOnly) {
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
    } else if (e.key === "Enter" && !e.ctrlKey && !text.readOnly) {
      e.preventDefault();
      const line = text.value.slice(text.value.lastIndexOf("\n", text.selectionStart - 1) + 1, text.selectionStart);
      type("\n" + (/^(app|data|function|action|every|route|theme|style|screen|\s+(if|else|for|while|try|otherwise|row|column|box|grid|dialog))\b/.test(line) && !/^app "[^"]*"$/.test(line) ? line.match(/^ */)[0] + "  " : line.match(/^ */)[0]));
    }
    leave = false;
  });
  $("save-code").onclick = () => save();
  $("close-code").onclick = close;
  $("clear").onclick = () => log.replaceChildren();
  $("prompt").onsubmit = e => {
    e.preventDefault();
    const line = command.value.trim();
    if (!line) return;
    history.push(line);
    at = history.length;
    command.value = "";
    run(line);
  };
  command.addEventListener("keydown", e => {
    const step = { ArrowUp: -1, ArrowDown: 1 }[e.key];
    if (!step || !history.length) return;
    e.preventDefault();
    at = Math.max(0, Math.min(history.length, at + step));
    command.value = history[at] ?? "";
  });
  addEventListener("beforeunload", e => { if (!native && dirty()) e.preventDefault(); });

  return { toggle: () => isOpen() ? close() : open(), save, dirty, follow, print, isOpen };
})();

call("/api/state");
