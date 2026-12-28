"""The code and the drawings of the page "Under the hood". The code is taken from the source of rio when
the site is made, so what the page shows is always what runs."""
import html
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
e = lambda t: html.escape(t, quote=False)

WORDS = {
    "rs": r"pub|fn|let|mut|const|static|struct|enum|trait|impl|for|in|if|else|match|return|while|loop|use|mod|as|self|Self|true|false|move|dyn|unsafe|extern|where|ref|break|continue",
    "js": r"function|const|let|if|else|for|of|return|new|while|typeof|undefined|true|false|null",
    "rio": r"app|data|screen|action|function|not|and|or|where|sort|today|days|yes|no|do|for|in|when",
    "sql": r"CREATE|TABLE|ALTER|ADD|COLUMN|INTEGER|PRIMARY|KEY|AUTOINCREMENT|PRAGMA|ON|OFF|MEMORY",
    "json": r"true|false|null", "http": r"POST|GET", "ebnf": r"$^", "ast": r"$^",
}
NOTE = {"rs": r"//[^\n]*", "js": r"//[^\n]*", "sql": r"--[^\n]*", "http": r"#[^\n]*", "ebnf": r"\(\*.*?\*\)"}


def color(code, kind):
    parts = [("c", NOTE.get(kind, r"$^")), ("s", r'b?"(?:[^"\\]|\\.)*"|b?\'(?:[^\'\\\n]|\\.)\'' if kind != "sql" else r"'[^']*'"), ("k", rf"\b(?:{WORDS[kind]})\b"),
             ("n", r"\b\d[\w.]*\b"), ("t", r"\b[A-Z]\w*\b"), ("f", r"\b[a-z_]\w*(?=!?\()")]
    rule = re.compile("|".join(f"(?P<{n}>{p})" for n, p in parts))
    out, at = "", 0
    for m in rule.finditer(code):
        out += e(code[at:m.start()]) + f'<span class="c-{m.lastgroup}">{e(m[0])}</span>'
        at = m.end()
    return out + e(code[at:])


def box(title, body, side=""):
    return f"<figure><figcaption><span>{title}</span>{side}</figcaption>{body}</figure>"


def code(title, text, kind, side=""):
    return box(title, f"<pre>{color(text.strip(chr(10)), kind)}</pre>", side)


def source(file, start, repo):
    """A piece of the source: from the line that starts this way to where it closes."""
    lines = (ROOT / file).read_text(encoding="utf-8").split("\n")
    at = [i for i, l in enumerate(lines) if l.strip().startswith(start)]
    assert len(at) == 1, f"{file}: {len(at)} places start with {start}"
    first, deep = at[0], len(lines[at[0]]) - len(lines[at[0]].lstrip())
    last = first
    if not lines[first].rstrip().endswith(";"):
        last = next(i for i in range(first + 1, len(lines)) if lines[i].startswith(" " * deep + "}"))
    piece = "\n".join(l[deep:] for l in lines[first:last + 1])
    return code(file, piece, file.rsplit(".", 1)[1], f'<a href="{repo}/blob/main/{file}">GitHub</a>')


# ---------------------------------------------------------------- drawings

def node(x, y, w, text, under="", cls=""):
    h = 48 if under else 34
    more = f'<text class="dim" x="{x}" y="{y + 37}">{e(under)}</text>' if under else ""
    return f'<g class="{cls}"><rect x="{x - w / 2}" y="{y}" width="{w}" height="{h}" rx="8"/><text x="{x}" y="{y + 22 - (2 if under else 0)}">{e(text)}</text>{more}</g>'


def curve(x, y, x2, y2):
    return f'<path d="M{x} {y}C{x} {(y + y2) / 2} {x2} {(y + y2) / 2} {x2} {y2}"/>'


def arrow(x, y, x2, y2):
    return f'<path d="M{x} {y}L{x2} {y2}" marker-end="url(#tip)"/>'


def svg(w, h, body):
    tip = '<defs><marker id="tip" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M1 1L9 5L1 9" stroke-width="2"/></marker></defs>'
    return f'<div class="draw"><svg viewBox="0 0 {w} {h}" aria-hidden="true">{tip}{body}</svg></div>'


