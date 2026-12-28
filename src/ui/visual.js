"use strict";
// The Editor: an app made with the mouse, with no code on the screen. The parts are on the left, the app in the middle
// and the settings of what is chosen on the right. It only ever changes the code, as if it had been typed,
// so what is made here can be read and changed in Code, and the other way around.
(() => {
  if (window.web ? web.only || !new URLSearchParams(location.search).has("visual") : LOOK) return;
  const text = $("text"), main = $("main");
  const at = { en: 0, pt: 1, es: 2 }[tongue.id];
  const WORDS = {
    title: ["Title", "Título", "Título"], subtitle: ["Subtitle", "Subtítulo", "Subtítulo"], text: ["Text", "Texto", "Texto"], button: ["Button", "Botão", "Botón"],
    link: ["Link", "Link", "Enlace"], image: ["Picture", "Imagem", "Imagen"], field: ["Field", "Campo", "Campo"], "long field": ["Long text", "Texto longo", "Texto largo"],
    checkbox: ["Checkbox", "Caixinha", "Casilla"], choice: ["Choice", "Escolha", "Opción"], form: ["Form", "Formulário", "Formulario"], table: ["Table", "Tabela", "Tabla"],
    cards: ["Cards", "Cartões", "Tarjetas"], board: ["Board", "Quadro", "Tablero"], calendar: ["Calendar", "Calendário", "Calendario"], number: ["Number", "Número", "Número"],
    chart: ["Chart", "Gráfico", "Gráfico"], box: ["Box", "Caixa", "Caja"], row: ["Row", "Linha", "Fila"], column: ["Column", "Coluna", "Columna"], grid: ["Grid", "Grade", "Cuadrícula"],
    divider: ["Line", "Divisória", "Línea"], space: ["Space", "Espaço", "Espacio"], popup: ["Window", "Janela", "Ventana"], screen: ["Screen", "Tela", "Pantalla"],
    code: ["Exact text", "Texto exato", "Texto exacto"], video: ["Video", "Vídeo", "Video"], audio: ["Sound", "Som", "Sonido"], upload: ["File", "Arquivo", "Archivo"], if: ["Condition", "Condição", "Condición"], for: ["Repetition", "Repetição", "Repetición"],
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
    // What the Editor says.
    "markdown": ["Long article", "Artigo", "Artículo"],
    "section": ["Section", "Seção", "Sección"],
    "basic": ["Basics", "Básico", "Básico"],
    "layout": ["Layout", "Organização", "Organización"],
    "records": ["Your data", "Seus dados", "Tus datos"],
    "fill": ["To fill in", "Para preencher", "Para rellenar"],
    "findPart": ["Search parts", "Buscar partes", "Buscar partes"],
    "add": ["Add", "Adicionar", "Agregar"],
    "screens": ["Screens", "Telas", "Pantallas"],
    "data": ["Data", "Dados", "Datos"],
    "actions": ["Actions", "Ações", "Acciones"],
    "here": ["On this screen", "Nesta tela", "En esta pantalla"],
    "newScreen": ["New screen", "Nova tela", "Nueva pantalla"],
    "lists": ["Lists", "Listas", "Listas"],
    "listsTip": ["What the app keeps, like clients or tasks.", "O que o app guarda, como clientes ou tarefas.", "Lo que guarda la app, como clientes o tareas."],
    "newList": ["New list", "Nova lista", "Nueva lista"],
    "totals": ["Totals", "Totais", "Totales"],
    "totalsTip": ["Calculations about everything that is kept.", "Contas sobre tudo o que está guardado.", "Cálculos sobre todo lo guardado."],
    "newTotal": ["New total", "Novo total", "Nuevo total"],
    "temps": ["Temporary values", "Valores temporários", "Valores temporales"],
    "tempsTip": ["What the app remembers only while it is open.", "O que o app lembra só enquanto está aberto.", "Lo que la app recuerda solo mientras está abierta."],
    "newTemp": ["New value", "Novo valor", "Nuevo valor"],
    "actionsTip": ["What the app does. A button can run an action.", "O que o app faz. Um botão pode rodar uma ação.", "Lo que hace la app. Un botón puede ejecutar una acción."],
    "newAction": ["New action", "Nova ação", "Nueva acción"],
    "start": ["When the app opens", "Quando o app abre", "Cuando se abre la app"],
    "every": ["From time to time", "De tempos em tempos", "De vez en cuando"],
    "newEvery": ["Do something from time to time", "Fazer algo de tempos em tempos", "Hacer algo de vez en cuando"],
    "formula": ["Formula", "Fórmula", "Fórmula"],
    "route": ["Address of the API", "Endereço da API", "Dirección de la API"],
    "list": ["List", "Lista", "Lista"],
    "total": ["Total", "Total", "Total"],
    "temporary": ["Temporary value", "Valor temporário", "Valor temporal"],
    "action": ["Action", "Ação", "Acción"],
    "fieldsOf": ["What each one has", "O que cada um tem", "Qué tiene cada uno"],
    "newField": ["New field", "Novo campo", "Nuevo campo"],
    "field_": ["field", "campo", "campo"],
    "kind": ["Kind", "Tipo", "Tipo"],
    "k_auto": ["Automatic", "Automático", "Automático"],
    "k_text": ["Short text", "Texto curto", "Texto corto"],
    "k_long": ["Long text", "Texto longo", "Texto largo"],
    "k_number": ["Number", "Número", "Número"],
    "k_money": ["Money", "Dinheiro", "Dinero"],
    "k_date": ["Date", "Data", "Fecha"],
    "k_check": ["Yes or no", "Sim ou não", "Sí o no"],
    "k_choice": ["Options", "Opções", "Opciones"],
    "k_phone": ["Phone", "Telefone", "Teléfono"],
    "k_email": ["Email", "Email", "Correo"],
    "k_password": ["Password", "Senha", "Contraseña"],
    "k_image": ["Picture", "Imagem", "Imagen"],
    "k_video": ["Video", "Vídeo", "Video"],
    "k_audio": ["Sound", "Som", "Sonido"],
    "k_file": ["File", "Arquivo", "Archivo"],
    "k_one": ["One of: {}", "Um de: {}", "Uno de: {}"],
    "k_many": ["Many of: {}", "Vários de: {}", "Varios de: {}"],
    "k_calc": ["Calculation", "Conta", "Cálculo"],
    "content": ["Content", "Conteúdo", "Contenido"],
    "click": ["When clicked", "Ao clicar", "Al hacer clic"],
    "enter": ["When Enter is pressed", "Ao apertar Enter", "Al presionar Enter"],
    "changes": ["When it changes", "Quando muda", "Cuando cambia"],
    "does": ["What it does", "O que faz", "Qué hace"],
    "style": ["Look", "Aparência", "Aspecto"],
    "space_": ["Space and size", "Espaço e tamanho", "Espacio y tamaño"],
    "shows": ["Only when", "Só quando", "Solo cuando"],
    "which": ["Which ones", "Quais", "Cuáles"],
    "all": ["All of them", "Todos", "Todos"],
    "addCond": ["Add a condition", "Adicionar condição", "Agregar condición"],
    "nothing": ["Nothing", "Nada", "Nada"],
    "addStep": ["Add a step", "Adicionar passo", "Agregar paso"],
    "s_show": ["Show a message", "Mostrar um aviso", "Mostrar un aviso"],
    "s_stop": ["Stop with a message", "Parar com um aviso", "Parar con un aviso"],
    "s_go": ["Go to a screen", "Ir para uma tela", "Ir a una pantalla"],
    "s_link": ["Open an address", "Abrir um endereço", "Abrir una dirección"],
    "s_set": ["Change a value", "Mudar um valor", "Cambiar un valor"],
    "s_run": ["Run an action", "Rodar uma ação", "Ejecutar una acción"],
    "s_add": ["Add a record", "Adicionar um registro", "Agregar un registro"],
    "s_open": ["Open the form of a new record", "Abrir o formulário de um novo registro", "Abrir el formulario de un registro nuevo"],
    "s_delete": ["Delete records", "Excluir registros", "Eliminar registros"],
    "s_change": ["Change records", "Mudar registros", "Cambiar registros"],
    "s_if": ["Only if…", "Só se…", "Solo si…"],
    "s_copy": ["Copy a text", "Copiar um texto", "Copiar un texto"],
    "s_out": ["Sign out", "Sair da conta", "Cerrar sesión"],
    "s_code": ["Made in Code", "Feito no Código", "Hecho en Código"],
    "s_else": ["Otherwise", "Senão", "Si no"],
    "hand": ["This was written in Code.", "Isto foi escrito no Código.", "Esto se escribió en Código."],
    "seeCode": ["Open there", "Abrir lá", "Abrir allí"],
    "v_text": ["Text", "Texto", "Texto"],
    "v_number": ["Number", "Número", "Número"],
    "v_yes": ["Yes", "Sim", "Sí"],
    "v_no": ["No", "Não", "No"],
    "v_today": ["Today", "Hoje", "Hoy"],
    "v_now": ["Now", "Agora", "Ahora"],
    "v_empty": ["Nothing", "Vazio", "Vacío"],
    "v_app": ["From the app", "Do app", "De la app"],
    "v_put": ["Put a value of the app in the text", "Pôr um valor do app no texto", "Poner un valor de la app en el texto"],
    "is yes": ["is yes or filled in", "é sim ou está preenchido", "es sí o está relleno"],
    "is no": ["is no or empty", "é não ou está vazio", "es no o está vacío"],
    "is": ["is", "é", "es"],
    "is not": ["is not", "não é", "no es"],
    "<": ["is less than", "é menor que", "es menor que"],
    ">": ["is more than", "é maior que", "es mayor que"],
    "<=": ["is at most", "é no máximo", "es como máximo"],
    ">=": ["is at least", "é no mínimo", "es como mínimo"],
    "contains": ["has the text", "contém", "contiene"],
    "f_count": ["How many", "Quantos", "Cuántos"],
    "f_sum": ["Sum", "Soma", "Suma"],
    "f_average": ["Average", "Média", "Promedio"],
    "f_min": ["Smallest", "Menor", "El menor"],
    "f_max": ["Greatest", "Maior", "El mayor"],
    "of": ["Of", "De", "De"],
    "fieldN": ["Field", "Campo", "Campo"],
    "app_value": ["A value of the app", "Um valor do app", "Un valor de la app"],
    "calc": ["Shows", "Mostra", "Muestra"],
    "starts": ["Starts with", "Começa com", "Empieza con"],
    "sort": ["Order", "Ordem", "Orden"],
    "down": ["From the greatest", "Do maior para o menor", "Del mayor al menor"],
    "hidden": ["Without a tab", "Sem aba", "Sin pestaña"],
    "chooseFile": ["Choose a picture", "Escolher imagem", "Elegir imagen"],
    "chooseMedia": ["Choose a file", "Escolher arquivo", "Elegir archivo"],
    "bgImage": ["Picture behind", "Imagem de fundo", "Imagen de fondo"],
    "round": ["Round corners", "Cantos redondos", "Esquinas redondas"],
    "border": ["Border", "Borda", "Borde"],
    "shadow": ["Shadow", "Sombra", "Sombra"],
    "inside": ["Space inside", "Espaço dentro", "Espacio interior"],
    "gap": ["Space between", "Espaço entre", "Espacio entre"],
    "width": ["Width", "Largura", "Ancho"],
    "height": ["Height", "Altura", "Alto"],
    "spread": ["Sides", "Distribuição", "Distribución"],
    "j_start": ["Together at the start", "Juntos no começo", "Juntos al inicio"],
    "j_center": ["In the middle", "No meio", "En el medio"],
    "j_end": ["Together at the end", "Juntos no fim", "Juntos al final"],
    "j_between": ["Spread out", "Espalhados", "Separados"],
    "size": ["Size", "Tamanho", "Tamaño"],
    "align": ["Side", "Lado", "Lado"],
    "currency": ["Money", "Moeda", "Moneda"],
    "font": ["Letters", "Letras", "Letras"],
    "f_system": ["Clean", "Limpas", "Limpias"],
    "f_serif": ["Classic", "Clássicas", "Clásicas"],
    "f_round": ["Rounded", "Arredondadas", "Redondeadas"],
    "f_mono": ["Typewriter", "Máquina de escrever", "Máquina de escribir"],
    "hiddenTabs": ["No tabs", "Sem abas", "Sin pestañas"],
    "rename": ["Change the name anyway? What was already typed stays under the old name, and does not show with the new one.", "Mudar o nome mesmo assim? O que já foi digitado fica no nome antigo e não aparece com o novo.", "¿Cambiar el nombre igual? Lo que ya se escribió queda con el nombre anterior y no aparece con el nuevo."],
    "gone": ["Delete \"{}\"? What was typed in it won't show anymore.", "Excluir \"{}\"? O que foi digitado nele não aparece mais.", "¿Eliminar \"{}\"? Lo que se escribió ahí ya no aparece."],
    "sure": ["Delete", "Excluir", "Eliminar"],
    "yesChange": ["Change", "Mudar", "Cambiar"],
    "taken": ["There is already something called {}.", "Já existe algo chamado {}.", "Ya existe algo llamado {}."],
    "drag": ["Drag a part here, or click one on the left.", "Arraste uma parte para cá ou clique em uma ao lado.", "Arrastra una parte aquí o haz clic en una al lado."],
    "visualTab": ["Editor", "Editor", "Editor"],
    "codeTab": ["Code", "Código", "Código"],
    "minutes": ["minutes", "minutos", "minutos"],
    "seconds": ["seconds", "segundos", "segundos"],
    "hours": ["hours", "horas", "horas"],
    "days": ["days", "dias", "días"],
    "eachTime": ["Every", "A cada", "Cada"],
    "repeat": ["For each of", "Para cada um de", "Para cada uno de"],
    "result": ["New", "Novo", "Nuevo"],
    "pickLeft": ["Click a part of the app to change it.", "Clique em uma parte do app para mudar.", "Haz clic en una parte de la app para cambiarla."],
    "sticky": ["{} parts", "{} partes", "{} partes"],
    seeList: ["Change what this list has", "Mudar o que esta lista tem", "Cambiar lo que tiene esta lista"], highlight: ["Highlight", "Destacar", "Destacar"], "k_yes or no": ["Yes or no", "Sim ou não", "Sí o no"],
  };
  const w = (key, ...v) => (WORDS[key] ?? [key, key, key])[at].replace("{}", () => v[0]);
  const named = (en, pt, es) => [en, pt, es][at];

  // ---- the code, line by line. Lines are counted from 0 here

  const lines = () => text.value.split("\n");
  const depth = l => l.match(/^ */)[0].length;
  const word = l => l?.trim().match(/^(long field\b|[a-z_]+)/)?.[0] ?? "";
  const HOLDS = /^(row|column|box|grid|popup|if|for)$/;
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

  let chosen = -1, editing = false, busy = Promise.resolve();
  const bad = () => $("file-state").classList.contains("bad");
  // What the code was, to undo. The browser's own undo loses lines when code was put by a program.
  let past = [], ahead = [], last = null, when = 0;
  function remember(together) {
    if (last === null || text.value === last) return;
    // What is typed letter by letter is undone together.
    if (!together || Date.now() - when > 700) past.push(last);
    if (past.length > 300) past.shift();
    when = Date.now();
    last = text.value;
    ahead = [];
    arrows();
  }
  function put(source, together) {
    editor.replace(source);
    remember(together);
  }
  /** Changes the code only when rio accepts the new one, so a click never breaks an app. */
  function change(all, line) {
    const base = lines();
    return busy = busy.catch(() => {}).then(() => apply(base, all, line));
  }
  /** What changed between two versions of the code: from which line, how many and what is there now. */
  function between(was, now) {
    let from = 0, end = 0;
    while (from < was.length && from < now.length && was[from] === now[from]) from++;
    while (end < was.length - from && end < now.length - from && was.at(-1 - end) === now.at(-1 - end)) end++;
    return [from, was.length - from - end, now.slice(from, now.length - end)];
  }
  /** Whether what is chosen was just put there, and has to be brought to where it can be seen. */
  let arriving = false;
  async function apply(base, all, line) {
    const before = text.value, here = before.split("\n");
    // Another change arrived first, like a name that was being typed when this was clicked: both count.
    if (before !== base.join("\n")) {
      const [a, size, put_] = between(base, all), [b, size2, other] = between(base, here), moved = other.length - size2;
      if (a < b + size2 && b < a + size) return draw();
      const to = a >= b + size2 ? a + moved : a;
      all = [...here.slice(0, to), ...put_, ...here.slice(to + size)];
      if (line > b) line += moved;
    }
    const source = all.join("\n");
    if (source === before) return void choose(line);
    const { problem } = await send("/api/draft", { source });
    if (problem) {
      await send("/api/draft", { source: before });
      say(bad() ? w("broken") : w("cant", told(problem.message)), true);
      return draw();
    }
    put(source);
    arriving = true;
    choose(line);
  }
  /** Changes one line, without waiting: what is typed in a field shows at once. */
  function setLine(i, l) {
    const all = lines();
    all[i] = l;
    put(all.join("\n"), true);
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
    markdown: () => [`markdown: "**${w("New title")}** ${w("Write here")}"`], code: () => [`code: "${w("Write here")}"`],
    button: () => [`button: "${w("Press me")}"`, `  show "${w("It works!")}"`], link: () => [`link: "${w("link")}" to "https://"`], image: () => ['image: ""'], video: () => ['video: ""'], audio: () => ['audio: ""'],
    field: more => state(more, named("answer", "resposta", "respuesta"), '""', n => [`field: ${n} "${w("Write here")}"`]), "long field": more => state(more, named("message", "mensagem", "mensaje"), '""', n => [`long field: ${n} "${w("Write here")}"`]),
    checkbox: more => state(more, named("checked", "marcado", "marcado"), "no", n => [`checkbox: ${n} "${w("checkbox")}"`]),
    choice: more => state(more, named("size", "tamanho", "tamaño"), `"${w("Medium")}"`, n => [`choice: ${n} from ["${w("Small")}", "${w("Medium")}", "${w("Large")}"]`]),
    upload: more => state(more, named("chosen_file", "arquivo_escolhido", "archivo_elegido"), '""', n => [`upload: ${n}`]),
    form: more => [`form: ${records("", more).name}`], table: more => [`table: ${records("", more).name}`], cards: more => [`cards: ${records("", more).name}`],
    board: more => { const d = records("choice", more); return [`board: ${d.name} by ${d.choice.name}`, `  show: ${d.first.name}`]; },
    calendar: more => { const d = records("date", more); return [`calendar: ${d.name} by ${d.date.name}`, `  show: ${d.first.name}`]; },
    number: more => [`number: "${w("Total")}" count(${records("", more).name})`], chart: more => { const d = records("choice", more); return [`chart: count(${d.name}) by ${d.choice.name}`]; },
    box: () => ["box", `  subtitle: "${w("New subtitle")}"`, `  text: "${w("Write here")}"`], row: () => ["row", `  text: "${w("Write here")}"`, "  space", ...MAKE.button().map(l => `  ${l}`)],
    column: () => ["column", ...MAKE.subtitle().map(l => `  ${l}`), ...MAKE.text().map(l => `  ${l}`)],
    section: () => ["column", ...MAKE.title().map(l => `  ${l}`), ...MAKE.text().map(l => `  ${l}`), ...MAKE.button().map(l => `  ${l}`)],
    grid: () => ["grid: 2", ...MAKE.box().map(l => `  ${l}`), ...MAKE.box().map(l => `  ${l}`)], divider: () => ["divider"], space: () => ["space"],
    popup: more => state(more, named("showing", "aberta", "abierta"), "no", n => [`button: "${w("Open")}"`, `  ${n} = yes`, `popup: ${n} "${w("New title")}"`, `  text: "${w("Write here")}"`]),
    if: more => state(more, named("visible", "visivel", "visible"), "yes", n => [`if ${n}`, ...MAKE.text().map(l => `  ${l}`)]),
    for: more => { const d = records("", more), v = fresh(named("item", "item", "elemento")); return [`for each ${v} in ${d.name}`, "  box", `    text: ${v}.${d.first.name}`]; },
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
      if (chosen >= 0 && chosen < all.length && word(all[chosen]) === "screen") to = { line: chosen, how: "inside" };
      else if (chosen >= 0 && chosen < all.length && PART.test(word(all[chosen])) && partAt(all, chosen) === chosen) to = { line: chosen, how: HOLDS.test(word(all[chosen])) ? "inside" : "after" };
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
    all.splice(i, 0, ...made.map(l => " ".repeat(d) + l));
    for (const [what, block] of more) {
      const [from, size] = addBlock(all, block, what);
      if (from <= i) i += size;
    }
    if (kind === "section") {
      const own = fresh(named("section", "secao", "seccion"));
      all[i] += ` as ${own}`;
      const size = all.length, before = block(all, "design") >= 0 && block(all, "design") < i;
      for (const [n, v] of [["space_inside", "48 32"], ["background", "panel"], ["round", "16"]]) putSetting(all, own, n, v);
      if (before) i += all.length - size;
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
    markdown: '<path d="M5 4h14v16H5z"/><path d="M8.500 8.500h7M8.500 12h7M8.500 15.500h4"/>', section: '<rect x="3" y="4" width="18" height="16" rx="2.500"/><path d="M7 9h10" class="w"/><path d="M7 13h7"/><path d="M7 16.500h4"/>', video: '<rect x="3" y="5" width="18" height="14" rx="2.500"/><path d="M10 9v6l5-3z" class="f"/>', audio: '<path d="M9 18V6l10-2v12"/><circle cx="6.500" cy="18" r="2.500"/><circle cx="16.500" cy="16" r="2.500"/>', code: '<path d="M8 7l-5 5 5 5M16 7l5 5-5 5"/>', upload: '<path d="M12 16V5M7.500 9L12 4.500 16.500 9M4 16v3.500h16V16"/>', for: '<path d="M4 9a5 5 0 0 1 5-4h9M15 2l3 3-3 3M20 15a5 5 0 0 1-5 4H6M9 22l-3-3 3-3"/>', if: '<path d="M12 21v-7M12 14L5 7M12 14l7-7M5 12V7h5M14 7h5v5"/>',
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

  // ---- calculations, as things to choose from

  const NAME = "[\\p{L}\\p{N}_]+", REF = new RegExp(`^${NAME}(\\.${NAME})*$`, "u");
  /** Cuts a calculation where a word is, outside of texts and parentheses. */
  function cutAt(l, mark) {
    const out = [];
    let from = 0;
    outside(l, i => { if (i >= from && l.startsWith(mark, i)) { out.push(l.slice(from, i)); from = i + mark.length; } });
    return [...out, l.slice(from)].map(x => x.trim());
  }
  const lists = () => data().map(d => d.name);
  const fieldsIn = name => {
    const d = S?.data?.[name], all = lines(), at = all.findIndex(l => l.trimEnd() === `  list ${name}`);
    if (!d) return [];
    const calcs = at < 0 ? [] : all.slice(at + 1, endOf(all, at)).filter(l => depth(l) === 4).map(l => l.match(new RegExp(`^    (${NAME}) = `, "u"))?.[1]).filter(Boolean);
    return [...d.fields.filter(f => !/^(many|password)$/.test(f.kind)), ...calcs.map(name => ({ name, kind: "calc" }))];
  };
  const defined = kind => {
    const all = lines(), m = block(all, "memory");
    return m < 0 ? [] : all.flatMap((l, i) => { const x = i > m && i < endOf(all, m) && l.match(new RegExp(`^  ${kind} (${NAME})(?: = (.*))?$`, "u")); return x ? [{ name: x[1], value: x[2] ?? "", line: i }] : []; });
  };
  const does = () => {
    const all = lines(), b = block(all, "logic");
    return b < 0 ? [] : all.flatMap((l, i) => i > b && i < endOf(all, b) && depth(l) === 2 && l.trim() ? [{ line: i, kind: word(l), name: l.trim().match(new RegExp(`^(?:action|formula) (${NAME})`, "u"))?.[1], args: l.match(/\(([^)]*)\)/)?.[1].split(",").map(x => x.trim()).filter(Boolean) ?? [] }] : []);
  };
  /** What a calculation on a line can use: { expr, kind, options }. */
  function scope(i, extra) {
    const all = lines(), out = [], put = (expr, more = {}) => out.push({ expr, ...more });
    if (extra) for (const f of fieldsIn(extra)) put(f.name, f);
    for (const x of defined("temporary")) put(x.name, { kind: /^(yes|no)$/.test(x.value) ? "check" : /^-?[\d.]+$/.test(x.value) ? "number" : "" });
    for (const x of defined("total")) put(x.name, { kind: "number" });
    let d = i >= 0 && all[i] ? depth(all[i]) + 1 : 0;
    for (let j = i; j >= 0 && d > 0; j--) if (all[j]?.trim() && depth(all[j]) < d) {
      d = depth(all[j]);
      const loop = all[j].match(new RegExp(`^\\s*for each (${NAME}) in (${NAME})`, "u"));
      if (loop) for (const f of fieldsIn(loop[2])) put(`${loop[1]}.${f.name}`, { ...f, name: undefined });
      if (/^  action /.test(all[j])) for (const a of does().find(x => x.line === j)?.args ?? []) put(a);
    }
    return out;
  }
  const nice = expr => words(expr).replace(/\./g, " › ");

  /** `"Total: " + total` as the text `Total: {total}`, or null when it is more than that. */
  function toText(expr, known) {
    const all = cutAt(expr, " + ");
    if (!all.some(x => plain(x) != null)) return null;
    const out = all.map(x => plain(x) ?? (REF.test(x) && known.some(k => k.expr === x) ? `{${x}}` : null));
    return out.includes(null) ? null : out.join("");
  }
  function fromText(said, known) {
    const all = said.split(/(\{[^{}]+\})/).filter(Boolean).map(x => known.some(k => `{${k.expr}}` === x) ? { ref: x.slice(1, -1) } : { is: x });
    const out = [];
    for (const x of all) x.is != null && out.at(-1)?.is != null ? out.at(-1).is += x.is : out.push({ ...x });
    if (!out.length) return '""';
    // Two values are added when no text comes with them.
    if (out.length > 1 && out[0].ref && out[1].ref) out.unshift({ is: "" });
    if (out.length === 1 && out[0].ref) out.push({ is: "" });
    return out.map(x => x.ref ?? quoted(x.is)).join(" + ");
  }

  // ---- the pieces of the panels

  const small = (k, act, more = {}) => el("button", { type: "button", "aria-label": w(k), title: w(k), onclick: act, ...more }, drawing(k));
  const field = (label, ...inputs) => el(inputs.length > 1 ? "div" : "label", { class: "set" }, label && el("span", {}, label), ...inputs);
  const typing = (label, value, then, more) => field(label, el("input", { type: "text", value, spellcheck: "false", oninput: e => then(e.target.value), ...more }));
  /** A text that counts when the field is left. */
  const entry = (value, then, more) => el("input", { type: "text", value, spellcheck: "false", onkeydown: e => { if (e.key === "Enter") e.target.blur(); }, onchange: e => then(e.target.value.trim(), e.target), ...more });
  const pickOne = (list, value, then, more = {}) => {
    const e = el("select", { onchange: e => then(e.target.value), ...more }, ...list.map(([v, t]) => el("option", { value: v }, t)));
    e.value = value;
    return e;
  };
  const choice = (label, list, value, then) => field(label, pickOne(list, value, then));
  const tickBox = (label, on, then) => el("label", { class: "set tick" }, el("input", { type: "checkbox", checked: on, onchange: e => then(e.target.checked) }), el("span", {}, label));
  const press = (label, on, then, inner) => el("button", { type: "button", "aria-label": label, title: label, "aria-pressed": on == null ? null : String(!!on), onclick: then }, inner);
  const link = (text, then) => el("button", { type: "button", class: "more", onclick: then }, text);
  /** A part of the settings, that can be closed and stays so. */
  const shut = new Set();
  function group(name, ...kids) {
    kids = kids.flat().filter(Boolean);
    if (!kids.length) return null;
    const d = el("details", { open: !shut.has(name), ontoggle: () => d.open ? shut.delete(name) : shut.add(name) }, el("summary", {}, w(name)), ...kids);
    return d;
  }
  const byHand = i => el("div", { class: "hand" }, el("span", {}, w("hand")), link(w("seeCode"), () => editor.goTo(i + 1)));
  const COLORS = ["accent", "danger", "muted", "#2f9e94", "#3b6fd4", "#8a4fc7", "#e8982a", "#1b1a18", "#ffffff"];
  const shown_ = c => ({ accent: "var(--amber)", danger: "var(--danger)", muted: "var(--soft)", panel: "var(--panel)" })[c] ?? c;
  function colors(label, now, then, list = COLORS) {
    const other = el("input", { type: "color", value: /^#[0-9a-f]{6}$/i.test(now ?? "") ? now : "#3a3f86", "aria-label": w("other"), title: w("other"), onchange: e => then(e.target.value) });
    return el("div", { class: "set colors", role: "group", "aria-label": label }, el("span", {}, label), el("div", { class: "dots" },
      press(w("none"), !now, () => then(null), el("i", { class: "none" })),
      ...list.map(c => { const i = el("i"); i.style.background = shown_(c); return press(c, now === c, () => then(c), i); }), other));
  }
  const amount = (label, value, then, step = 4) => field(label, el("input", { type: "number", min: 0, step, value: value ?? "", placeholder: "–", onchange: e => then(e.target.value === "" ? null : String(Math.max(0, Number(e.target.value)))) }));

  /** One value: a text, a number, yes or no, a date or something of the app. */
  function valueBox(expr, known, then, like) {
    const ref = known.some(k => k.expr === expr), said = toText(expr, known);
    const now = like?.options && plain(expr) != null ? "option" : said != null ? "text" : /^-?\d+(\.\d+)?$/.test(expr) ? "number" : /^(yes|no|today|now|empty)$/.test(expr) ? expr : ref ? `=${expr}` : "?";
    const start = { text: '""', number: "0", option: quoted(like?.options?.[0] ?? "") };
    const kinds = [like?.options && ["option", w("k_choice")], ["text", w("v_text")], ["number", w("v_number")], ["yes", w("v_yes")], ["no", w("v_no")], ["today", w("v_today")], ["empty", w("v_empty")], now === "now" && ["now", w("v_now")], now === "?" && ["?", w("s_code")]].filter(Boolean);
    const e = pickOne(kinds, now, v => then(v === "?" ? expr : v[0] === "=" ? v.slice(1) : start[v] ?? v), { "aria-label": w("value") });
    if (known.length) e.append(el("optgroup", { label: w("v_app") }, ...known.map(k => el("option", { value: `=${k.expr}` }, nice(k.expr)))));
    e.value = now;
    const box = el("div", { class: "value" }, e);
    if (now === "text") box.append(entry(said, v => then(fromText(v, known)), { "aria-label": w("v_text") }));
    if (now === "number") box.append(el("input", { type: "number", step: "any", value: expr, "aria-label": w("v_number"), onchange: x => then(String(Number(x.target.value) || 0)) }));
    if (now === "option") box.append(pickOne(like.options.map(o => [o, o]), plain(expr), v => then(quoted(v)), { "aria-label": w("k_choice") }));
    return box;
  }
  /** Conditions joined by `and`. Gives null when there is one that isn't of these. */
  const OPS = ["is", "is not", "<", ">", "<=", ">="];
  function readCond(expr, known) {
    const all = cutAt(expr, " and ").map(c => {
      let m;
      if (REF.test(c) && !/^(yes|no)$/.test(c)) return { name: c, op: "is yes" };
      if ((m = c.match(/^not (.+)$/)) && REF.test(m[1])) return { name: m[1], op: "is no" };
      if ((m = c.match(/^contains\(([^,()]+), (.+)\)$/)) && REF.test(m[1])) return { name: m[1], op: "contains", value: m[2] };
      if ((m = c.match(new RegExp(`^(${NAME}(?:\\.${NAME})*) (is not|is|<=|>=|<|>) ([^]+)$`, "u"))) && cutAt(m[3], " or ").length === 1 && !/^(in|not)\b/.test(m[3])) return { name: m[1], op: m[2], value: m[3] };
      return null;
    });
    return all.includes(null) || !all.every(c => known.some(k => k.expr === c.name)) ? null : all;
  }
  const writeCond = all => all.map(c => c.op === "is yes" ? c.name : c.op === "is no" ? `not ${c.name}` : c.op === "contains" ? `contains(${c.name}, ${c.value})` : `${c.name} ${c.op} ${c.value}`).join(" and ");
  const newCond = known => { const k = known.find(k => k.kind === "check") ?? known[0]; return { name: k.expr, op: "is yes" }; };
  function condBox(expr, known, then, line, needed) {
    const all = expr ? readCond(expr, known) : [];
    if (!all) return byHand(line);
    const save = () => then(writeCond(all));
    return el("div", { class: "conds" }, ...all.map((c, n) => {
      const k = known.find(x => x.expr === c.name) ?? {};
      return el("div", { class: "cond" },
        el("div", {}, pickOne(known.map(x => [x.expr, nice(x.expr)]), c.name, v => { all[n] = { name: v, op: "is yes" }; save(); }, { "aria-label": w("fieldN") }), all.length > (needed ? 1 : 0) && small("remove", () => { all.splice(n, 1); save(); })),
        pickOne(["is yes", "is no", ...OPS, "contains"].map(o => [o, w(o)]), c.op, v => {
          c.op = v;
          if (/^is (yes|no)$/.test(v)) delete c.value;
          else c.value ??= k.options ? quoted(k.options[0]) : k.kind === "date" ? "today" : /number|money|calc/.test(k.kind) || /[<>]/.test(v) ? "0" : '""';
          save();
        }, { "aria-label": w("shows") }),
        c.value != null && valueBox(c.value, known.filter(x => x.expr !== c.name), v => { c.value = v; save(); }, k));
    }), known.length > 0 && link(`+ ${w("addCond")}`, () => { all.push(newCond(known)); save(); }));
  }
  /** `count(task where done)`, `sum(sale.value)` or a value of the app. */
  const FUNCS = ["count", "sum", "average", "min", "max"];
  function readCalc(expr) {
    const m = expr.match(new RegExp(`^(${FUNCS.join("|")})\\((${NAME})(?:\\.(${NAME}))?(?: where ([^]+))?\\)$`, "u"));
    return m && lists().includes(m[2]) ? { f: m[1], list: m[2], field: m[3], cond: m[4] ?? "" } : null;
  }
  const numbers = name => { const all = fieldsIn(name), some = all.filter(f => /number|money|calc/.test(f.kind)); return some.length ? some : all; };
  const writeCalc = c => `${c.f}(${c.list}${c.f === "count" ? "" : `.${c.field ?? numbers(c.list)[0]?.name}`}${c.cond ? ` where ${c.cond}` : ""})`;
  function calcBox(expr, then, line, app = true) {
    const c = readCalc(expr), refs = app ? scope(line).filter(k => !k.expr.includes(".")) : [], ref = refs.some(k => k.expr === expr);
    if (!c && !ref) return [byHand(line)];
    const save = more => then(writeCalc({ ...c, ...more })), first = lists()[0];
    const kinds = [...(first ? FUNCS.map(f => [f, w(`f_${f}`)]) : []), ...(refs.length ? [["=", w("app_value")]] : [])];
    return [
      field(w("calc"), pickOne(kinds, c ? c.f : "=", f => f === "=" ? then(refs[0].expr) : c ? save({ f }) : then(writeCalc({ f, list: first })))),
      ref && field("", pickOne(refs.map(k => [k.expr, nice(k.expr)]), expr, then)),
      c && choice(w("of"), lists().map(n => [n, nice(n)]), c.list, list => then(writeCalc({ f: c.f, list }))),
      c && c.f !== "count" && choice(w("fieldN"), numbers(c.list).map(f => [f.name, nice(f.name)]), c.field, field => save({ field })),
      c && el("div", { class: "set tall" }, el("span", {}, w("shows")), condBox(c.cond, scope(-1, c.list), cond => save({ cond }), line)),
    ].filter(Boolean);
  }

  // ---- what happens: steps, one under the other

  /** Steps as { said, under }: a line, and the ones that belong to it. */
  function chunks(all) {
    const out = [];
    for (const l of all) {
      if (!l.trim()) continue;
      if (depth(l) && out.length) out.at(-1).under.push(l.slice(2));
      else out.push({ said: l, under: [] });
    }
    return out;
  }
  const flat = list => list.flatMap(c => [c.said, ...c.under.map(l => `  ${l}`)]);
  const pairs = t => { const all = t.trim() ? split(t).map(x => x.match(new RegExp(`^(${NAME}): ([^]+)$`, "u"))) : []; return all.includes(null) ? null : all.map(m => [m[1], m[2]]); };
  const LOOP = new RegExp(`^for each (${NAME}) in (${NAME})(?: where ([^]+))?$`, "u"), CALL = new RegExp(`^(${NAME})\\(([^]*)\\)$`, "u");
  function readStep(c, line) {
    const s = c.said, temps = defined("temporary").map(x => x.name), known = scope(line);
    let m;
    if (c.under.length) {
      if ((m = s.match(LOOP)) && lists().includes(m[2])) {
        const sets = c.under.map(l => l.match(new RegExp(`^${m[1]}\\.(${NAME}) = ([^]+)$`, "u")));
        return sets.includes(null) ? null : { k: "change", v: m[1], list: m[2], cond: m[3] ?? "", sets: sets.map(x => [x[1], x[2]]) };
      }
      return (m = s.match(/^if ([^]+)$/)) ? { k: "if", cond: m[1] } : s === "else" ? { k: "else" } : null;
    }
    if ((m = s.match(/^(show|stop) ([^]+)$/)) && (toText(m[2], known) != null)) return { k: m[1], value: m[2] };
    if ((m = s.match(/^go ([^]+)$/)) && plain(m[1]) != null) return { k: "go", to: plain(m[1]) };
    if ((m = s.match(/^open (".*")$/))) return { k: "link", to: plain(m[1]) };
    if ((m = s.match(new RegExp(`^(add|open new) (${NAME})\\(([^]*)\\)$`, "u"))) && lists().includes(m[2])) { const p = pairs(m[3]); return p && { k: m[1] === "add" ? "add" : "open", list: m[2], sets: p }; }
    if ((m = s.match(new RegExp(`^delete (${NAME})(?: where ([^]+))?$`, "u"))) && lists().includes(m[1])) return { k: "delete", list: m[1], cond: m[2] ?? "" };
    if ((m = s.match(new RegExp(`^(${NAME}) = ([^]+)$`, "u"))) && temps.includes(m[1])) return { k: "set", name: m[1], value: m[2] };
    if (s === "sign_out()") return { k: "out" };
    if ((m = s.match(CALL))) {
      if (m[1] === "copy") return { k: "copy", value: m[2] };
      const a = does().find(x => x.kind === "action" && x.name === m[1]);
      if (a) return { k: "run", name: m[1], args: m[2].trim() ? split(m[2]) : [] };
    }
    return null;
  }
  const writeStep = x => ({
    show: () => [`show ${x.value}`], stop: () => [`stop ${x.value}`], go: () => [`go ${quoted(x.to)}`], link: () => [`open ${quoted(x.to)}`], out: () => ["sign_out()"], copy: () => [`copy(${x.value})`],
    set: () => [`${x.name} = ${x.value}`], run: () => [`${x.name}(${x.args.join(", ")})`],
    add: () => [`add ${x.list}(${x.sets.map(([f, v]) => `${f}: ${v}`).join(", ")})`], open: () => [`open new ${x.list}(${x.sets.map(([f, v]) => `${f}: ${v}`).join(", ")})`],
    delete: () => [`delete ${x.list}${x.cond ? ` where ${x.cond}` : ""}`],
    change: () => [`for each ${x.v} in ${x.list}${x.cond ? ` where ${x.cond}` : ""}`, ...x.sets.map(([f, v]) => `  ${x.v}.${f} = ${v}`)],
  })[x.k]();
  const chunk = ([said, ...under]) => ({ said, under: under.map(l => l.slice(2)) });
  const screenNames = () => (S?.screens ?? []).map(s => s.name);
  const usual = f => f?.options ? quoted(f.options[0]) : f?.kind === "check" ? "yes" : /number|money/.test(f?.kind) ? "0" : f?.kind === "date" ? "today" : '""';
  const settable = list => (S?.data?.[list]?.fields ?? []).filter(f => !/^(many|image|video|audio|file|password)$/.test(f.kind));
  /** A new step of a kind, ready to be changed, or nothing when the app has nothing for it. */
  function newStep(k, line) {
    const temp = defined("temporary")[0], act = does().find(x => x.kind === "action" && x.line !== line), list = lists()[0], f = list && settable(list)[0], known = scope(line);
    return { show: { k, value: quoted(w("It works!")) }, stop: { k, value: quoted(w("Write here")) }, go: screenNames().length && { k, to: screenNames()[0] }, link: { k, to: "https://" }, copy: { k, value: quoted(w("Write here")) }, out: /sign_in\(/.test(text.value) && { k },
      set: temp && { k, name: temp.name, value: /^(yes|no)$/.test(temp.value) ? temp.value === "yes" ? "no" : "yes" : temp.value }, run: act && { k, name: act.name, args: act.args.map(() => '""') },
      add: f && { k, list, sets: [[f.name, usual(f)]] }, open: list && { k, list, sets: [] }, delete: list && { k, list, cond: "" }, change: f && { k, v: known.some(x => x.expr.startsWith("x.")) ? "each_one" : "x", list, cond: "", sets: [[f.name, usual(f)]] },
      if: known.length && { k, cond: writeCond([newCond(known)]) } }[k];
  }
  const STEPS = ["show", "go", "set", "add", "change", "delete", "open", "run", "if", "link", "copy", "stop", "out"];
  function stepsBox(all, line, then, deep = 0) {
    const list = chunks(all), save = () => then(flat(list)), known = scope(line);
    const setsBox = (x, fields, put) => el("div", { class: "pairs" }, ...x.sets.map(([f, v], n) => el("div", { class: "cond" },
      el("div", {}, pickOne(fields.map(y => [y.name, nice(y.name)]), f, to => { x.sets[n] = [to, usual(fields.find(y => y.name === to))]; put(); }, { "aria-label": w("fieldN") }), (x.sets.length > 1 || x.k !== "change") && small("remove", () => { x.sets.splice(n, 1); put(); })),
      valueBox(v, known, to => { x.sets[n][1] = to; put(); }, fields.find(y => y.name === f)))),
      fields.length > x.sets.length && link(`+ ${w("fieldN")}`, () => { const f = fields.find(y => !x.sets.some(z => z[0] === y.name)); x.sets.push([f.name, usual(f)]); put(); }));
    const cards = list.map((c, n) => {
      const x = readStep(c, line), put = () => { list[n] = chunk(writeStep(x)); save(); }, inside = [];
      const listPick = after => choice(w("list"), lists().map(l => [l, nice(l)]), x.list, v => { x.list = v; after(v); put(); });
      const where = () => el("div", { class: "set tall" }, el("span", {}, w("which")), condBox(x.cond, scope(-1, x.list), v => { x.cond = v; put(); }, line));
      if (!x) inside.push(byHand(line));
      else if (/^(show|stop)$/.test(x.k)) inside.push(saying("", x.value, known, v => { x.value = v; put(); }, true));
      else if (x.k === "copy") inside.push(valueBox(x.value, known, v => { x.value = v; put(); }));
      else if (x.k === "go") inside.push(field("", pickOne(screenNames().map(s => [s, s]), x.to, v => { x.to = v; put(); })));
      else if (x.k === "link") inside.push(field("", entry(x.to, v => { x.to = v; put(); })));
      else if (x.k === "set") inside.push(field("", pickOne(defined("temporary").map(s => [s.name, nice(s.name)]), x.name, v => { x.name = v; put(); })), valueBox(x.value, known, v => { x.value = v; put(); }));
      else if (x.k === "run") {
        const acts = does().filter(a => a.kind === "action");
        inside.push(field("", pickOne(acts.map(a => [a.name, nice(a.name)]), x.name, v => { x.name = v; x.args = acts.find(a => a.name === v).args.map(() => '""'); put(); })));
        const args = acts.find(a => a.name === x.name).args;
        x.args.forEach((v, i) => inside.push(el("div", { class: "set tall" }, el("span", {}, nice(args[i] ?? "")), valueBox(v, known, to => { x.args[i] = to; put(); }))));
      } else if (/^(add|open)$/.test(x.k)) inside.push(listPick(() => { x.sets = x.k === "add" ? [[settable(x.list)[0].name, usual(settable(x.list)[0])]] : []; }), setsBox(x, settable(x.list), put));
      else if (x.k === "delete") inside.push(listPick(() => { x.cond = ""; }), where());
      else if (x.k === "change") inside.push(listPick(v => { x.cond = ""; const f = settable(v)[0]; x.sets = [[f.name, usual(f)]]; }), where(), setsBox(x, settable(x.list), put));
      else if (x.k === "if") inside.push(condBox(x.cond, known, v => { if (v) { c.said = `if ${v}`; save(); } }, line, true));
      if (x && /^(if|else)$/.test(x.k)) inside.push(stepsBox(c.under, line, v => { c.under = v; save(); }, deep + 1));
      const swap = by => { [list[n], list[n + by]] = [list[n + by], list[n]]; save(); };
      const loose = by => list[n + by] && c.said !== "else" && list[n + by].said !== "else" && !(by > 0 && list[n + 2]?.said === "else") && !(list[n + 1]?.said === "else");
      return el("div", { class: "step" }, el("div", { class: "head" }, el("b", {}, w(x ? `s_${x.k}` : "s_code")), el("div", { class: "tools" },
        small("up", () => swap(-1), { disabled: !loose(-1) }), small("down", () => swap(1), { disabled: !loose(1) }),
        small("remove", () => { list.splice(n, list[n + 1]?.said === "else" ? 2 : 1); if (!list.length) list.push(chunk(writeStep(newStep("show", line)))); save(); }, { disabled: list.length === 1 && x?.k === "show" }))), ...inside);
    });
    const kinds = STEPS.filter(k => (k !== "if" || deep < 3) && newStep(k, line));
    const more = pickOne([["", `+ ${w("addStep")}`], ...kinds.map(k => [k, w(`s_${k}`)])], "", k => {
      if (!k) return;
      const x = newStep(k, line);
      list.push(k === "if" ? { said: `if ${x.cond}`, under: writeStep(newStep("show", line)) } : chunk(writeStep(x)));
      save();
    }, { class: "more", "aria-label": w("addStep") });
    return el("div", { class: "steps" }, ...cards, more);
  }
  /** A text that can have values of the app inside. */
  function saying(label, expr, known, then, waits) {
    const said = toText(expr, known), input = waits ? entry(said, v => then(fromText(v, known))) : el("input", { type: "text", value: said, spellcheck: "false", "data-main": "", oninput: e => then(fromText(e.target.value, known)) });
    const box = el("div", { class: "set tall" }, label && el("span", {}, label), el("div", { class: "value" }, input, known.length > 0 && pickOne([["", "+"], ...known.map(k => [k.expr, nice(k.expr)])], "", v => {
      if (!v) return;
      const a = input.selectionStart ?? input.value.length;
      input.value = `${input.value.slice(0, a)}{${v}}${input.value.slice(input.selectionEnd ?? a)}`;
      then(fromText(input.value, known));
      insert.value = "";
    }, { class: "insert", title: w("v_put"), "aria-label": w("v_put") })));
    const insert = box.querySelector(".insert") ?? {};
    return box;
  }

  // ---- the settings of a part

  const tune = el("aside", { id: "tune", "aria-label": w("style") });
  /** Draws a panel again and leaves the person where they were in it. */
  function keep(panel, kids) {
    const now = panel.contains(document.activeElement) ? document.activeElement : null, SEL = "input, select, textarea, button, summary";
    const place = now ? [...panel.querySelectorAll(SEL)].indexOf(now) : -1, top = panel.scrollTop, typed = now?.type === "text" ? [now.value, now.selectionStart, now.selectionEnd, now.defaultValue] : null;
    panel.replaceChildren(...kids.filter(Boolean));
    panel.scrollTop = top;
    const again = panel.querySelectorAll(SEL)[place];
    if (!again || again.tagName !== now.tagName || again.type !== now.type) return;
    again.focus({ preventScroll: true });
    if (typed) { again.value = typed[0]; again.setSelectionRange(typed[1], typed[2]); }
  }
  let shownLine = -2;
  function draw() {
    const all = lines(), i = chosen, fresh_ = shownLine !== i;
    shownLine = i;
    const kids = i < 0 || i >= all.length ? whole(all) : depth(all[i]) === 2 ? { screen: screenSets, list: listSets, total: totalSets, temporary: tempSets }[word(all[i])]?.(all, i) ?? actionSets(all, i) : partSets(all, i);
    // Another part starts from its first setting.
    if (fresh_) { tune.replaceChildren(...kids.filter(Boolean)); tune.scrollTop = 0; } else keep(tune, kids);
    left();
  }
  const heading = (icon_, name, ...tools) => el("div", { class: "head" }, drawing(icon_), el("b", {}, name), el("div", { class: "tools" }, ...tools));

  function partSets(all, i) {
    const p = read(all[i]), k = p.kind, known = scope(i), args = said(p);
    const set = f => { const q = read(lines()[i]); f(q); setLine(i, write(q)); };
    const now = f => { const all = lines(), q = read(all[i]); f(q); all[i] = write(q); change(all, i); };
    const inside = n => q => { const a = said(q); return v => { a[n] = v; q.what = a.join(" "); }; };
    const rows = [];
    /** A text of the part, with values of the app in it. */
    const literal = (n, label) => {
      if (toText(args[n] ?? "", known) != null) rows.push(saying(label, args[n], known, v => set(q => inside(n)(q)(v))));
      else rows.push(args[n] ? el("div", { class: "set tall" }, el("span", {}, label), valueBox(args[n], known, v => now(q => inside(n)(q)(v)))) : typing(label, "", v => set(q => { q.what = [args[0], quoted(v)].filter(Boolean).join(" "); })));
    };
    if (/^(title|subtitle|text|button|code)$/.test(k)) literal(0, w("says"));
    if (k === "markdown") {
      const said = p.what.startsWith('"""') ? null : plain(p.what);
      rows.push(said == null ? byHand(i) : el("div", { class: "set tall" }, el("span", {}, w("says")), el("textarea", { rows: 8, "data-main": "", value: said, oninput: e => set(q => { q.what = `"${e.target.value.replace(/\\/g, "\\\\").replace(/"/g, '\\"').replace(/\n/g, "\\n")}"`; }) })));
    }
    if (k === "link") {
      const m = p.what.match(new RegExp(`^(${TEXT})(?: to (${TEXT}))?$`));
      if (m) {
        const it = [plain(m[1]), plain(m[2]) ?? plain(m[1])], names = screenNames(), away = !names.includes(it[1]);
        const go = q => { q.what = `${quoted(it[0])} to ${quoted(it[1])}`; };
        rows.push(typing(w("says"), it[0], x => { it[0] = x; set(go); }, { "data-main": "" }), choice(w("to"), [["", w("address")], ...names.map(n => [n, n])], away ? "" : it[1], v => { it[1] = v || "https://"; now(go); }));
        if (away) rows.push(typing(w("address"), it[1], x => { it[1] = x; set(go); }));
      } else rows.push(byHand(i));
    }
    if (/^(image|video|audio)$/.test(k)) {
      if (!window.web) rows.push(chooser(k, name => now(q => { q.what = quoted(name); })));
      if (plain(p.what) != null) rows.push(typing(w("address"), plain(p.what), x => set(q => { q.what = quoted(x); })));
      else rows.push(el("div", { class: "set tall" }, el("span", {}, w("value")), valueBox(p.what, known, v => now(q => { q.what = v; }))));
    }
    if (/^(field|long field|checkbox|popup)$/.test(k)) literal(1, w(k === "popup" ? "title" : "hint"));
    if (/^(field|long field|checkbox|upload|popup)$/.test(k)) {
      const temps = defined("temporary");
      if (temps.some(x => x.name === args[0])) rows.push(choice(w("temporary"), temps.map(x => [x.name, nice(x.name)]), args[0], v => now(q => inside(0)(q)(v))));
    }
    if (k === "choice") {
      const m = p.what.match(/ from \[(.*)\]/), list = m && split(m[1]).map(plain), from = p.what.match(new RegExp(` from (${NAME})$`, "u"))?.[1];
      const say = o => ` from [${o.map(quoted).join(", ")}]`, source = v => now(q => { q.what = q.what.replace(/ from [^]*$/, () => v ? ` from ${v}` : say([w("Small"), w("Medium")])); });
      if (list?.every(x => x != null) || lists().includes(from)) {
        rows.push(choice(w("from"), [["", w("k_choice")], ...lists().map(n => [n, nice(n)])], from ?? "", source));
        if (list) rows.push(field(w("options"), entry(list.join(", "), x => { const o = x.split(",").map(y => y.trim()).filter(Boolean); if (o.length) now(q => { q.what = q.what.replace(/ from \[.*\]/, () => say(o)); }); })));
      } else rows.push(byHand(i));
    }
    if (k === "number") {
      if (args.length > 1) literal(0, w("name"));
      rows.push(...calcBox(args.at(-1), v => now(q => { const a = said(q); a[a.length - 1] = v; if (a.length < 2 && /\(/.test(v)) a.unshift(quoted(w("Total"))); q.what = a.join(" "); }), i));
    }
    if (k === "chart") {
      const m = p.what.match(new RegExp(`^(.+\\)) by (${NAME})$`, "u")), c = m && readCalc(m[1]);
      if (!c) rows.push(byHand(i));
      else rows.push(...calcBox(m[1], v => now(q => { const list = readCalc(v).list, by = list === c.list ? m[2] : fieldsIn(list).find(f => f.kind === "choice")?.name ?? fieldsIn(list)[0].name; q.what = `${v} by ${by}`; }), i, false),
        choice(w("by"), fieldsIn(c.list).map(f => [f.name, nice(f.name)]), m[2], v => now(q => { q.what = `${m[1]} by ${v}`; })));
    }
    if (k === "for") {
      const m = all[i].trim().match(new RegExp(`^for each (${NAME}) in (${NAME})(?: where (.+?))?( sort .+?)?( limit \\d+)?$`, "u"));
      if (!m || !lists().includes(m[2])) rows.push(byHand(i));
      else {
        const put = (list, cond, sort) => { const all = lines(), was = m[2]; let body = `${p.space}for each ${m[1]} in ${list}${cond ? ` where ${cond}` : ""}${sort ?? ""}${m[5] ?? ""}`; all[i] = body; if (list !== was) for (let j = i + 1; j < endOf(all, i); j++) all[j] = all[j].replace(new RegExp(`(?<![\\p{L}\\p{N}_.])${m[1]}\\.(${NAME})`, "gu"), (x, f) => fieldsIn(list).some(y => y.name === f) ? x : `${m[1]}.${fieldsIn(list)[0].name}`); change(all, i); };
        rows.push(choice(w("repeat"), lists().map(n => [n, nice(n)]), m[2], v => put(v, "", "")), el("div", { class: "set tall" }, el("span", {}, w("which")), condBox(m[3] ?? "", scope(-1, m[2]), v => put(m[2], v, m[4]), i)), ...sorting(m[2], (m[4] ?? "").replace(/^ sort /, ""), v => put(m[2], m[3], v ? ` sort ${v}` : "")));
      }
    }
    if (k === "if") rows.push(el("div", { class: "set tall" }, el("span", {}, w("shows")), condBox(all[i].trim().slice(3), known, v => { if (!v) return; const all = lines(); all[i] = `${p.space}if ${v}`; change(all, i); }, i, true)));
    if (k === "grid") rows.push(/^\d*$/.test(p.what) ? choice(w("columns"), [1, 2, 3, 4, 5, 6].map(n => [String(n), n]), p.what || "2", v => now(q => { q.what = v; })) : byHand(i));
    if (VIEWS.test(k)) rows.push(...view(all, i, p));
    if (k === "form" && lists().includes(p.what)) rows.push(choice(w("from"), lists().map(n => [n, nice(n)]), p.what, v => now(q => { q.what = v; })));

    const loose = /^(if|for)$/.test(k), tools = [small("up", () => shift(-1), { disabled: beside(all, i, -1) < 0 }), small("down", () => shift(1), { disabled: beside(all, i, 1) < 0 }), small("copy", twice), small("remove", remove), small("close", () => choose(-1))];
    return [heading(k, w(k), ...tools), group("content", ...rows), !loose && !VIEWS.test(k) && !/^(form|popup|divider|space|link|video|audio)$/.test(k) && group(/^(field|long field)$/.test(k) ? "enter" : /^(checkbox|choice|upload)$/.test(k) ? "changes" : "click", clicking(all, i, p)), !loose && lookSets(all, i, p)].flat();
  }
  /** What a part does. A button can do many things, and the others one, which can be an action. */
  function clicking(all, i, p) {
    const button = p.kind === "button";
    const own = button ? all.slice(i + 1, endOf(all, i)).map(l => l.slice(p.space.length + 2)) : [];
    const steps = p.act ? [p.act.replace(/^ do\s+/, "")] : own;
    const save = list => {
      const now = lines(), q = read(now[i]), simple = list.length === 1;
      q.act = simple && !(button && !p.act) ? ` do ${list[0]}` : "";
      if (button) now.splice(i, endOf(now, i) - i, write(q), ...(q.act ? [] : list.map(l => `${q.space}  ${l}`)));
      else now[i] = write(q);
      change(now, i);
    };
    if (button) return stepsBox(steps, i, save);
    const c = steps.length ? chunks(steps)[0] : null, x = c && readStep(c, i), ONE = ["go", "set", "run", "add", "open", "show", "link", "copy"];
    const kinds = [["", w("nothing")], ...ONE.filter(k => newStep(k, i)).map(k => [k, w(`s_${k}`)]), c && !x && ["?", w("s_code")]].filter(Boolean);
    const e = pickOne(kinds, c ? x && ONE.includes(x.k) ? x.k : "?" : "", k => {
      if (k === "?") return;
      if (k) return save(writeStep(newStep(k, i)));
      const now = lines(), q = read(now[i]);
      q.act = "";
      now[i] = write(q);
      change(now, i);
    }, { "aria-label": w("does") });
    const box = el("div", { class: "one" }, field("", e));
    if (c) { const s = stepsBox(steps, i, v => save(v.slice(0, 1))); s.lastChild.remove(); for (const h of s.querySelectorAll(".step > .head")) h.remove(); box.append(s); }
    return box;
  }
  /** Puts a file of the person next to the app. */
  function chooser(kind, then) {
    const file = el("input", { type: "file", hidden: true, accept: `${kind}/*`, onchange: async () => {
      const f = file.files[0];
      if (!f) return;
      try { then((await send(`/api/upload/beside?name=${encodeURIComponent(f.name)}`, f)).name); } catch (e) { complain(trouble(e)); }
    } });
    return el("div", { class: "set" }, file, el("button", { type: "button", class: "wide", onclick: () => file.click() }, w(kind === "image" ? "chooseFile" : "chooseMedia")));
  }
  const sorting = (list, now, then) => { const [by, down] = now.split(/ (?=down$)/); return [choice(w("sort"), [["", w("none")], ...fieldsIn(list).map(f => [f.name, nice(f.name)])], by, v => then(v && `${v}${down ? " down" : ""}`)), by && tickBox(w("down"), !!down, on => then(`${by}${on ? " down" : ""}`))].filter(Boolean); };

  function lookSets(all, i, p) {
    const k = p.kind, prop = (n, v) => paint(i, n, v), has = n => get(p, n), bar = el("div", { class: "look" }), look = [], room = [];
    const px = v => v == null ? "" : parseFloat(v);
    if (/^(title|subtitle|text|button|link)$/.test(k)) {
      const size = parseFloat(has("size")) || { title: 30, subtitle: 20 }[k] || 15;
      const sizes = [12, 13, 15, 17, 20, 24, 30, 36, 44, 56, 72], step = by => prop("size", by > 0 ? sizes.find(s => s > size) ?? 72 : sizes.findLast(s => s < size) ?? 12);
      const flag = n => has(n) === "yes";
      bar.append(press(w("smaller"), null, () => step(-1), "A−"), press(w("bigger"), null, () => step(1), "A+"), press(w("bold"), flag("bold"), () => prop("bold", flag("bold") ? null : "yes"), el("b", {}, "B")), press(w("italic"), flag("italic"), () => prop("italic", flag("italic") ? null : "yes"), el("em", {}, "I")));
      if (/^(title|subtitle|text)$/.test(k)) bar.append(...["left", "center", "right"].map(a => press(w(a), (has("align") ?? "left") === a, () => prop("align", a === "left" ? null : a), drawing(a))));
      look.push(bar, colors(w("color"), has("color"), v => prop("color", v)));
    }
    if (!/^(image|video|audio|space|divider|title|subtitle|link)$/.test(k)) {
      look.push(colors(w("background"), has("background"), v => prop("background", v), ["panel", ...COLORS.filter(c => c !== "muted")]));
      if (/^(row|column|box|grid)$/.test(k) && !window.web) look.push(field(w("bgImage"), chooser("image", name => prop("background", quoted(name))).lastChild));
    }
    if (!/^(space|divider|title|subtitle|link|audio|checkbox)$/.test(k)) look.push(tickBox(w("border"), has("border") != null && has("border") !== "none", on => prop("border", on ? "1px solid line" : null)), tickBox(w("shadow"), has("shadow") === "yes", on => prop("shadow", on ? "yes" : null)), amount(w("round"), px(has("round")), v => prop("round", v), 2));
    if (/^(row|column|box|grid|text|button)$/.test(k)) room.push(amount(w("inside"), px(has("space_inside")), v => prop("space_inside", v)));
    if (/^(row|column|box|grid)$/.test(k)) room.push(amount(w("gap"), px(has("gap")), v => prop("gap", v)));
    if (k === "row") room.push(choice(w("spread"), [["", w("j_start")], ["center", w("j_center")], ["end", w("j_end")], ["space-between", w("j_between")]], has("justify") ?? "", v => prop("justify", v || null)));
    if (!/^(space|divider)$/.test(k)) {
      const wide = has("width") ?? "", ways = ["25%", "33%", "50%", "66%", "75%", "100%"];
      room.push(choice(w("width"), [["", w("none")], ...ways.map(x => [x, x]), ...(wide && !ways.includes(wide) ? [[wide, wide]] : [])], wide, v => prop("width", v || null)));
    }
    if (/^(row|column|box|grid|image|space)$/.test(k)) room.push(amount(w("height"), px(has("height")), v => prop("height", v), 10));
    return [group("style", ...look), group("space_", ...room)];
  }

  /** What a table, cards, a board or a calendar shows. */
  function view(all, i, p) {
    const m = p.what.match(new RegExp(`^(${NAME})(?: by (${NAME}))?(?: where ([^]+?))?(?: by (${NAME}))?$`, "u")), list = data(), d = list.find(x => x.name === m?.[1]);
    if (!d) return [byHand(i)];
    const by = m[2] ?? m[4], cond = m[3] ?? "";
    const inner = (all, n) => all.findIndex((l, j) => j > i && j < endOf(all, i) && depth(l) === depth(all[i]) + 2 && word(l) === n);
    const says = n => { const j = inner(all, n); return j < 0 ? "" : all[j].slice(all[j].indexOf(":") + 1).trim(); };
    const visible = fieldsIn(d.name), picked = says("show") ? says("show").split(/[\s,]+/) : visible.filter(f => f.kind !== "calc").map(f => f.name);
    const build = (kind, d, fields, by, cond) => {
      const now = lines(), q = read(now[i]);
      const axis = kind === "board" ? d.fields.filter(f => f.kind === "choice") : kind === "calendar" ? d.fields.filter(f => f.kind === "date") : [];
      const col = axis.find(f => f.name === by) ?? axis[0];
      if (/board|calendar/.test(kind) && !col) return;
      q.kind = kind;
      q.what = `${d.name}${col ? ` by ${col.name}` : ""}${cond ? ` where ${cond}` : ""}`;
      now[i] = write(q);
      // What was said about another list, and what not every way of showing has.
      const gone = d.name !== m[1] ? /^(show|search|sort|highlight|click)$/ : /board|calendar/.test(kind) ? /^(search|highlight)$/ : /^$/;
      for (let j = endOf(now, i) - 1; j > i; j--) if (gone.test(word(now[j]))) now.splice(j, 1);
      const usual_ = d.fields.filter(f => !/^(many|password)$/.test(f.kind)).map(f => f.name);
      line(now, "show", fields && String(fields) !== String(usual_) ? fields.join(" ") : "", q.space);
      change(now, i);
    };
    const line = (now, n, v, space) => {
      const at = inner(now, n);
      if (at >= 0) v ? now[at] = `${space}  ${n}: ${v}` : now.splice(at, 1);
      else if (v) now.splice(n === "show" ? i + 1 : endOf(now, i), 0, `${space}  ${n}: ${v}`);
    };
    const say = (n, v) => { const now = lines(); line(now, n, v, p.space); change(now, i); };
    const ways = ["table", "cards", ...(d.choice ? ["board"] : []), ...(d.date ? ["calendar"] : [])];
    const others = picked.filter(n => !visible.some(f => f.name === n)), marks = visible.filter(f => f.kind === "calc" || f.kind === "check");
    return [
      choice(w("from"), list.map(x => [x.name, nice(x.name)]), d.name, v => build(p.kind, list.find(x => x.name === v), null, null, "")),
      el("div", { class: "set" }, el("span", {}, w("as")), el("div", { class: "look" }, ...ways.map(k => press(w(k), k === p.kind, () => build(k, d, picked, by, cond), drawing(k))))),
      /board|calendar/.test(p.kind) && choice(w("by"), d.fields.filter(f => f.kind === (p.kind === "board" ? "choice" : "date")).map(f => [f.name, nice(f.name)]), by, v => build(p.kind, d, picked, v, cond)),
      el("div", { class: "set tall" }, el("span", {}, w("fields")), el("div", { class: "chips" }, ...visible.map(f => press(nice(f.name), picked.includes(f.name), () => {
        const now = picked.includes(f.name) ? picked.filter(n => n !== f.name) : [...picked, f.name];
        if (now.length) build(p.kind, d, now, by, cond);
      }, nice(f.name))))),
      el("div", { class: "set tall" }, el("span", {}, w("which")), condBox(cond, scope(-1, d.name), v => build(p.kind, d, picked, by, v), i)),
      ...(p.kind === "calendar" ? [] : sorting(d.name, says("sort"), v => say("sort", v))),
      /table|cards/.test(p.kind) && tickBox(w("search"), !!says("search"), on => say("search", on ? visible.find(f => /text|long|email|phone/.test(f.kind))?.name ?? d.first.name : "")),
      /table|cards/.test(p.kind) && marks.length > 0 && choice(w("highlight"), [["", w("nothing")], ...marks.map(f => [f.name, nice(f.name)])], says("highlight"), v => say("highlight", v)),
      link(w("seeList"), () => choose(lines().findIndex(l => l.trimEnd() === `  list ${d.name}`))),
    ].filter(Boolean);
  }

  // ---- the settings of what isn't a part: the app, the screens and what it keeps

  const CURRENCIES = ["BRL", "USD", "EUR", "GBP", "ARS", "MXN", "CLP", "COP", "PEN", "UYU", "JPY", "CAD"];
  function whole(all) {
    const a = all.findIndex(l => /^app "/.test(l)), at = lookAt(all, "app");
    const value = n => { const j = at < 0 ? -1 : setting(all, at, n); if (j >= 0) return all[j].slice(all[j].indexOf(":") + 1).trim(); };
    const set = (n, v) => { const now = lines(); putSetting(now, "app", n, v); change(now, -1); };
    const name = plain(all[a]?.slice(4).trim()), money = all.findIndex((l, j) => j > a && j < endOf(all, Math.max(a, 0)) && word(l) === "currency"), coin = money < 0 ? "" : all[money].split(":")[1].trim();
    const FONTS = [["", w("f_system")], ['"Georgia, Cambria, serif"', w("f_serif")], ['"Nunito, Quicksand, ui-rounded, Trebuchet MS, sans-serif"', w("f_round")], ['"Cascadia Code, Consolas, ui-monospace, monospace"', w("f_mono")]], font = value("font") ?? "";
    return [heading("app", w("app")), el("p", { class: "tip" }, w("pickLeft")), group("content",
      name != null && typing(w("name"), name, v => setLine(a, `app ${quoted(v || "app")}`)),
      choice(w("currency"), [["", w("nothing")], ...[...new Set([...CURRENCIES, coin].filter(Boolean))].map(c => [c, c])], coin, v => {
        const now = lines();
        if (money >= 0) v ? now[money] = `  currency: ${v}` : now.splice(money, 1);
        else if (v) now.splice(a + 1, 0, `  currency: ${v}`);
        change(now, -1);
      })), group("style",
      colors(w("accent"), value("accent"), v => set("accent", v), ["#5b4bdb", "#3b6fd4", "#0b7a75", "#2f9e94", "#8a4fc7", "#c8536a", "#d9480f", "#e8982a"]),
      colors(w("background"), value("background"), v => set("background", v), ["#ffffff", "#f7f6ff", "#f4f8f4", "#fff8ee", "#12121a", "#0f1a17"]),
      choice(w("font"), FONTS.some(f => f[0] === font) ? FONTS : [...FONTS, [font, w("s_code")]], font, v => set("font", v || null)),
      amount(w("round"), value("round") == null ? "" : parseFloat(value("round")), v => set("round", v), 2),
      choice(w("tabs"), [["", w("top")], ["side", w("side")], ["hidden", w("hiddenTabs")]], ["side", "hidden"].includes(value("tabs")) ? value("tabs") : "", v => set("tabs", v || null)),
      choice(w("look"), [["", w("both")], ["light", w("light")], ["dark", w("dark")]], value("mode") ?? "", v => set("mode", v || null)))];
  }
  function screenSets(all, i) {
    const m = all[i].match(new RegExp(`^  screen (${TEXT})( hidden)?( as .*?)?(?: when ([^]+?))?( as .*)?$`)), list = screens(all), n = list.indexOf(i), known = scope(-1);
    const put = (more = {}) => { const now = lines(), x = { name: m[1], hidden: m[2], cond: m[4] ?? "", ...more }; now[i] = `  screen ${x.name}${x.hidden ? " hidden" : ""}${m[3] ?? ""}${x.cond ? ` when ${x.cond}` : ""}${m[5] ?? ""}`; return now; };
    const swap = by => {
      const now = lines(), [a, b] = by > 0 ? [i, list[n + 1]] : [list[n - 1], i], one = now.slice(a, endOf(now, a)), two = now.slice(b, endOf(now, b)), middle = now.slice(endOf(now, a), b);
      now.splice(a, endOf(now, b) - a, ...two, ...middle, ...one);
      change(now, by > 0 ? a + two.length + middle.length : a);
    };
    return [heading("screen", w("screen"), small("up", () => swap(-1), { disabled: n < 1 }), small("down", () => swap(1), { disabled: n > list.length - 2 }), small("remove", () => erase(i), { disabled: list.length < 2 }), small("close", () => choose(-1))),
      m ? group("content", field(w("name"), entry(plain(m[1]), v => {
        if (!v || v === plain(m[1])) return draw();
        if (screenNames().includes(v)) return say(w("taken", v), true), draw();
        // Everything that goes to this screen follows its name.
        const now = put({ name: quoted(v) }).map((l, j) => j === i ? l : l.replace(new RegExp(`(?<=\\b(?:go|to) )${m[1].replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}`, "g"), () => quoted(v)));
        change(now, i);
      })), tickBox(w("hidden"), !!m[2], on => change(put({ hidden: on }), i)), el("div", { class: "set tall" }, el("span", {}, w("shows")), condBox(m[4] ?? "", known, v => change(put({ cond: v }), i), i))) : byHand(i)];
  }

  /** A name as rio writes it. */
  const RESERVED = /^(id|in|and|or|not|empty|yes|no|true|false|if|then|else|this|where|sort|by|do|as|is|when|limit|today|now)$/;
  const asName = v => { const n = v.trim().toLowerCase().replace(/[^\p{L}\p{N}]+/gu, "_").replace(/^[_\d]+|_+$/g, ""); return RESERVED.test(n) ? `${n}_1` : n; };
  /** Changes a name where it is used, never inside of a text. `where` says in which lines, and `after` what comes before it. */
  function renamed(all, was, now, fits = () => true, dots = false) {
    const mark = new RegExp(`(?<![\\p{L}\\p{N}_${dots ? "" : "."}])${was}(?![\\p{L}\\p{N}_])`, "gu"), texts = new RegExp(TEXT, "g");
    return all.map((l, i) => {
      if (!fits(l, i)) return l;
      let out = "", from = 0;
      for (const t of l.matchAll(texts)) { out += l.slice(from, t.index).replace(mark, now) + t[0]; from = t.index + t[0].length; }
      return out + l.slice(from).replace(mark, now);
    });
  }
  const used = name => S?.records?.[name]?.length > 0;
  /** Takes out a line of a block and what is under it, with the empty line around it. */
  async function erase(i) {
    const all = lines(), name = all[i].match(new RegExp(`^  list (${NAME})`, "u"))?.[1];
    if (name && used(name) && !await ask(w("gone", nice(name)), w("sure"))) return;
    const end = endOf(all, i), top = all.findLastIndex((l, j) => j < i && l.trim() && !depth(l));
    all.splice(i, end - i);
    if (all[i] !== undefined && !all[i].trim() && !all[i - 1]?.trim()) all.splice(i, 1);
    else if (all[i]?.trim() === "" && i - 1 === top) all.splice(i, 1);
    if (endOf(all, top) === top + 1) all.splice(top, all[top + 1]?.trim() === "" ? 2 : 1);
    change(all, -1);
  }
  const outers = i => [small("remove", () => erase(i)), small("close", () => choose(-1))];

  const KINDS = ["", "text", "long_text", "number", "money", "date", "yes or no", "choice", "phone", "email", "password", "image", "video", "audio", "file"];
  const KNAME = { "": "k_auto", long_text: "k_long", long: "k_long", "yes or no": "k_check", check: "k_check" };
  function listSets(all, i) {
    const name = all[i].trim().slice(5), d = S?.data?.[name], end = endOf(all, i), rows = [];
    const others = lists().filter(n => n !== name);
    const put = (j, l) => { const now = lines(); now[j] = l; change(now, i); };
    for (let j = i + 1; j < end; j++) {
      const m = all[j].match(new RegExp(`^    (${NAME})(?:(: | = )([^]+))?$`, "u"));
      if (!m || (m[1] === "allow" && !m[2])) { if (all[j].trim() && depth(all[j]) === 4) rows.push(el("div", { class: "step" }, byHand(j))); continue; }
      const [, n, sign, what = ""] = m, f = d?.fields.find(x => x.name === n), calc = sign === " = ";
      const options = !calc && /^["']/.test(what) ? what.match(new RegExp(TEXT, "g")).map(plain) : null;
      const now = calc ? "=" : options ? "choice" : what;
      const kinds = [...KINDS.map(k => [k, w(KNAME[k] ?? `k_${k}`) + (k === "" && f ? ` (${w(KNAME[f.kind] ?? (/^(one|many)$/.test(f.kind) ? "list" : `k_${f.kind}`))})` : "")]), ...others.flatMap(o => [[`one ${o}`, w("k_one", nice(o))], [`many ${o}`, w("k_many", nice(o))]]), ["=", w("k_calc")]];
      if (!kinds.some(k => k[0] === now)) kinds.push([now, w("s_code")]);
      const swap = by => { const now = lines(); [now[j], now[j + by]] = [now[j + by], now[j]]; change(now, i); };
      const near = by => depth(all[j + by] ?? "") === 4 && j + by > i && j + by < end;
      rows.push(el("div", { class: "step" }, el("div", { class: "head" }, entry(nice(n), v => newName(j, n, v), { "aria-label": w("name"), class: "title" }), el("div", { class: "tools" }, small("up", () => swap(-1), { disabled: !near(-1) }), small("down", () => swap(1), { disabled: !near(1) }), small("remove", async () => {
        if (S.records?.[name]?.some(r => r.values[n]) && !await ask(w("gone", nice(n)), w("sure"))) return;
        const now = lines();
        now.splice(j, 1);
        change(now, i);
      }))),
        field("", pickOne(kinds, now, v => {
          const nums = d?.fields.filter(x => x.name !== n && /number|money/.test(x.kind)) ?? [];
          put(j, `    ${n}${v === "choice" ? `: ${quoted(w("Small"))} ${quoted(w("Large"))}` : v === "=" ? ` = ${nums[0]?.name ?? 1} * ${nums[1]?.name ?? 2}` : v ? `: ${v}` : ""}`);
        }, { "aria-label": w("kind") })),
        options && field(w("options"), entry(options.join(", "), v => { const o = v.split(",").map(x => x.trim()).filter(Boolean); if (o.length) put(j, `    ${n}: ${o.map(quoted).join(" ")}`); })),
        calc && calcField(j, n, what, name)));
    }
    /** `price * quantity`: two things and what is done with them. */
    function calcField(j, n, what, list) {
      const m = what.match(new RegExp(`^(${NAME}|[\\d.]+) ([-+*/]) (${NAME}|[\\d.]+)$`, "u")), known = scope(-1, list).filter(k => k.expr !== n);
      if (!m) { const c = readCond(what, known); return c ? condBox(what, known, v => put(j, `    ${n} = ${v}`), j, true) : byHand(j); }
      const save = (a, o, b) => put(j, `    ${n} = ${a} ${o} ${b}`), side = (v, then) => valueBox(v, known, then);
      return el("div", { class: "cond" }, side(m[1], v => save(v, m[2], m[3])), pickOne([["+", "+"], ["-", "−"], ["*", "×"], ["/", "÷"]], m[2], v => save(m[1], v, m[3])), side(m[3], v => save(m[1], m[2], v)));
    }
    async function newName(j, was, said) {
      const now = asName(said), all = lines();
      if (!now || now === was) return draw();
      if (fieldsIn(name).some(f => f.name === now)) return say(w("taken", nice(now)), true), draw();
      if (S.records?.[name]?.some(r => r.values[was]) && !await ask(w("rename"), w("yesChange"))) return draw();
      const alone = !Object.keys(S.data).some(n => n !== name && S.data[n].fields.some(f => f.name === was)) && !taken_(was, name);
      const loops = all.flatMap(l => l.match(new RegExp(`for each (${NAME}) in ${name}(?![\\p{L}\\p{N}_])`, "u"))?.[1] ?? []);
      let inView = -1;
      const next = renamed(all, was, now, (l, k) => {
        if (k === j || (k > i && k < end)) return true;
        if (alone) return true;
        // The lines under a table of this list talk about its fields.
        if (inView >= 0 && k < endOf(all, inView) && /^(show|sort|search|highlight)$/.test(word(l))) return true;
        if (VIEWS.test(word(l)) && read(l).what.split(/\s/)[0] === name) { inView = k; return true; }
        return new RegExp(`(?<![\\p{L}\\p{N}_])${name}(?![\\p{L}\\p{N}_])`, "u").test(l) && depth(l) > 0;
      }, alone);
      change(alone ? next : next.map(l => [name, ...loops].reduce((l, o) => l.replace(new RegExp(`(?<![\\p{L}\\p{N}_])${o}\\.${was}(?![\\p{L}\\p{N}_])`, "gu"), `${o}.${now}`), l)), i);
    }
    return [heading("table", w("list"), ...outers(i)), group("content", field(w("name"), entry(nice(name), async v => {
      const now = asName(v), all = lines();
      if (!now || now === name) return draw();
      const same = Object.values(S.data).some(x => x.fields.some(f => f.name === name || f.name === now));
      if (S.data[now] || same || taken_(now)) return say(w("taken", nice(same ? name : now)), true), draw();
      if (used(name) && !await ask(w("rename"), w("yesChange"))) return draw();
      // Fields that found this list by its plural say it from now on.
      for (const [n, x] of Object.entries(S.data)) for (const f of x.fields) if (f.kind === "many" && f.target === name) {
        const at = all.findIndex(l => l.trimEnd() === `  list ${n}`), j = all.findIndex((l, k) => k > at && k < endOf(all, at) && l.trimEnd() === `    ${f.name}`);
        if (at >= 0 && j >= 0) all[j] = `    ${f.name}: many ${name}`;
      }
      change(renamed(all, name, now), i);
    }))), group("fieldsOf", ...rows, link(`+ ${w("newField")}`, () => {
      const now = lines(), own = n => d?.fields.some(f => f.name === n) || now.slice(i, end).some(l => l.trim().split(/[: ]/)[0] === n);
      let n = w("field_"), k = 2;
      while (own(n)) n = `${w("field_")}_${k++}`;
      // Fields come before what is calculated from them.
      let to = i + 1;
      for (let j = i + 1; j < end; j++) if (depth(now[j]) === 4 && now[j].trim() && !/^    ([\p{L}\p{N}_]+ = |allow )/u.test(now[j])) to = j + 1;
      now.splice(to, 0, `    ${n}`);
      change(now, i).then(() => { const f = [...tune.querySelectorAll(".step input.title")].find(x => x.value === nice(n)); f?.focus(); f?.select(); });
    }))];
  }
  /** Whether a name already means something in the app. */
  const taken_ = (n, list) => [...defined("temporary"), ...defined("total"), ...does()].some(x => x.name === n) || (n !== list && n in (S?.data ?? {}));
  const nameBox = (i, was) => field(w("name"), entry(nice(was), v => {
    const now = asName(v);
    if (!now || now === was) return draw();
    if (taken_(now)) return say(w("taken", nice(now)), true), draw();
    if (Object.values(S?.data ?? {}).some(d => d.fields.some(f => f.name === was || f.name === now))) return say(w("taken", nice(now)), true), draw();
    change(renamed(lines(), was, now), i);
  }));
  function totalSets(all, i) {
    const x = defined("total").find(x => x.line === i);
    return [heading("number", w("total"), ...outers(i)), x ? group("content", nameBox(i, x.name), ...calcBox(x.value, v => { const now = lines(); now[i] = `  total ${x.name} = ${v}`; change(now, i); }, i, false)) : byHand(i)];
  }
  function tempSets(all, i) {
    const x = defined("temporary").find(x => x.line === i);
    return [heading("field", w("temporary"), ...outers(i)), x ? group("content", nameBox(i, x.name), el("div", { class: "set tall" }, el("span", {}, w("starts")), valueBox(x.value, [], v => { const now = lines(); now[i] = `  temporary ${x.name} = ${v}`; change(now, i); }))) : byHand(i)];
  }
  function actionSets(all, i) {
    const x = does().find(a => a.line === i), kind = word(all[i]), end = endOf(all, i), time = all[i].match(/^  every (\d+) (second|minute|hour|day)s?$/);
    if (/^(formula|route)$/.test(kind) || !x) return [heading("code", w(kind === "route" ? "route" : "formula"), ...outers(i)), byHand(i)];
    const save = list => { const now = lines(); now.splice(i + 1, endOf(now, i) - i - 1, ...list.map(l => `    ${l}`)); change(now, i); };
    return [heading("button", w(kind), ...outers(i)), x.name && group("content", nameBox(i, x.name)),
      time && group("content", el("div", { class: "set" }, el("span", {}, w("eachTime")), el("input", { type: "number", min: 1, value: time[1], onchange: e => { const now = lines(); now[i] = `  every ${Math.max(1, Math.round(Number(e.target.value)) || 1)} ${time[2]}s`; change(now, i); } }),
        pickOne(["second", "minute", "hour", "day"].map(u => [u, w(`${u}s`)]), time[2], v => { const now = lines(); now[i] = `  every ${time[1]} ${v}s`; change(now, i); }))),
      group("does", stepsBox(all.slice(i + 1, end).map(l => l.slice(4)), i, save))];
  }

  // ---- the left side: what can be added, the screens, what is kept and what is done

  const make = el("aside", { id: "make", "aria-label": w("add") });
  let side = "add", wanted = "";
  const GROUPS = { basic: ["title", "subtitle", "text", "button", "image", "link", "markdown", "video", "audio", "code"], layout: ["section", "row", "column", "grid", "box", "popup", "divider", "space", "for", "if"], records: ["table", "cards", "board", "calendar", "form", "number", "chart"], fill: ["field", "long field", "checkbox", "choice", "upload"] };
  const tile = k => {
    const b = el("button", { type: "button", "data-part": k }, drawing(k), el("span", {}, w(k)));
    b.addEventListener("click", e => { if (!dragged || !e.detail) add(k); });
    b.addEventListener("pointerdown", e => { if (e.pointerType === "mouse" && !e.button) hold(e, { kind: k }); });
    return b;
  };
  /** A new thing in the block of what is kept or done. */
  function begin(kind) {
    const all = lines(), more = [];
    if (kind === "list" || kind === "total" || kind === "temporary") {
      let made;
      if (kind === "list") made = [`  list ${fresh(named("item", "item", "elemento"))}`, `    ${named("name", "nome", "nombre")}`];
      if (kind === "temporary") made = [`  temporary ${fresh(named("value", "valor", "valor"))} = ""`];
      if (kind === "total") { const d = records("", more); made = [`  total ${fresh(`total_${d.name}`)} = count(${d.name})`]; }
      for (const [k, b] of more) addBlock(all, b, k);
      addBlock(all, made, kind);
      return void change(all, all.indexOf(made[0]));
    }
    const head = { action: `  action ${fresh(named("new_action", "nova_acao", "nueva_accion"))}()`, start: "  start", every: "  every 5 minutes" }[kind], made = [head, `    show ${quoted(w("It works!"))}`];
    let b = block(all, "logic");
    if (b < 0) {
      const d = block(all, "design");
      if (d < 0) { while (all.length && !all.at(-1).trim()) all.pop(); all.push("", "logic", ...made); }
      else all.splice(d, 0, "logic", ...made, "");
    } else all.splice(endOf(all, b), 0, ...(endOf(all, b) > b + 1 ? [""] : []), ...made);
    change(all, all.lastIndexOf(head));
  }
  function left() {
    const all = lines(), kids = [];
    const row = (icon_, name, line, act, note) => el("button", { type: "button", class: "row", "aria-current": line === chosen ? "true" : null, onclick: act ?? (() => choose(line)) }, drawing(icon_), el("span", {}, name), note && el("small", {}, note));
    const part = (name, tip, ...rows) => el("section", {}, el("h3", {}, w(name)), tip && el("p", { class: "tip" }, w(tip)), ...rows.filter(Boolean));
    if (side === "add") {
      const find_ = fold(wanted.trim());
      kids.push(el("input", { type: "search", value: wanted, placeholder: w("findPart"), "aria-label": w("findPart"), oninput: e => { wanted = e.target.value; left(); } }));
      for (const [name, list] of Object.entries(GROUPS)) {
        const some = list.filter(k => fold(w(k)).includes(find_));
        if (some.length) kids.push(el("section", {}, el("h3", {}, w(name)), el("div", { class: "tiles" }, ...some.map(tile))));
      }
    } else if (side === "screens") {
      const now = screenHere(all), names_ = screenNames();
      kids.push(part("screens", "", ...screens(all).map(i => {
        const name = plain(all[i].match(new RegExp(TEXT))?.[0]) ?? "", n = names_.indexOf(name);
        const b = row("screen", name, i, async () => { if (n >= 0 && n !== screen) await goTo(n); choose(i); });
        b.classList.toggle("open", i === now);
        return b;
      }), link(`+ ${w("newScreen")}`, () => add("screen"))));
      if (now >= 0) {
        const inside = [];
        for (let j = now + 1; j < endOf(all, now); j++) {
          if (!all[j].trim() || partAt(all, j) !== j) continue;
          const p = read(all[j]), said_ = p.kind === "for" ? "" : said(p).map(plain).find(Boolean) ?? (/^(if|grid|space|divider)$/.test(p.kind) || /^["']/.test(p.what) ? "" : nice(p.what.split(/[ (]/)[0]));
          const b = row(p.kind, w(p.kind), j, null, said_);
          b.style.paddingLeft = `${10 + (depth(all[j]) - 4) * 7}px`;
          b.addEventListener("pointerdown", e => { if (e.pointerType === "mouse" && !e.button) hold(e, { line: j }); });
          inside.push(b);
        }
        kids.push(part("here", "", ...inside));
      }
    } else if (side === "data") {
      kids.push(part("lists", "listsTip", ...data().map(d => row("table", nice(d.name), all.findIndex(l => l.trimEnd() === `  list ${d.name}`), null, d.fields.map(f => nice(f.name)).join(", "))), link(`+ ${w("newList")}`, () => begin("list"))),
        part("totals", "totalsTip", ...defined("total").map(x => row("number", nice(x.name), x.line)), link(`+ ${w("newTotal")}`, () => begin("total"))),
        part("temps", "tempsTip", ...defined("temporary").map(x => row("field", nice(x.name), x.line)), link(`+ ${w("newTemp")}`, () => begin("temporary"))));
    } else {
      const list = does();
      kids.push(part("actions", "actionsTip", ...list.map(x => row(/formula|route/.test(x.kind) ? "code" : x.kind === "action" ? "button" : "calendar", x.name ? nice(x.name) : w(x.kind), x.line)),
        link(`+ ${w("newAction")}`, () => begin("action")), !list.some(x => x.kind === "start") && link(`+ ${w("start")}`, () => begin("start")), link(`+ ${w("newEvery")}`, () => begin("every"))));
    }
    const heads = el("div", { class: "sides", role: "group" }, ...["add", "screens", "data", "actions"].map(k => el("button", { type: "button", "aria-pressed": String(side === k), onclick: () => { side = k; make.scrollTop = 0; left(); } }, w(k))));
    keep(make, [heads, ...kids]);
  }

  // ---- choosing

  function choose(line) {
    chosen = line ?? -1;
    draw();
    mark();
    peek();
  }
  /** A window of the app is open while something in it is chosen. */
  let open_ = "", asked_ = "";
  async function peek() {
    const all = lines();
    let name = "";
    if (editing && chosen >= 0 && chosen < all.length && depth(all[chosen]) > 2) {
      let d = depth(all[chosen]) + 1;
      for (let j = chosen; j >= 0 && d > 2; j--) if (all[j].trim() && depth(all[j]) < d) {
        d = depth(all[j]);
        if (word(all[j]) === "popup") { name = said(read(all[j]))[0]; break; }
      }
    }
    const showing = !!main.querySelector("dialog.p-dialog");
    if (!REF.test(name) || name.includes(".")) name = "";
    if (name === open_ && (!name || showing)) return;
    // Once for each version of the code: a window inside something that isn't showing doesn't open.
    const key = `${name} ${text.value}`;
    if (name && key === asked_) return;
    asked_ = key;
    if (open_ && open_ !== name) { const was = open_; open_ = ""; await call("/api/peek", { name: was, on: false }); }
    // The app has to know the code that is here before it opens anything of it.
    if (name && (await send("/api/draft", { source: text.value })).problem === null) { open_ = name; await call("/api/peek", { name, on: true }); }
  }
  const over = el("div", { id: "over", "aria-hidden": "true" });
  const parts_ = line => [...document.querySelectorAll("#main *")].filter(e => e._line === line + 1);
  let frame = 0, drop = null, near = null;
  function outline(e, cls) {
    const r = e.getBoundingClientRect(), b = el("i", { class: cls, "data-name": w(word(lines()[e._line - 1])) });
    Object.assign(b.style, { left: `${r.left - 4}px`, top: `${r.top - 4}px`, width: `${r.width + 8}px`, height: `${r.height + 8}px` });
    return b;
  }
  function mark() {
    if (!editing) return;
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(() => {
      const m = main.getBoundingClientRect(), out = [];
      over.style.clipPath = m.width ? `inset(${m.top}px ${innerWidth - m.right}px ${innerHeight - m.bottom}px ${m.left}px)` : "inset(50%)";
      if (near && near._line !== chosen + 1) out.push(outline(near, "near"));
      if (chosen >= 0) {
        const found = parts_(chosen);
        if (arriving && found[0]) {
          arriving = false;
          found[0].scrollIntoView({ block: "nearest" });
        }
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
      over.replaceChildren(...out);
    });
  }
  let seen_ = null;
  function changed() {
    if (!editing) return;
    mark();
    // New data brings new settings to choose from.
    if (S === seen_) return;
    seen_ = S;
    draw();
    peek();
  }
  for (const end of ["animationend", "transitionend"]) main.addEventListener(end, mark);
  new MutationObserver(changed).observe(main, { childList: true, subtree: true, attributes: true, characterData: true });
  main.addEventListener("scroll", mark, { passive: true });
  new ResizeObserver(mark).observe(main);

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
    const all = lines(), x = under(e), shut_ = main.querySelector("dialog.p-dialog");
    // In a window that is open, what isn't over a part goes to the end of it.
    if (shut_ && !x && shut_._line && shut_.contains(document.elementFromPoint(e.clientX, e.clientY))) return { line: shut_._line - 1, how: "inside", box: shut_.getBoundingClientRect() };
    if (!x) {
      const s = screenHere(all), last = [...main.children].at(-1);
      const r = last?.getBoundingClientRect() ?? { left: m.left + 30, right: m.right - 30, bottom: m.top + 30, width: m.width - 60, top: m.top + 30 };
      return s < 0 ? null : { line: s, how: "inside", box: { left: r.left, top: r.bottom + 6, width: r.width, height: 34 } };
    }
    const r = x.getBoundingClientRect(), line = x._line - 1, k = word(all[line]);
    const flat = !!x.parentElement?.closest(".p-row, .p-grid, .numbers, .charts, .buttons") && x.parentElement.matches(".p-row, .p-grid, .numbers, .charts, .buttons");
    const share = flat ? (e.clientX - r.left) / r.width : (e.clientY - r.top) / r.height;
    if (HOLDS.test(k) && share > .2 && share < .8) return { line, how: "inside", box: r };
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
    if ($("ask").open || $("dialog").open) return;
    if (e.key === "Escape" && editing && (held || chosen >= 0)) return held ? letGo(false) : choose(-1);
    if ((e.ctrlKey || e.metaKey) && !e.altKey && /^[zy]$/i.test(e.key) && (e.target === text || (editing && !e.target.closest?.("textarea, input:not([type=checkbox])")))) { e.preventDefault(); return void history_(e.shiftKey || /y/i.test(e.key) ? "redo" : "undo"); }
    if (e.target.closest?.("input, textarea, select")) return;
    if (chosen >= 0 && editing && /^(Delete|Backspace)$/.test(e.key)) { e.preventDefault(); remove(); }
  });

  function step(from, to) {
    if (!from.length) return;
    to.push(text.value);
    editor.replace(last = from.pop());
    when = 0;
    choose(-1);
    arrows();
  }
  const history_ = how => how === "undo" ? step(past, ahead) : step(ahead, past);
  const arrows = () => { $("undo").disabled = !past.length; $("redo").disabled = !ahead.length; };
  text.addEventListener("input", () => { remember(true); });
  // The file was read again: that is where undoing stops.
  text.addEventListener("loaded", () => { last = text.value; past = []; ahead = []; arrows(); if (editing) choose(-1); });

  const how = el("div", { id: "how" }, small("undo", () => history_("undo"), { id: "undo", disabled: true }), small("redo", () => history_("redo"), { id: "redo", disabled: true }));
  if (window.web) {
    const modes = el("div", { class: "modes", role: "group" }, ...["code", "editor"].map(m => el("button", { type: "button", "data-mode": m, onclick: () => editor.see(m === "editor" ? m : innerWidth < 860 ? "code" : "app") }, w(m === "code" ? "codeTab" : "visualTab"))));
    how.append(modes);
    $("top").append(how);
  } else $("file-state").before(how);
  last = text.value || null;

  /** Goes in and out of the Editor. */
  window.visual = async on => {
    for (const b of how.querySelectorAll("[data-mode]")) b.setAttribute("aria-pressed", String((b.dataset.mode === "editor") === on));
    if (on === editing) return;
    editing = on;
    if (on) {
      $("body").append(make, tune);
      document.body.append(over);
      main.dataset.hint = w("drag");
      seen_ = S;
      choose(-1);
      return;
    }
    chosen = -1;
    near = null;
    over.replaceChildren();
    for (const e of [make, tune, over]) e.remove();
    await peek();
  };
  document.body.classList.add("visual");
  // The playground starts here with an empty app, and with its code when there is one to read.
  if (window.web) web.ready.then(() => editor.see(innerWidth < 860 || /[?&]example=/.test(location.search) || location.hash ? "app" : "editor"));
})();
