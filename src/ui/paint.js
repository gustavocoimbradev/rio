"use strict";
/** The colors of the code: for each line, its pieces. Each block has a color of its own, for the words of the language that are in it. */
const paintCode = (() => {
  const TOP = /^(app|memory|display|logic|design|words)$/;
  /** What starts a line inside `memory`, `display` and `logic`, with the name of what is made after it. */
  const MADE = /^(list|total|temporary|screen|formula|action|every|start|route)$/;
  const PARTS = /^(text|title|subtitle|code|markdown|image|video|audio|link|button|field|long|checkbox|choice|upload|row|column|box|grid|divider|space|popup|form|number|chart|table|cards|board|calendar|show|search|highlight|sort|click|languages|dark_switch|frame)$/;
  const WORDS = /^(is|in|and|or|not|where|by|today|now|days?|down|limit|if|then|else|for|each|while|break|continue|result|try|otherwise|add|delete|show|log|stop|go|open|new|as|do|from|to|public|hidden|when|allow|yes|no|empty|this)$/;
  /** What says, in a design, when some settings count. */
  const TIMES = /^(hover|focus|active|phone|dark|if|else)$/;
  const CALLS = /^(round|floor|ceil|abs|sqrt|power|min|max|random|number|upper|lower|trim|length|contains|starts_with|ends_with|replace|split|join|slice|text|append|reverse|unique|range|keys|values|find|day|weekday|month|date|year|minutes_between|format|money|json|parse_json|csv|parse_csv|url_encode|base64|from_base64|sha256|hmac_sha256|uuid|hash_password|check_password|sum|count|average|first|last|copy|save_file|read_file|wait|get|post|put|patch|remove|reply|me|sign_up|sign_in|sign_out|reset_password|cloud_list|cloud_get|cloud_add|cloud_change|cloud_delete|language)$/;
  const PIECES = /("(?:[^"\\]|\\.)*"?|'(?:[^'\\]|\\.)*'?)|(#[0-9a-fA-F]{3,8}\b|\d+(?:\.\d+)*)|([\p{L}_][\p{L}\p{N}_]*)|(\s+)|(.)/gu;

  /** The block of what is shown alone, like in the documentation. */
  const HOME = { list: "memory", total: "memory", temporary: "memory", screen: "display", formula: "logic", action: "logic", every: "logic", start: "logic", route: "logic", allow: "memory" };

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
    const hue = TOP.test(block) ? block : HOME[block] ?? (PARTS.test(block) ? "display" : "");
    const put = (cls, t) => out.push(cls ? el("span", { class: /^(kw|block)$/.test(cls) && hue ? `${cls} of-${hue}` : cls }, t) : t);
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
        if (!depth) put(words === 1 && (TOP.test(t) || MADE.test(t)) ? "block" : words === 1 && PARTS.test(t) && /^\s*:/.test(rest) || words > 1 && WORDS.test(t) ? "kw" : "", t);
        else if (block === "app") put(words === 1 && m.index < colon || WORDS.test(t) ? "kw" : "", t);
        else if (block === "design") put(depth === 2 && words === 1 ? "block" : words === 1 && (TIMES.test(t) || m.index < colon) || WORDS.test(t) || CALLS.test(t) && /^\(/.test(rest) ? "kw" : "", t);
        else if (depth === 2 && words === 1 && MADE.test(t)) put("block", t);
        else if (depth === 2 && words === 2 && first !== "screen" && first !== "every") put("def", t);
        else if (made === "list" && words === 1 && t !== "allow") put("def", t);
        else if (made === "list" && /^(text|long_text|number|money|date|phone|email|password|image|video|audio|file|one|many)$/.test(t) && /:\s*$/.test(line.slice(0, m.index))) put("kw", t);
        else if (made === "screen" && (words === 1 && PARTS.test(t) && !/^\s*[=(.]/.test(rest) || first === "long" && words === 2 && t === "field")) put("kw", t);
        else if (WORDS.test(t) && !/^[.(]/.test(rest)) put("kw", t);
        else if (/^\(/.test(rest) && CALLS.test(t)) put("kw", t);
        else put("", t);
      } else put("op", t);
    }
    return out;
  }

  return code => {
    let block = "", made = "";
    long = false;
    const lines = code.split("\n").map(line => {
      const depth = line.search(/\S/), word = line.match(/^\s*(\w*)/)[1];
      if (!long && !depth) [block, made] = [word, ""];
      if (!long && depth === 2) made = word;
      const parts = paintLine(line, block, made);
      parts.block = TOP.test(block) ? block : "";
      return parts;
    });
    // The empty lines between two blocks belong to none.
    for (let i = lines.length - 1, next = ""; i >= 0; i--) {
      if (!lines[i].length && lines[i].block !== next) lines[i].block = "";
      else next = lines[i].block;
    }
    return lines;
  };
})();