def map_():
    d = '<rect class="zone" x="150" y="8" width="400" height="236" rx="12"/><text class="dim left" x="166" y="30">engine</text>'
    d += '<rect class="zone" x="150" y="272" width="400" height="92" rx="12"/><text class="dim left" x="166" y="294">session.rs: impl Host</text>'
    d += node(66, 60, 104, "app.rio", "", "hot") + node(226, 52, 116, "syntax.rs", "tokens, tree") + node(396, 52, 116, "lang.rs", "names, kinds")
    d += node(396, 166, 116, "run.rs", "eval") + node(226, 166, 116, "screen.rs", "JSON") + node(66, 166, 104, "WebView", "parts.js", "blue")
    d += arrow(118, 77, 166, 77) + arrow(284, 77, 336, 77) + arrow(396, 100, 396, 164) + arrow(338, 190, 286, 190) + arrow(168, 190, 120, 190)
    d += '<path d="M66 214C66 262 330 262 372 216" marker-end="url(#tip)"/><text class="dim" x="40" y="236">act: 4</text>'
    for i, (n, u) in enumerate([("store.rs", "SQLCipher"), ("vault.rs", "keys"), ("wire.rs", "HTTPS"), ("api.rs", "routes")]):
        d += node(208 + i * 95, 304, 86, n, u)
    d += '<path d="M430 216L430 302" marker-start="url(#tip)" marker-end="url(#tip)"/>'
    return box("src/", svg(560, 372, d))


def tree():
    d = curve(300, 38, 150, 62) + curve(300, 38, 400, 62) + curve(150, 96, 140, 120) + curve(400, 96, 330, 120) + curve(400, 96, 480, 120) + curve(480, 154, 420, 178) + curve(480, 154, 540, 178)
    d += node(300, 4, 70, "And", "", "hot") + node(150, 62, 70, "Not") + node(400, 62, 60, "Lt") + node(140, 120, 160, "Field(task, done)") + node(330, 120, 190, "Field(task, due_date)")
    d += node(480, 120, 60, "Sub") + node(420, 178, 74, "Today") + node(540, 178, 90, "Days(2)")
    return box("Expr", svg(600, 216, d))


TOKENS = [("Word", "late"), ("Sym", "="), ("Word", "not"), ("Word", "done"), ("Word", "and"), ("Word", "due_date"), ("Sym", "<"), ("Word", "today"), ("Sym", "-"), ("Num", "2"), ("Word", "days")]


def tokens():
    return box("late = not done and due_date < today - 2 days".replace("<", "&lt;"), '<div class="tokens">' + "".join(f"<span>{e(t)}<small>{k}</small></span>" for k, t in TOKENS) + "</div>")


def lock():
    d = node(76, 20, 132, "random", "32 bytes", "hot") + node(250, 20, 132, "Argon2id", "+ XChaCha20") + node(424, 20, 132, "DPAPI", "computer, user") + node(560, 20, 88, "id.key", "", "blue")
    d += arrow(142, 44, 182, 44) + arrow(316, 44, 356, 44) + '<path d="M490 38L514 38" marker-end="url(#tip)"/>'
    d += node(76, 128, 132, "SQLCipher", "AES-256") + arrow(76, 68, 76, 126) + node(250, 128, 132, "id.db", "", "blue") + arrow(142, 146, 182, 146)
    d += node(424, 128, 132, "seal_about", "SHA-256") + arrow(424, 126, 424, 70)
    d += '<text class="dim" x="250" y="88">password?</text>'
    return box("vault.rs", svg(612, 186, d))


def row(title, parts):
    return box(title, '<div class="bytes">' + "".join(f'<div class="{c}" style="--w:{w}">{e(a)}<small>{e(b)}</small></div>' for a, b, w, c in parts) + "</div>")


GRAMMAR = """
expr     = "if" expr "then" expr [ "else" expr ] | or
or       = and { "or" and }
and      = not { "and" not }
not      = [ "not" ] compare
compare  = add [ ( "<" | ">" | "<=" | ">=" | "is" [ "not" ] ) add
               | "in" ( "(" add { "," add } ")" | add ) ]
add      = mul { ( "+" | "-" ) mul }
mul      = postfix { ( "*" | "/" | "%" ) postfix }
postfix  = atom { "." name | "[" full "]" }
full     = expr [ "where" expr ] [ "sort" name [ "down" ] ] [ "limit" add ]
"""

