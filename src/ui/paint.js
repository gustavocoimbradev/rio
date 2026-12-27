"use strict";
/** The colors of the code: for each line, its pieces. */
const paintCode = (() => {
  const TOP = /^(app|data|total|state|function|action|every|start|route|theme|style|screen)$/;
  const BLOCKS = /^(text|title|subtitle|code|image|video|audio|link|button|input|area|check|select|upload|row|column|box|grid|divider|space|dialog|form|number|chart|table|cards|board|calendar|search|highlight|sort|click)$/;
  const WORDS = /^(in|and|or|not|where|by|today|now|days?|down|limit|if|then|else|for|while|break|continue|return|try|otherwise|add|delete|show|log|stop|go|open|new|as|with|do|from|to|public|hidden|when|allow|yes|no|empty|this)$/;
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

  return code => {
    let inside = "";
    long = false;
    return code.split("\n").map(line => {
      if (line.trim() && !line.startsWith(" ")) inside = line.match(/^\w*/)[0];
      return paintLine(line, inside);
    });
  };
})();
