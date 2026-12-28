"use strict";
/** The colors of the code: for each line, its pieces. */
const paintCode = (() => {
  const TOP = /^(app|memory|display|logic|design|words)$/;
  /** What starts a line inside `memory`, `display` and `logic`, with the name of what is made after it. */
  const MADE = /^(list|total|temporary|screen|formula|action|every|start|route)$/;
  const PARTS = /^(text|title|subtitle|code|markdown|image|video|audio|link|button|field|long|checkbox|choice|upload|row|column|box|grid|divider|space|popup|form|number|chart|table|cards|board|calendar|show|search|highlight|sort|click|languages|dark_switch|frame)$/;
  const WORDS = /^(is|in|and|or|not|where|by|today|now|days?|down|limit|if|then|else|for|each|while|break|continue|result|try|otherwise|add|delete|show|log|stop|go|open|new|as|do|from|to|public|hidden|when|allow|yes|no|empty|this)$/;
  /** What says, in a design, when some settings count. */
  const TIMES = /^(hover|focus|active|phone|dark|if|else)$/;
  const PIECES = /("(?:[^"\\]|\\.)*"?|'(?:[^'\\]|\\.)*'?)|(#[0-9a-fA-F]{3,8}\b|\d+(?:\.\d+)*)|([\p{L}_][\p{L}\p{N}_]*)|(\s+)|(.)/gu;

  let long = false;
  function paintLine(line, block, made) {
    const out = [];
    if (long || line.includes('"""')) {
      // Texts of many lines.
      const marks = line.split('"""').length - 1;
      const before = long ? "" : line.slice(0, line.indexOf('"""'));
      long = marks % 2 ? !long : long;
      return [...(before ? paintLine(before, block, made) : []), el("span", { class: "str" }, line.slice(before.length))];
    }
    const put = (cls, t) => out.push(cls ? el("span", { class: cls }, t) : t);
    const depth = line.search(/\S/), colon = line.indexOf(":");
    let words = 0, first = "";
    for (const m of line.matchAll(PIECES)) {
      const [t, str, num, word, space] = m;
      const rest = line.slice(m.index + t.length);
      if (str) put("str", t);
      else if (num) put("num", t);
      else if (space) put("", t);
      else if (word) {
        words++;
        if (words === 1) first = t;
        if (!depth) put(words === 1 && TOP.test(t) ? "block" : "", t);
        else if (block === "app") put(words === 1 ? "def" : WORDS.test(t) ? "kw" : "", t);
        else if (block === "design") put(depth === 2 && words === 1 ? "block" : words === 1 && TIMES.test(t) ? "kw" : words === 1 && m.index < colon ? "def" : WORDS.test(t) ? "kw" : /^\(/.test(rest) ? "fn" : "", t);
        else if (depth === 2 && words === 1 && MADE.test(t)) put("block", t);
        else if (depth === 2 && words === 2 && first !== "screen" && first !== "every") put("def", t);
        else if (made === "list" && words === 1 && t !== "allow") put("def", t);
        else if (made === "list" && /^(text|long_text|number|money|date|phone|email|password|image|video|audio|file|one|many)$/.test(t) && /:\s*$/.test(line.slice(0, m.index))) put("kw", t);
        else if (made === "screen" && (words === 1 && PARTS.test(t) && !/^\s*[=(.]/.test(rest) || first === "long" && words === 2 && t === "field")) put("kw", t);
        else if (WORDS.test(t) && !/^[.(]/.test(rest)) put("kw", t);
        else if (/^\(/.test(rest)) put("fn", t);
        else put("", t);
      } else put("op", t);
    }
    return out;
  }

  return code => {
    let block = "", made = "";
    long = false;
    return code.split("\n").map(line => {
      const depth = line.search(/\S/), word = line.match(/^\s*(\w*)/)[1];
      if (!long && !depth) [block, made] = [word, ""];
      if (!long && depth === 2) made = word;
      return paintLine(line, block, made);
    });
  };
})();