BEFORE = '''
memory
  list project
    name
    tasks

  list task
    title
    done: yes or no
'''
TABLES = '''
CREATE TABLE "project" (id INTEGER PRIMARY KEY AUTOINCREMENT, "name")
CREATE TABLE "task" (id INTEGER PRIMARY KEY AUTOINCREMENT, "title", "done", "_project")

-- due_date appears in the code: a backup, and then
ALTER TABLE "task" ADD COLUMN "due_date"
'''
BUTTON = '''
for each t in task where not done
  row
    text: t.title
    button: "Done" do finish(t)
'''
NODES = '''
{ "t": "layout", "kind": "row", "line": 12, "kids": [
  { "t": "text", "text": "Call the bank", "line": 13, "act": null },
  { "t": "button", "text": "Done", "line": 14, "act": 4 }
] }
'''
WIRE = '''
POST /api/use          # rio://, inside the window
X-Screen: 0
X-Seen: 5

{ "act": 4 }

# the answer: what changed, and the screen again
{ "changes": 6, "screen": { "nodes": [ … ] }, "records": { … } }
'''
CALL = '''
const [at, size] = give(bytes(JSON.stringify({ ...head, path }) + "\\n"), body);
const got = BigInt.asUintN(64, rio.ask(at, size));
const to = Number(got >> 32n), n = Number(got & 0xffffffffn);
const all = new Uint8Array(rio.memory.buffer, to, n).slice();
rio.done(to, n);
'''


LINE = "late = not done and due_date < today - 2 days"
MEMORY = '''
Calc {
    name: "late",
    expr: Bin(And,
        Not(Field("task", "done")),
        Bin(Lt,
            Field("task", "due_date"),
            Bin(Sub, Today, Days(Num(2.0))))),
}
'''


def modules():
    """Which files of the engine are the same ones of the program, read from the code itself."""
    text = (ROOT / "site/engine/src/lib.rs").read_text(encoding="utf-8")
    same = re.findall(r'#\[path = "[./]+/src/(\w+\.rs)"\]', text)
    other = [f"{m}.rs" for m in re.findall(r"^mod (\w+);", re.sub(r"#\[path.*?\]\nmod \w+;", "", text), re.M)]
    line = lambda list_, cls: "".join(f'<span class="{cls}">{m}</span>' for m in list_)
    return box("src/ = site/engine/", f'<div class="tokens">{line(same, "")}</div>') + box("site/engine/src/", f'<div class="tokens">{line(other, "")}</div>')


def show(what, args, repo):
    if what == "source":
        file, start = args.split(" ", 1)
        return source(file, start, repo)
    return {
        "line": lambda: code("app.rio", LINE, "rio"), "memory": lambda: code("lang.rs", MEMORY, "rs"),
        "map": map_, "tokens": tokens, "tree": tree, "lock": lock, "modules": modules,
        "grammar": lambda: code("EBNF", GRAMMAR, "ebnf"),
        "tables": lambda: code("app.rio", BEFORE, "rio") + code("SQLite", TABLES, "sql"),
        "wire": lambda: code("app.rio", BUTTON, "rio") + code("screen.rs → parts.js", NODES, "json") + code("parts.js → run.rs", WIRE, "http"),
        "call": lambda: code("site/web.js", CALL, "js"),
        "copy": lambda: row("copy", [("NYXCOPY1", "8", 1, "hot"), ("cost", "12", 1, ""), ("salt", "16", 1, ""), ("nonce", "24", 1, ""), ("SQLite + tag", "XChaCha20-Poly1305", 3, "blue")]),
        "exe": lambda: row("My App.exe", [("rio.exe", "MZ …", 5, "blue"), ("app", "JSON", 2, ""), ("size", "8", 1, ""), ("RIO-APP2", "8", 1, "hot")]),
        "image": lambda: row("My App.AppImage", [("rio-linux", "ELF, AI\\x02 @ 8", 4, "blue"), ("SquashFS", "icon, .desktop", 2, ""), ("app", "JSON", 2, ""), ("size", "8", 1, ""), ("RIO-APP2", "8", 1, "hot")]),
    }[what]()
