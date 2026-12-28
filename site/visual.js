"use strict";
// The visual side of the playground: parts of rio to put in the app, and settings for the one that is chosen.
// It only ever changes the code, as if it had been typed, so undoing works and nothing is hidden from who reads it.
(() => {
  if (web.only || !new URLSearchParams(location.search).has("visual")) return;
  const text = $("text"), main = $("main");
  const at = { en: 0, pt: 1, es: 2 }[tongue.id];
  const WORDS = {
    title: ["Title", "Título", "Título"], subtitle: ["Subtitle", "Subtítulo", "Subtítulo"], text: ["Text", "Texto", "Texto"], button: ["Button", "Botão", "Botón"],
    link: ["Link", "Link", "Enlace"], image: ["Picture", "Imagem", "Imagen"], field: ["Field", "Campo", "Campo"], "long field": ["Long text", "Texto longo", "Texto largo"],
    checkbox: ["Checkbox", "Caixinha", "Casilla"], choice: ["Choice", "Escolha", "Opción"], form: ["Form", "Formulário", "Formulario"], table: ["Table", "Tabela", "Tabla"],
    cards: ["Cards", "Cartões", "Tarjetas"], board: ["Board", "Quadro", "Tablero"], calendar: ["Calendar", "Calendário", "Calendario"], number: ["Number", "Número", "Número"],
    chart: ["Chart", "Gráfico", "Gráfico"], box: ["Box", "Caixa", "Caja"], row: ["Row", "Linha", "Fila"], column: ["Column", "Coluna", "Columna"], grid: ["Grid", "Grade", "Cuadrícula"],
    divider: ["Line", "Divisória", "Línea"], space: ["Space", "Espaço", "Espacio"], popup: ["Window", "Janela", "Ventana"], screen: ["Screen", "Tela", "Pantalla"],
    code: ["Code", "Código", "Código"], video: ["Video", "Vídeo", "Video"], audio: ["Sound", "Som", "Sonido"], upload: ["File", "Arquivo", "Archivo"], if: ["Condition", "Condição", "Condición"], for: ["Repetition", "Repetição", "Repetición"],
    parts: ["Parts to add", "Partes para adicionar", "Partes para agregar"], use: ["Use", "Usar", "Usar"], edit: ["Edit", "Editar", "Editar"],
    useTip: ["Clicks work the app", "Os cliques usam o app", "Los clics usan la app"], editTip: ["Clicks choose a part, and dragging moves it", "Os cliques escolhem uma parte, e arrastar muda de lugar", "Los clics eligen una parte, y arrastrar la mueve"],
    undo: ["Undo", "Desfazer", "Deshacer"], redo: ["Redo", "Refazer", "Rehacer"], up: ["Move up", "Mover para cima", "Mover arriba"], down: ["Move down", "Mover para baixo", "Mover abajo"],
    copy: ["Duplicate", "Duplicar", "Duplicar"], remove: ["Delete", "Excluir", "Eliminar"], close: ["Done", "Pronto", "Listo"], says: ["Says", "Diz", "Dice"], value: ["Shows", "Mostra", "Muestra"],
    hint: ["Label", "Nome", "Nombre"], to: ["Goes to", "Vai para", "Va a"], address: ["Address", "Endereço", "Dirección"], columns: ["Columns", "Colunas", "Columnas"], options: ["Options, with commas", "Opções, com vírgulas", "Opciones, con comas"],
    from: ["Shows", "Mostra", "Muestra"], as: ["As", "Como", "Como"], by: ["By", "Por", "Por"], search: ["With a search", "Com busca", "Con búsqueda"], fields: ["Fields", "Campos", "Campos"],
    bigger: ["Bigger", "Maior", "Más grande"], smaller: ["Smaller", "Menor", "Más pequeño"], bold: ["Bold", "Negrito", "Negrita"], italic: ["Italic", "Itálico", "Cursiva"],
    left: ["Left", "Esquerda", "Izquierda"], center: ["Center", "Centro", "Centro"], right: ["Right", "Direita", "Derecha"], color: ["Color", "Cor", "Color"], background: ["Background", "Fundo", "Fondo"],
    none: ["The usual", "O padrão", "Lo normal"], other: ["Another color", "Outra cor", "Otro color"], app: ["The whole app", "O app inteiro", "Toda la app"], name: ["Name", "Nome", "Nombre"],
    accent: ["Main color", "Cor principal", "Color principal"], tabs: ["Tabs", "Abas", "Pestañas"], top: ["On top", "Em cima", "Arriba"], side: ["On the side", "Ao lado", "Al lado"],
    look: ["Look", "Aparência", "Aspecto"], both: ["Light and dark", "Claro e escuro", "Claro y oscuro"], light: ["Light", "Claro", "Claro"], dark: ["Dark", "Escuro", "Oscuro"],
    pick: ["Click a part of the app to change it, or drag one of the parts above.", "Clique em uma parte do app para mudar, ou arraste uma das partes acima.", "Haz clic en una parte de la app para cambiarla, o arrastra una de las partes de arriba."],
    broken: ["Fix the marked line of the code first.", "Corrija antes a linha marcada no código.", "Corrige antes la línea marcada en el código."], cant: ["It doesn't work there: {}", "Ali não funciona: {}", "Ahí no funciona: {}"],
    // What new parts say.
    "New title": ["New title", "Novo título", "Nuevo título"], "New subtitle": ["New subtitle", "Novo subtítulo", "Nuevo subtítulo"], "Write here": ["Write here", "Escreva aqui", "Escribe aquí"], "Press me": ["Press me", "Clique aqui", "Haz clic"],
    "It works!": ["It works!", "Funcionou!", "¡Funciona!"], "Total": ["Total", "Total", "Total"], "Open": ["Open", "Abrir", "Abrir"], "Small": ["Small", "Pequeno", "Pequeño"], "Medium": ["Medium", "Médio", "Mediano"], "Large": ["Large", "Grande", "Grande"],
  };
  const w = (key, ...v) => WORDS[key][at].replace("{}", () => v[0]);
  const named = (en, pt, es) => [en, pt, es][at];

  // ---- the code, line by line. Lines are counted from 0 here

  const lines = () => text.value.split("\n");
  const depth = l => l.match(/^ */)[0].length;
  const word = l => l?.trim().match(/^(long field\b|[a-z_]+)/)?.[0] ?? "";
  const VIEWS = /^(table|cards|board|calendar)$/;
  const PART = /^(text|title|subtitle|code|markdown|image|video|audio|link|button|field|long field|checkbox|choice|upload|row|column|box|grid|divider|space|popup|form|number|chart|table|cards|board|calendar|for|if)$/;
  /** The line after the last one that belongs to the part on a line. */
  function endOf(all, i) {
    const d = depth(all[i]);
    let end = i + 1, open = (all[i].split('"""').length - 1) % 2;
    for (let j = i + 1; j < all.length; j++) {
      const l = all[j], long = open;
      if ((l.split('"""').length - 1) % 2) open = !open;
      if (long) { end = j + 1; continue; }
      if (!l.trim()) continue;
      if (depth(l) < d || (depth(l) === d && !(word(all[i]) === "if" && word(l) === "else"))) break;
      end = j + 1;
    }
    return end;
  }
  /** The part a line belongs to, or -1. */
  function partAt(all, i) {
    let top = i;
    while (top >= 0 && (!all[top]?.trim() || depth(all[top]) > 2)) top--;
    if (top < 0 || word(all[top]) !== "screen") return -1;
    for (let j = i; j > top; j--) if (all[j].trim() && PART.test(word(all[j])) && j <= i && endOf(all, j) > i && !inSteps(all, j)) return j;
    return -1;
  }
  /** Lines under a button are steps, not parts. */
  function inSteps(all, i) {
    let d = depth(all[i]);
    for (let j = i - 1; j >= 0 && d > 0; j--) if (all[j].trim() && depth(all[j]) < d) {
      if (word(all[j]) === "button") return true;
      d = depth(all[j]);
    }
    return false;
  }
  const screens = all => all.flatMap((l, i) => /^  screen\b/.test(l) ? [i] : []);
  function screenHere(all) {
    const name = S?.screens?.[screen]?.name, list = screens(all);
    return list.find(i => all[i].startsWith(`  screen "${name}"`)) ?? list[0] ?? -1;
  }
  /** Where things stop being inside of texts, parentheses and lists. Calls back for each place outside of them. */
  function outside(l, see) {
    let deep = 0, quote = "";
    for (let i = 0; i < l.length; i++) {
      if (l[i] === "\\" && quote) { i++; continue; }
      if (quote ? l[i] === quote : l[i] === '"' || l[i] === "'") quote = quote ? "" : l[i];
      else if (!quote && "([{".includes(l[i])) deep++;
      else if (!quote && ")]}".includes(l[i])) deep--;
      if (!deep && !quote && see(i)) return i;
    }
    return -1;
  }
  const split = l => {
    const out = [];
    let from = 0;
    outside(l, i => { if (l[i] === ",") { out.push(l.slice(from, i)); from = i + 1; } });
    return [...out, l.slice(from)].map(x => x.trim()).filter(Boolean);
  };
  /** The pieces of a part: `word: what as names do steps`. */
  function read(l) {
    const cut = (s, re) => { const i = outside(s, i => re.test(s.slice(i))); return i < 0 ? [s, ""] : [s.slice(0, i), s.slice(i)]; };
    let rest = l.trim(), act, as;
    [rest, act] = cut(rest, /^ do\s/);
    [rest, as] = cut(rest, /^ as\s/);
    const [, kind, what] = rest.match(/^(long field|[a-z_]+)\s*:?\s*([^]*)$/) ?? [, "", rest];
    return { space: " ".repeat(depth(l)), kind, what: what.trim(), as, act };
  }
  const write = p => `${p.space}${p.kind}${p.what ? `: ${p.what}` : ""}${p.as}${p.act}`;
  const TEXT = /"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'/.source;
  /** What a part says and shows, one by one: `number: "Name" value`, `field: name "Hint"`. */
  function said(p) {
    const m = p.kind === "number" ? p.what.match(new RegExp(`^(${TEXT})\\s*,?\\s+([^]+)$`)) : /^(field|long field|checkbox|popup)$/.test(p.kind) ? p.what.match(new RegExp(`^([\\p{L}\\p{N}_.]+)\\s*,?\\s+(${TEXT})$`, "u")) : null;
    return m ? [m[1], m[2]] : [p.what];
  }
  const quoted = t => `"${t.replace(/\\/g, "\\\\").replace(/"/g, '\\"').replace(/\n/g, " ")}"`;
  const plain = v => new RegExp(`^(${TEXT})$`).test(v ?? "") && !v.startsWith('"""') ? v.slice(1, -1).replace(/\\(.)/g, (_, c) => c === "n" ? "\n" : c) : null;

  // ---- changing it

  let chosen = -1, editing = !/[?&]example=/.test(location.search) && !location.hash, busy = Promise.resolve(), touched = 0;
  const bad = () => $("file-state").classList.contains("bad");
  function put(source) {
    const was = document.activeElement, from = was?.selectionStart, to = was?.selectionEnd, down = $("editor").scrollTop;
    editor.replace(source);
    if (was && was !== text && was !== document.body && was.isConnected) {
      was.focus({ preventScroll: true });
      if (from != null) try { was.setSelectionRange(from, to); } catch { /* not a text */ }
      $("editor").scrollTop = down;
    } else if (was !== text) text.blur();
  }
  /** Changes the code only when rio accepts the new one, so a click never breaks an app. */
  const change = (all, line) => busy = busy.catch(() => {}).then(async () => {
    const source = all.join("\n"), before = text.value;
    if (source === before) return void choose(line);
    const { problem } = await send("/api/draft", { source });
    if (problem) {
      await send("/api/draft", { source: before });
      return void say(bad() ? w("broken") : w("cant", told(problem.message)), true);
    }
    put(source);
    choose(line);
    const row = $("paint").children[chosen];
    if (row && (row.offsetTop < $("editor").scrollTop || row.offsetTop > $("editor").scrollTop + $("editor").clientHeight - 40)) $("editor").scrollTop = row.offsetTop - $("editor").clientHeight / 2;
  });
  /** Changes one line, without waiting: what is typed in a field shows at once. */
  function setLine(i, l) {
    const all = lines();
    all[i] = l;
    put(all.join("\n"));
    touched = Date.now();
  }

  // ---- how things look: all of it is in the block `design`

  const block = (all, name) => all.findIndex(l => new RegExp(`^${name}\\s*$`).test(l));
  /** The line of a name inside `design`, or -1. */
  function lookAt(all, name) {
    const d = block(all, "design");
    return d < 0 ? -1 : all.findIndex((l, j) => j > d && j < endOf(all, d) && l.trimEnd() === `  ${name}`);
  }
  /** The names a part always has, without the ones that depend on something. */
  function names(as) {
    const [first, ...more] = as.replace(/^ as\s+/, "").split(/ if /), out = first.split(/[\s,]+/).filter(n => n && !n.includes("("));
    return more.length ? out.slice(0, -1) : out;
  }
  const setting = (all, at, n) => all.findIndex((l, j) => j > at && j < endOf(all, at) && depth(l) === 4 && word(l) === n);
  /** What a part has for one setting. */
  function get(p, n) {
    const all = lines();
    for (const name of names(p.as).reverse()) {
      const at = lookAt(all, name), j = at < 0 ? -1 : setting(all, at, n);
      if (j >= 0) return all[j].slice(all[j].indexOf(":") + 1).trim();
    }
  }
  /** Writes a setting in a name of `design`, or takes it out. Gives the name of what is left empty. */
  function putSetting(all, name, n, v) {
    let d = block(all, "design"), at = lookAt(all, name);
    if (v == null) {
      const j = at < 0 ? -1 : setting(all, at, n);
      if (j < 0) return "";
      all.splice(j, 1);
      if (endOf(all, at) > at + 1) return "";
      all.splice(at, all[at + 1]?.trim() ? 1 : 2);
      d = block(all, "design");
      if (endOf(all, d) === d + 1) all.splice(d, 1);
      while (all.length > 1 && !all.at(-1).trim() && !all.at(-2).trim()) all.pop();
      return name;
    }
    if (at >= 0) {
      const j = setting(all, at, n);
      if (j >= 0) all[j] = `    ${n}: ${v}`;
      else all.splice(at + 1, 0, `    ${n}: ${v}`);
      return "";
    }
    if (d < 0) {
      while (all.length && !all.at(-1).trim()) all.pop();
      all.push("", "design", "");
      d = all.length - 2;
      all.splice(d + 1, 0, `  ${name}`, `    ${n}: ${v}`);
    } else if (name === "app") all.splice(d + 1, 0, "  app", `    ${n}: ${v}`, "");
    else all.splice(endOf(all, d), 0, "", `  ${name}`, `    ${n}: ${v}`);
    return "";
  }
  /** Changes how one part looks. It gets a name of its own, so the others with the same name stay as they are. */
  function paint(i, n, v) {
    const all = lines(), p = read(all[i]);
    const uses = name => all.filter(l => new RegExp(`(?<![\\p{L}\\p{N}_])${name}(?![\\p{L}\\p{N}_])`, "u").test(read(l).as)).length;
    let own = names(p.as).findLast(x => lookAt(all, x) >= 0 && uses(x) === 1);
    if (!own) {
      if (v == null) return;
      own = fresh(`${named("my", "meu", "mi")}_${w(p.kind).normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().replace(/ /g, "_")}`);
      p.as = !p.as ? ` as ${own}` : p.as.includes(" if ") ? ` as ${own}, ${p.as.slice(4)}` : `${p.as} ${own}`;
      all[i] = write(p);
    }
    const size = all.length, before = block(all, "design") >= 0 && block(all, "design") < i;
    if (putSetting(all, own, n, v)) {
      const left = p.as.slice(4).replace(new RegExp(`(?<![\\p{L}\\p{N}_])${own}(?![\\p{L}\\p{N}_]),?\\s*`, "u"), "").trim();
      const at = before ? i + all.length - size : i;
      all[at] = write({ ...p, as: left ? ` as ${left}` : "" });
    }
    change(all, before ? i + all.length - size : i);
  }

  // ---- new parts

  function data() {
    const all = lines();
    return Object.entries(S?.data ?? {}).filter(([n]) => all.some(l => new RegExp(`^  list ${n}(?![\\p{L}\\p{N}_])`, "u").test(l)))
      .map(([name, d]) => ({ name, fields: d.fields, choice: d.fields.find(f => f.kind === "choice"), date: d.fields.find(f => f.kind === "date"), first: d.fields[0] }));
  }
  const taken = name => new RegExp(`(?<![\\p{L}\\p{N}_])${name}(?![\\p{L}\\p{N}_])`, "u").test(text.value);
  function fresh(name) {
    if (!taken(name)) return name;
    let n = 2;
    while (taken(`${name}${n}`)) n++;
    return `${name}${n}`;
  }
  /** Puts a list or a value in `memory`. Gives where, and how many lines it took. */
  function addBlock(all, made, kind) {
    const m = block(all, "memory");
    if (m < 0) {
      const a = all.findIndex(l => word(l) === "app" && !depth(l)), i = a < 0 ? 0 : endOf(all, a), added = ["", "memory", ...made];
      if (all[i]?.trim()) added.push("");
      all.splice(i, 0, ...added);
      return [i, added.length];
    }
    const end = endOf(all, m), like = all.reduce((last, l, j) => j > m && j < end && depth(l) === 2 && word(l) === kind ? j : last, -1);
    const i = like >= 0 ? endOf(all, like) : end, added = (like >= 0 && kind === "temporary") || end === m + 1 ? made : ["", ...made];
    all.splice(i, 0, ...added);
    return [i, added.length];
  }
  /** The data for a part that shows records: one of the app, or a new one when none serves. */
  function records(need, more) {
    const found = data().find(d => !need || d[need]);
    if (found) return found;
    const name = fresh(named("task", "tarefa", "tarea")), title = named("title", "título", "título"), stage = named("stage", "etapa", "etapa"), day = named("due_date", "prazo", "plazo");
    more.push(["list", [`  list ${name}`, `    ${title}`, `    ${stage}: ${named('"To do" "Doing" "Done"', '"A fazer" "Fazendo" "Feito"', '"Por hacer" "Haciendo" "Hecho"')}`, `    ${day}: date`]]);
    return { name, fields: [{ name: title }, { name: stage, kind: "choice" }, { name: day, kind: "date" }], choice: { name: stage }, date: { name: day }, first: { name: title } };
  }
  const MAKE = {
    title: () => [`title: "${w("New title")}"`], subtitle: () => [`subtitle: "${w("New subtitle")}"`], text: () => [`text: "${w("Write here")}"`],
    button: () => [`button: "${w("Press me")}"`, `  show "${w("It works!")}"`], link: () => [`link: "${w("link")}" to "https://"`], image: () => ['image: ""'],
    field: more => state(more, named("answer", "resposta", "respuesta"), '""', n => [`field: ${n} "${w("Write here")}"`]), "long field": more => state(more, named("message", "mensagem", "mensaje"), '""', n => [`long field: ${n} "${w("Write here")}"`]),
    checkbox: more => state(more, named("checked", "marcado", "marcado"), "no", n => [`checkbox: ${n} "${w("checkbox")}"`]),
    choice: more => state(more, named("size", "tamanho", "tamaño"), `"${w("Medium")}"`, n => [`choice: ${n} from ["${w("Small")}", "${w("Medium")}", "${w("Large")}"]`]),
    form: more => [`form: ${records("", more).name}`], table: more => [`table: ${records("", more).name}`], cards: more => [`cards: ${records("", more).name}`],
    board: more => { const d = records("choice", more); return [`board: ${d.name} by ${d.choice.name}`, `  show: ${d.first.name}`]; },
    calendar: more => { const d = records("date", more); return [`calendar: ${d.name} by ${d.date.name}`, `  show: ${d.first.name}`]; },
    number: more => [`number: "${w("Total")}" count(${records("", more).name})`], chart: more => { const d = records("choice", more); return [`chart: count(${d.name}) by ${d.choice.name}`]; },
    box: () => ["box", `  subtitle: "${w("New subtitle")}"`, `  text: "${w("Write here")}"`], row: () => ["row", `  text: "${w("Write here")}"`, "  space", ...MAKE.button().map(l => `  ${l}`)],
    grid: () => ["grid: 2", ...MAKE.box().map(l => `  ${l}`), ...MAKE.box().map(l => `  ${l}`)], divider: () => ["divider"], space: () => ["space"],
    popup: more => state(more, named("showing", "aberta", "abierta"), "no", n => [`button: "${w("Open")}"`, `  ${n} = yes`, `popup: ${n} "${w("New title")}"`, `  text: "${w("Write here")}"`]),
  };
  function state(more, name, start, then) {
    const n = fresh(name);
    more.push(["temporary", [`  temporary ${n} = ${start}`]]);
    return then(n);
  }

  /** Where something goes when only its place among the parts is known: { line, how: before | after | inside }. */
  function place(all, to) {
    if (!to) {
      const s = screenHere(all);
      if (chosen >= 0 && chosen < all.length) to = { line: chosen, how: /^(row|column|box|grid|popup)$/.test(word(all[chosen])) ? "inside" : "after" };
      else to = { line: s, how: "inside" };
    }
    if (to.line < 0) return null;
    const d = depth(all[to.line]);
    return to.how === "before" ? [to.line, d] : [endOf(all, to.line), to.how === "inside" ? d + 2 : d];
  }
  function add(kind, to) {
    const all = lines();
    if (kind === "screen") {
      let n = screens(all).length + 1;
      while (text.value.includes(`screen "${w("screen")} ${n}"`)) n++;
      const count = S?.screens?.length ?? 0;
      if (block(all, "display") < 0) all.push("", "display");
      const d = block(all, "display"), i = endOf(all, d), made = [`  screen "${w("screen")} ${n}"`, `    title: "${w("New title")}"`];
      all.splice(i, 0, ...(i > d + 1 ? [""] : []), ...made);
      return void change(all, i + (i > d + 1 ? 1 : 0)).then(() => setTimeout(() => goTo(count), 380));
    }
    const more = [], made = MAKE[kind](more);
    let spot = place(all, to);
    if (!spot) {
      if (block(all, "display") < 0) all.push("", "display");
      const d = endOf(all, block(all, "display"));
      all.splice(d, 0, `  screen "${w("screen")}"`);
      spot = [d + 1, 4];
    }
    let [i, d] = spot;
    // `if` and `else` go together, and nothing fits between them.
    all.splice(i, 0, ...made.map(l => " ".repeat(d) + l));
    for (const [what, block] of more) {
      const [from, size] = addBlock(all, block, what);
      if (from <= i) i += size;
    }
    change(all, kind === "popup" ? i + 2 : i);
  }
  function move(from, to) {
    const all = lines(), end = endOf(all, from);
    if (to.line >= from && to.line < end) return;
    let [i, d] = place(all, to);
    const part = all.slice(from, end).map(l => l.trim() ? " ".repeat(Math.max(0, depth(l) - depth(all[from]) + d)) + l.trimStart() : l);
    all.splice(from, end - from);
    if (i > from) i -= end - from;
    all.splice(i, 0, ...part);
    change(all, i);
  }
  /** The part before or after, in the same place. */
  function beside(all, i, by) {
    const d = depth(all[i]);
    if (by > 0) { const j = endOf(all, i); return all[j]?.trim() && depth(all[j]) === d && PART.test(word(all[j])) ? j : -1; }
    for (let j = i - 1; j >= 0 && (!all[j].trim() || depth(all[j]) >= d); j--) if (all[j].trim() && depth(all[j]) === d && PART.test(word(all[j]))) return j;
    return -1;
  }
  const shift = by => { const j = beside(lines(), chosen, by); if (j >= 0) move(chosen, { line: j, how: by > 0 ? "after" : "before" }); };
  function twice() {
    const all = lines(), end = endOf(all, chosen);
    all.splice(end, 0, ...all.slice(chosen, end));
    change(all, end);
  }
  function remove() {
    const all = lines();
    all.splice(chosen, endOf(all, chosen) - chosen);
    change(all, -1);
  }

  // ---- drawings

  const icon = d => { const e = document.createElement("template"); e.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true">${d}</svg>`; return e.content.firstChild; };
  const ICONS = {
    title: '<path d="M6 5v14M18 5v14M6 12h12" class="w"/>', subtitle: '<path d="M7 8v10M16 8v10M7 13h9"/>', text: '<path d="M4 7h16M4 12h16M4 17h10"/>', button: '<rect x="3" y="7" width="18" height="10" rx="3.500" class="f"/><path d="M8 12h8" class="n"/>',
    link: '<path d="M10 14a4 4 0 0 0 5.700 0l3-3a4 4 0 0 0-5.700-5.700l-1 1M14 10a4 4 0 0 0-5.700 0l-3 3a4 4 0 0 0 5.700 5.700l1-1"/>', image: '<rect x="3" y="5" width="18" height="14" rx="2.500"/><circle cx="8.500" cy="10" r="1.600" class="f"/><path d="M4 18l5.500-5 3.500 3 3-2.500 4.500 4"/>',
    field: '<rect x="3" y="7" width="18" height="10" rx="2.500"/><path d="M7 10v4"/>', "long field": '<rect x="3" y="4" width="18" height="16" rx="2.500"/><path d="M7 9h10M7 13h6"/>', checkbox: '<rect x="4" y="4" width="16" height="16" rx="4"/><path d="M8 12.500l3 3 5.500-6.500"/>',
    choice: '<rect x="3" y="7" width="18" height="10" rx="2.500"/><path d="M13.500 11l2 2 2-2"/>', form: '<path d="M4 5h16M4 10.500h16"/><rect x="4" y="15" width="9" height="5" rx="1.500" class="f"/>',
    table: '<rect x="3" y="5" width="18" height="14" rx="2.500"/><path d="M3 10h18M3 14.500h18M10 10v9"/>', cards: '<rect x="3" y="5" width="8" height="6" rx="1.500"/><rect x="13" y="5" width="8" height="6" rx="1.500"/><rect x="3" y="13.500" width="8" height="6" rx="1.500"/><rect x="13" y="13.500" width="8" height="6" rx="1.500"/>',
    board: '<rect x="3" y="4" width="5" height="16" rx="1.500"/><rect x="9.500" y="4" width="5" height="10" rx="1.500"/><rect x="16" y="4" width="5" height="13" rx="1.500"/>', calendar: '<rect x="3" y="5" width="18" height="15" rx="2.500"/><path d="M3 10h18M8 3v4M16 3v4"/>',
    number: '<path d="M9 5L7 19M17 5l-2 14M4.500 9.500h15M4 14.500h15"/>', chart: '<path d="M4 20h16"/><path d="M7 16v-4M12 16V5M17 16V9" class="w"/>', box: '<rect x="3" y="5" width="18" height="14" rx="3"/>', row: '<rect x="3" y="8" width="7.500" height="8" rx="1.500"/><rect x="13.500" y="8" width="7.500" height="8" rx="1.500"/>',
    column: '<rect x="6" y="3.500" width="12" height="7" rx="1.500"/><rect x="6" y="13.500" width="12" height="7" rx="1.500"/>', grid: '<rect x="3.500" y="3.500" width="7" height="7" rx="1.500"/><rect x="13.500" y="3.500" width="7" height="7" rx="1.500"/><rect x="3.500" y="13.500" width="7" height="7" rx="1.500"/><rect x="13.500" y="13.500" width="7" height="7" rx="1.500"/>',
    divider: '<path d="M3 12h18"/>', space: '<path d="M4 7v10M20 7v10M8 12h8M8 12l2-2M8 12l2 2M16 12l-2-2M16 12l-2 2"/>', popup: '<rect x="3" y="4" width="18" height="16" rx="2.500"/><path d="M3 9h18"/>', screen: '<path d="M3 9V6.500A1.500 1.500 0 0 1 4.500 5H10l2 4h9v9.500a1.500 1.500 0 0 1-1.500 1.500h-15A1.500 1.500 0 0 1 3 18.500z"/>',
    undo: '<path d="M8 5L4 9l4 4M4 9h10a5.500 5.500 0 0 1 0 11h-3"/>', redo: '<path d="M16 5l4 4-4 4M20 9H10a5.500 5.500 0 0 0 0 11h3"/>', up: '<path d="M12 19V5M6 11l6-6 6 6"/>', down: '<path d="M12 5v14M6 13l6 6 6-6"/>', copy: '<rect x="8" y="8" width="12" height="12" rx="2.500"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/>',
    remove: '<path d="M4 7h16M9 7V4h6v3M6.500 7l1 13h9l1-13"/>', close: '<path d="M6 6l12 12M18 6L6 18"/>', left: '<path d="M4 6h16M4 11h9M4 16h13"/>', center: '<path d="M4 6h16M7.500 11h9M5.500 16h13"/>', right: '<path d="M4 6h16M11 11h9M7 16h13"/>', app: '<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M3 9h18M6.500 6.500h.01"/>',
  };
  const drawing = k => icon(ICONS[k] ?? ICONS.box);

  // ---- the bar of parts

  const kit = el("div", { id: "kit", role: "toolbar", "aria-label": w("parts") });
  const GROUPS = [["title", "subtitle", "text", "button", "link", "image"], ["table", "cards", "board", "calendar", "number", "chart", "form"], ["field", "long field", "checkbox", "choice"], ["box", "row", "grid", "divider", "popup", "screen"]];
  for (const g of GROUPS) kit.append(el("div", {}, ...g.map(k => {
    const b = el("button", { type: "button", "data-part": k }, drawing(k), el("span", {}, w(k)));
    b.addEventListener("click", e => { if (!dragged || !e.detail) add(k); });
    b.addEventListener("pointerdown", e => { if (k !== "screen" && e.pointerType === "mouse" && !e.button) hold(e, { kind: k }); });
    return b;
  })));
  // The browser's own undo loses lines when code was put by a program, so what the code was is kept here.
  let past = [], ahead = [], last = null, when = 0, stepping = false;
  text.addEventListener("input", () => {
    if (stepping || last === null || text.value === last) return;
    // Letters typed one after the other are undone together.
    if (Date.now() - when > 700 || Math.abs(text.value.length - last.length) > 1) past.push(last);
    when = Date.now();
    last = text.value;
    ahead = [];
  });
  function step(from, to) {
    if (!from.length) return;
    to.push(text.value);
    stepping = true;
    put(last = from.pop());
    stepping = false;
    when = 0;
    choose(-1);
  }
  const history_ = how => how === "undo" ? step(past, ahead) : step(ahead, past);
  const small = (k, act, more = {}) => el("button", { type: "button", "aria-label": w(k), title: w(k), onclick: act, ...more }, drawing(k));
  const modes = el("div", { class: "modes", role: "group" }, ...["use", "edit"].map(m => el("button", { type: "button", "data-mode": m, title: w(`${m}Tip`), onclick: () => mode(m === "edit") }, w(m))));
  $("top").append(el("div", { id: "how" }, small("undo", () => history_("undo")), small("redo", () => history_("redo")), modes));
  function mode(edit) {
    editing = edit;
    document.body.classList.toggle("editing", edit);
    for (const b of modes.children) b.setAttribute("aria-pressed", String((b.dataset.mode === "edit") === edit));
    if (!edit) choose(-1);
    else if (innerWidth < 860) editor.see("app");
  }

  // ---- the settings of what is chosen

  const tune = el("div", { id: "tune" });
  $("code").insertBefore(kit, $("editor"));
  $("code").insertBefore(tune, $("why"));
  const field = (label, input) => el("label", { class: "set" }, el("span", {}, label), input);
  const typing = (label, value, then, more) => field(label, el("input", { type: "text", value, spellcheck: "false", oninput: e => then(e.target.value), ...more }));
  const choice = (label, list, value, then) => {
    const e = el("select", { onchange: e => then(e.target.value) }, ...list.map(([v, t]) => el("option", { value: v }, t)));
    e.value = value;
    return field(label, e);
  };
  const press = (label, on, then, inner) => el("button", { type: "button", "aria-label": label, title: label, "aria-pressed": on == null ? null : String(!!on), onclick: then }, inner);
  const COLORS = ["accent", "danger", "muted", "#2f9e94", "#3b6fd4", "#8a4fc7", "#e8982a", "#1b1a18", "#ffffff"];
  const shown = c => ({ accent: "var(--amber)", danger: "var(--danger)", muted: "var(--soft)", panel: "var(--panel)" })[c] ?? c;
  function colors(label, now, then, list = COLORS) {
    const other = el("input", { type: "color", value: /^#[0-9a-f]{6}$/i.test(now ?? "") ? now : "#3a3f86", "aria-label": w("other"), title: w("other"), onchange: e => then(e.target.value) });
    return el("div", { class: "set colors", role: "group", "aria-label": label }, el("span", {}, label),
      press(w("none"), !now, () => then(null), el("i", { class: "none" })),
      ...list.map(c => { const i = el("i"); i.style.background = shown(c); return press(c, now === c, () => then(c), i); }), other);
  }

  function draw() {
    const all = lines();
    if (chosen < 0 || chosen >= all.length) return void tune.replaceChildren(...whole(all));
    const i = chosen, p = read(all[i]), k = p.kind;
    const set = f => { const q = read(lines()[i]); f(q); setLine(i, write(q)); };
    const setNow = f => { set(f); draw(); };
    const prop = (n, v) => paint(i, n, v);
    const rows = [], args = said(p);
    const literal = (n, label) => { const v = plain(args[n]); if (v != null) rows.push(typing(label, v, x => set(q => { const a = said(q); a[n] = quoted(x); q.what = a.join(" "); }), { "data-main": "" })); return v != null; };
    if (/^(title|subtitle|text|button|code)$/.test(k) && !(args.length === 1 && literal(0, w("says")))) rows.push(raw(w("value"), p.what));
    if (k === "link") {
      const m = p.what.match(new RegExp(`^(${TEXT})(?: to (${TEXT}))?$`));
      if (m) {
        const now = [plain(m[1]), plain(m[2]) ?? plain(m[1])];
        const send_ = () => set(q => { q.what = `${quoted(now[0])} to ${quoted(now[1])}`; });
        rows.push(typing(w("says"), now[0], x => { now[0] = x; send_(); }, { "data-main": "" }), typing(w("to"), now[1], x => { now[1] = x; send_(); }));
      } else rows.push(raw(w("value"), p.what));
    }
    if (/^(image|video|audio)$/.test(k) && !literal(0, w("address"))) rows.push(raw(w("value"), p.what));
    if (/^(field|long field|checkbox|popup)$/.test(k)) literal(1, w("hint"));
    if (k === "choice") {
      const m = p.what.match(/ from \[(.*)\]/), list = m && split(m[1]).map(plain);
      if (list?.every(x => x != null)) rows.push(typing(w("options"), list.join(", "), x => { const o = x.split(",").map(y => y.trim()).filter(Boolean); if (o.length) set(q => { q.what = q.what.replace(/ from \[.*\]/, () => ` from [${o.map(quoted).join(", ")}]`); }); }));
    }
    if (k === "number") { literal(0, w("name")); if (args.length > 1) rows.push(raw(w("value"), args[1], v => `${args[0]} ${v}`)); }
    if (k === "chart" || k === "for" || k === "if") rows.push(raw(w("value"), k === "chart" ? p.what : all[i].trim().replace(/^(for each|for|if)\s+/, ""), null, k));
    if (k === "grid") rows.push(choice(w("columns"), [1, 2, 3, 4, 5, 6].map(n => [n, n]), p.what, v => setNow(q => { q.what = v; })));
    if (VIEWS.test(k)) rows.push(...view(all, i, p));
    if (k === "form") { const d = data(); if (d.some(x => x.name === p.what)) rows.push(choice(w("from"), d.map(x => [x.name, x.name]), p.what, v => setNow(q => { q.what = v; }))); }

    const bar = el("div", { class: "look" });
    if (/^(title|subtitle|text)$/.test(k)) {
      const size = parseFloat(get(p, "size")) || { title: 30, subtitle: 20, text: 15 }[k];
      const sizes = [12, 13, 15, 17, 20, 24, 30, 36, 44, 56, 72], step = by => prop("size", by > 0 ? sizes.find(s => s > size) ?? 72 : sizes.findLast(s => s < size) ?? 12);
      const flag = n => get(p, n) === "yes";
      bar.append(press(w("smaller"), null, () => step(-1), "A−"), press(w("bigger"), null, () => step(1), "A+"), press(w("bold"), flag("bold"), () => prop("bold", flag("bold") ? null : "yes"), el("b", {}, "B")), press(w("italic"), flag("italic"), () => prop("italic", flag("italic") ? null : "yes"), el("em", {}, "I")),
        ...["left", "center", "right"].map(a => press(w(a), (get(p, "align") ?? "left") === a, () => prop("align", a === "left" ? null : a), drawing(a))));
      rows.push(bar, colors(w("color"), get(p, "color"), v => prop("color", v)));
    }
    if (/^(text|button|row|column|box|grid)$/.test(k)) rows.push(colors(w("background"), get(p, "background"), v => prop("background", v)));

    const tools = el("div", { class: "tools" }, small("up", () => shift(-1), { disabled: beside(all, i, -1) < 0 }), small("down", () => shift(1), { disabled: beside(all, i, 1) < 0 }), small("copy", twice), small("remove", remove), small("close", () => choose(-1)));
    tune.replaceChildren(el("div", { class: "head" }, drawing(k), el("b", {}, w(k)), tools), el("div", { class: "sets" }, ...rows));

    /** A calculation, taken when the field is left and only if it works. */
    function raw(label, value, whole_, start) {
      return field(label, el("input", { type: "text", class: "mono", value, spellcheck: "false", onkeydown: e => { if (e.key === "Enter") e.target.blur(); }, onchange: e => {
        const now = lines(), q = read(now[i]), v = e.target.value.trim();
        if (/^(for|if)$/.test(start)) now[i] = `${q.space}${start === "for" ? "for each" : start} ${v}`;
        else { q.what = whole_ ? whole_(v) : v; now[i] = write(q); }
        change(now, i);
      } }));
    }
  }

  /** What a table, cards, a board or a calendar shows. */
  function view(all, i, p) {
    const m = p.what.match(/^([\p{L}\p{N}_]+)([^]*)$/u), list = data(), d = list.find(x => x.name === m?.[1]);
    if (!d) return [];
    const rest = m[2].replace(/ by [\p{L}\p{N}_]+/u, ""), by = m[2].match(/ by ([\p{L}\p{N}_]+)/u)?.[1];
    const inner = (all, n) => all.findIndex((l, j) => j > i && j < endOf(all, i) && depth(l) === depth(all[i]) + 2 && word(l) === n);
    const showing = inner(all, "show"), listed = showing < 0 ? [] : all[showing].slice(all[showing].indexOf(":") + 1).trim().split(/[\s,]+/);
    const visible = d.fields.filter(f => f.kind !== "password"), picked = listed.length ? listed : visible.map(f => f.name);
    const build = (kind, d, fields, by, rest) => {
      const now = lines(), q = read(now[i]), every_ = fields.length === d.fields.length && fields.every((f, n) => f === d.fields[n].name);
      const axis = kind === "board" ? d.fields.filter(f => f.kind === "choice") : kind === "calendar" ? d.fields.filter(f => f.kind === "date") : [];
      const col = axis.find(f => f.name === by) ?? axis[0];
      if (/board|calendar/.test(kind) && !col) return;
      q.kind = kind;
      q.what = `${d.name}${col ? ` by ${col.name}` : ""}${rest}`;
      now[i] = write(q);
      // What was said about another list, and what not every way of showing has.
      const gone = d.name !== m[1] ? /^(show|search|sort|highlight|click)$/ : /board|calendar/.test(kind) ? /^(search|highlight)$/ : /^$/;
      for (let j = endOf(now, i) - 1; j > i; j--) if (gone.test(word(now[j]))) now.splice(j, 1);
      const at = inner(now, "show"), line = `${q.space}  show: ${fields.join(" ")}`;
      if (every_) { if (at >= 0) now.splice(at, 1); }
      else if (at >= 0) now[at] = line;
      else now.splice(i + 1, 0, line);
      change(now, i);
    };
    const searching = inner(all, "search");
    const ways = ["table", "cards", ...(d.choice ? ["board"] : []), ...(d.date ? ["calendar"] : [])];
    const others = picked.filter(n => !visible.some(f => f.name === n));
    return [
      list.length > 1 && choice(w("from"), list.map(x => [x.name, x.name]), d.name, v => { const to = list.find(x => x.name === v); build(p.kind, to, to.fields.map(f => f.name), null, ""); }),
      el("div", { class: "set" }, el("span", {}, w("as")), el("div", { class: "look" }, ...ways.map(k => press(w(k), k === p.kind, () => build(k, d, picked, by, rest), drawing(k))))),
      /board|calendar/.test(p.kind) && choice(w("by"), d.fields.filter(f => f.kind === (p.kind === "board" ? "choice" : "date")).map(f => [f.name, f.name]), by, v => build(p.kind, d, picked, v, rest)),
      el("div", { class: "set wide" }, el("span", {}, w("fields")), el("div", { class: "chips" }, ...visible.map(f => press(f.name, picked.includes(f.name), () => {
        const now = visible.map(x => x.name).filter(n => n === f.name ? !picked.includes(n) : picked.includes(n));
        if (now.length + others.length) build(p.kind, d, [...now, ...others], by, rest);
      }, f.name)))),
      /table|cards/.test(p.kind) && field(w("search"), el("input", { type: "checkbox", checked: searching >= 0, onchange: () => {
        const now = lines();
        if (searching >= 0) now.splice(searching, 1);
        else now.splice((showing >= 0 ? showing : i) + 1, 0, `${p.space}  search: ${visible.find(f => /text|long|email|phone/.test(f.kind))?.name ?? d.first.name}`);
        change(now, i);
      } })),
    ].filter(Boolean);
  }

  /** With nothing chosen: the app itself. */
  function whole(all) {
    const a = all.findIndex(l => /^app "/.test(l));
    const at = lookAt(all, "app");
    const value = n => { const j = at < 0 ? -1 : setting(all, at, n); if (j >= 0) return all[j].slice(all[j].indexOf(":") + 1).trim(); };
    const set = (n, v) => { const now = lines(); putSetting(now, "app", n, v); change(now, -1); };
    const name = plain(all[a]?.slice(4).trim());
    return [el("div", { class: "head" }, drawing("app"), el("b", {}, w("app")), el("span", { class: "tip" }, w("pick"))), el("div", { class: "sets" },
      name != null && typing(w("name"), name, v => setLine(a, `app ${quoted(v || "app")}`)),
      choice(w("tabs"), [["", w("top")], ["side", w("side")]], value("tabs") === "side" ? "side" : "", v => set("tabs", v || null)),
      choice(w("look"), [["", w("both")], ["light", w("light")], ["dark", w("dark")]], value("mode") ?? "", v => set("mode", v || null)),
      colors(w("accent"), value("accent"), v => set("accent", v), ["#3b6fd4", "#0b7a75", "#2f9e94", "#8a4fc7", "#c8536a", "#d9480f", "#e8982a"]))];
  }

  // ---- choosing

  function choose(line) {
    chosen = line ?? -1;
    draw();
    mark();
  }
  const over = el("div", { id: "over", "aria-hidden": "true" });
  document.body.append(over);
  const parts_ = line => [...document.querySelectorAll("#main *")].filter(e => e._line === line + 1);
  let frame = 0, drop = null, near = null;
  function outline(e, cls) {
    const r = e.getBoundingClientRect(), b = el("i", { class: cls });
    Object.assign(b.style, { left: `${r.left - 4}px`, top: `${r.top - 4}px`, width: `${r.width + 8}px`, height: `${r.height + 8}px` });
    return b;
  }
  function mark() {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(() => {
      const m = main.getBoundingClientRect(), out = [];
      over.style.clipPath = m.width ? `inset(${m.top}px ${innerWidth - m.right}px ${innerHeight - m.bottom}px ${m.left}px)` : "inset(50%)";
      if (near && near._line !== chosen + 1) out.push(outline(near, "near"));
      if (chosen >= 0) {
        const found = parts_(chosen);
        for (const e of found.slice(0, 60)) out.push(outline(e, "on"));
      }
      if (drop) {
        const b = el("i", { class: drop.how === "inside" ? "in" : "bar" });
        const r = drop.box;
        if (drop.how === "inside") Object.assign(b.style, { left: `${r.left}px`, top: `${r.top}px`, width: `${r.width}px`, height: `${r.height}px` });
        else if (drop.flat) Object.assign(b.style, { left: `${(drop.how === "before" ? r.left - 5 : r.right + 3)}px`, top: `${r.top}px`, width: "3px", height: `${r.height}px` });
        else Object.assign(b.style, { left: `${r.left}px`, top: `${drop.how === "before" ? r.top - 7 : r.bottom + 5}px`, width: `${r.width}px`, height: "3px" });
        out.push(b);
      }
      for (const [i, l] of [...$("paint").children].entries()) l.classList.toggle("chosen", i === chosen);
      over.replaceChildren(...out);
    });
  }
  let seen_ = null;
  function changed() {
    mark();
    // New data brings new settings to choose from.
    if (S === seen_ || tune.contains(document.activeElement)) return;
    seen_ = S;
    draw();
  }
  for (const end of ["animationend", "transitionend"]) main.addEventListener(end, mark);
  new MutationObserver(changed).observe(main, { childList: true, subtree: true, attributes: true, characterData: true });
  main.addEventListener("scroll", mark, { passive: true });
  new ResizeObserver(mark).observe(main);

  // Where the cursor is in the code is chosen in the app too.
  const follow = () => {
    const i = text.value.slice(0, text.selectionStart).split("\n").length - 1, part = partAt(lines(), i);
    if (part !== chosen) choose(part);
  };
  text.addEventListener("pointerup", () => setTimeout(follow));
  text.addEventListener("keyup", e => { if (/^(Arrow|Page|Home|End)/.test(e.key)) follow(); });
  let later_;
  text.addEventListener("input", () => {
    if (document.activeElement !== text || Date.now() - touched < 50) return;
    clearTimeout(later_);
    later_ = setTimeout(() => { if (document.activeElement === text) choose(partAt(lines(), text.value.slice(0, text.selectionStart).split("\n").length - 1)); }, 450);
  });

  // ---- with the mouse, in the app

  const partOf = e => { while (e && e !== main) { if (e._line) return e; e = e.parentElement; } return null; };
  const under = e => partOf(document.elementsFromPoint(e.clientX, e.clientY).find(x => main.contains(x) && x !== main));
  let dragged = false, held = null, ghost = null;
  function hold(e, what) {
    held = { ...what, x: e.clientX, y: e.clientY };
    dragged = false;
  }
  function target(e) {
    const m = main.getBoundingClientRect();
    if (e.clientX < m.left || e.clientX > m.right || e.clientY < m.top || e.clientY > m.bottom) return null;
    const all = lines(), x = under(e);
    if (!x) {
      const s = screenHere(all), last = [...main.children].at(-1);
      const r = last?.getBoundingClientRect() ?? { left: m.left + 30, right: m.right - 30, bottom: m.top + 30, width: m.width - 60, top: m.top + 30 };
      return s < 0 ? null : { line: s, how: last ? "inside" : "inside", box: { left: r.left, top: r.bottom + 6, width: r.width, height: 34 } };
    }
    const r = x.getBoundingClientRect(), line = x._line - 1, k = word(all[line]);
    const flat = !!x.parentElement?.closest(".p-row, .p-grid, .numbers, .charts, .buttons") && x.parentElement.matches(".p-row, .p-grid, .numbers, .charts, .buttons");
    const share = flat ? (e.clientX - r.left) / r.width : (e.clientY - r.top) / r.height;
    if (/^(row|column|box|grid|popup)$/.test(k) && share > .2 && share < .8) return { line, how: "inside", box: r };
    return { line, how: share < .5 ? "before" : "after", box: r, flat };
  }
  addEventListener("pointermove", e => {
    if (held && !ghost && Math.hypot(e.clientX - held.x, e.clientY - held.y) > 6) {
      dragged = true;
      const k = held.kind ?? word(lines()[held.line]);
      ghost = el("div", { id: "ghost" }, drawing(k), w(k));
      document.body.append(ghost);
      document.body.classList.add("dragging");
    }
    if (ghost) {
      ghost.style.transform = `translate(${e.clientX + 12}px, ${e.clientY + 10}px)`;
      drop = target(e);
      near = null;
      mark();
    } else if (editing) {
      const x = main.contains(e.target) ? partOf(e.target) : null;
      if (x !== near) { near = x; mark(); }
    }
  });
  function letGo(done) {
    const what = held, to = drop, moved = !!ghost;
    ghost?.remove();
    held = ghost = drop = null;
    document.body.classList.remove("dragging");
    mark();
    if (!done || !moved || !to) return;
    if (what.kind) add(what.kind, to);
    else move(what.line, to);
  }
  addEventListener("pointerup", () => letGo(true));
  addEventListener("pointercancel", () => letGo(false));
  main.addEventListener("pointerdown", e => {
    if (!editing) return;
    const x = partOf(e.target);
    if (x && e.pointerType === "mouse" && !e.button) hold(e, { line: x._line - 1 });
    if (e.target !== main) { e.preventDefault(); e.stopPropagation(); }
    document.activeElement?.blur();
  }, true);
  for (const kind of ["click", "dblclick", "mousedown", "change", "input", "dragstart"]) main.addEventListener(kind, e => {
    if (!editing) return;
    e.preventDefault();
    e.stopPropagation();
    if (kind === "click" && !dragged) choose((partOf(e.target)?._line ?? 0) - 1);
    if (kind === "dblclick") { const f = tune.querySelector("[data-main]"); f?.focus(); f?.select(); }
  }, true);
  addEventListener("keydown", e => {
    if (e.key === "Escape" && (held || chosen >= 0)) return held ? letGo(false) : choose(-1);
    if ((e.ctrlKey || e.metaKey) && !e.altKey && /^[zy]$/i.test(e.key) && (e.target === text || !e.target.closest?.("input"))) { e.preventDefault(); return void history_(e.shiftKey || /y/i.test(e.key) ? "redo" : "undo"); }
    if (e.target.closest?.("input, textarea, select")) return;
    if (chosen >= 0 && editing && /^(Delete|Backspace)$/.test(e.key)) { e.preventDefault(); remove(); }
  });

  document.body.classList.add("visual");
  mode(editing);
  (function begin() {
    if (!text.value) return void setTimeout(begin, 60);
    last = text.value;
    choose(-1);
  })();
})();
