#!/usr/bin/env python3
"""Makes the website: python3 site/build.py <rio_web.wasm> <folder>

The docs come from docs/, llms-full.txt from LANGUAGE.md, the examples from examples/, and the playground is the page of
rio itself with the engine in WebAssembly, so the site never says something the program doesn't do.
"""
import subprocess
import base64, datetime, hashlib, html, json, re, shutil, sys, unicodedata
from pathlib import Path

sys.dont_write_bytecode = True
import bake
import art
import hood as under
import course
from content import COMPONENTS, DEMO, EXAMPLES, LIMITED
from glossary import glossary

HERE = Path(__file__).parent
ROOT = HERE.parent
WASM, OUT = Path(sys.argv[1]), Path(sys.argv[2])
HOME = "https://riolang.org/"
REPO = "https://github.com/gustavocoimbradev/rio"
SETUP = REPO + "/releases/latest/download/rio.exe"
LINUX = REPO + "/releases/latest/download/rio-linux"
COMMAND = "irm https://raw.githubusercontent.com/gustavocoimbradev/rio/main/install.ps1 | iex"
COMMAND_LINUX = "curl -fsSL https://raw.githubusercontent.com/gustavocoimbradev/rio/main/install.sh | sh"
VERSION = re.search(r'^version = "(.+)"', (ROOT / "Cargo.toml").read_text(), re.M)[1]
# The versions before keep their documentation, in docs/<version>/, as it was. The newest first. Up to 0.3 it was only in English,
# and 0.1 had only its README.
# 10 for "0.10": versions compared as text put it before 0.5.
number = lambda v: int(v.split(".")[1])
OLD = ["0.10", "0.9", "0.8", "0.7", "0.6", "0.5", "0.4", "0.3", "0.2", "0.1"]
# Every version that can still be downloaded: when it came out, and its files for Windows and for Linux.
RELEASES = [("0.10.1", "2026-12-28", "rio.exe", "rio-linux"), ("0.10.0", "2026-12-28", "rio.exe", "rio-linux"), ("0.9.0", "2026-12-28", "rio.exe", "rio-linux"), ("0.8.0", "2026-12-28", "rio.exe", "rio-linux"), ("0.7.0", "2026-12-28", "rio.exe", "rio-linux"), ("0.6.0", "2026-12-28", "rio.exe", "rio-linux"),
            ("0.5.2", "2026-12-27", "rio.exe", ""), ("0.5.1", "2026-12-27", "rio.exe", ""), ("0.5.0", "2026-12-27", "rio.exe", ""), ("0.4.0", "2026-12-27", "nyx.exe", ""),
            ("0.3.5", "2026-12-27", "nyx.exe", ""), ("0.3.4", "2026-12-27", "nyx.exe", ""), ("0.3.3", "2026-12-27", "nyx.exe", ""), ("0.3.2", "2026-12-27", "nyx.exe", ""), ("0.3.1", "2026-12-27", "nyx.exe", ""),
            ("0.3.0", "2026-12-27", "nyx.exe", ""), ("0.2.0", "2026-12-27", "nyx.exe", ""), ("0.1.0", "2026-12-27", "nyx.exe", "")]
file_of = lambda version, name: f"{REPO}/releases/download/v{version}/{name}"
# The last one of each, like 0.5.2 for 0.5.
# What each one brought, in a few words.
NEWS = {"0.10": "Four blocks: what the app keeps, shows, does and looks like", "0.9": "Data online with one line, with Firebase", "0.8": "Apps for Linux in one file that opens on any distribution", "0.7": "Sites with more than one page",
        "0.6": "Apps exported for Linux and for the web", "0.5": "The name changes from Nyx to rio", "0.4": "A new look, accounts and permissions, in three languages",
        "0.3": "Start screen, live editor and assistant", "0.2": "Logic, any layout, pictures and services", "0.1": "The first version, a prototype for Windows"}
LAST = {v: next(x for x in RELEASES if x[0].startswith(v + ".")) for v in OLD}
TODAY = datetime.date.today().isoformat()
INDEXNOW = "5d0c1a7e93b24f6f8a417be2c96d30ff"
# The menu at the end of every page. home.rio has the same one.
FOOT = [
    ("Learn", [("Course", "course/"), ("Tutorials", "tutorials/"), ("Documentation", "docs/"), ("Glossary", "glossary/"), ("Playground", "playground/"), ("Under the hood", "under-the-hood/")]),
    ("Documentation", [("Lists", "docs/data/"), ("Calculations", "docs/calculations/"), ("Logic", "docs/logic/"), ("Screens", "docs/screens/"), ("Styling", "docs/styling/"), ("Online services", "docs/services/"), ("Sign in and permissions", "docs/accounts/"), ("Firebase", "docs/firebase/"), ("API and timers", "docs/api/")]),
    ("Components", [("Table", "components/table/"), ("Board", "components/board/"), ("Calendar", "components/calendar/"), ("Chart", "components/chart/"), ("Form", "components/form/"), ("Field", "components/field/"), ("Popup", "components/popup/"), ("Grid", "components/grid/"), ("All components", "components/")]),
    ("Examples", [("Sales CRM", "examples/crm/"), ("Personal budget", "examples/money/"), ("Habit tracker", "examples/habits/"), ("Kanban board", "examples/kanban/"), ("Invoice tracker", "examples/invoices/"), ("Appointment book", "examples/appointments/"), ("Inventory control", "examples/inventory/"), ("Product launch page", "examples/launch/"), ("All examples", "examples/")]),
    ("Get rio", [("Download now", "download/"), ("Versions", "download/#before"), ("Source code", REPO), ("License", REPO + "/blob/main/LICENSE"), ("Report a problem", REPO + "/issues")]),
]
e = html.escape
pages = []

# The site is made once for each language: its folder, its name, and how pages and social networks call it.
TONGUES = [("", "English", "en", "en_US"), ("pt/", "Português", "pt-BR", "pt_BR"), ("es/", "Español", "es", "es_ES")]
WORDS = json.loads((HERE / "words.json").read_text(encoding="utf-8"))
tongue = 0
missing = []


def t(text, *values):
    """A text in the language of the page being made, with what goes in each {}."""
    if tongue:
        if text not in WORDS:
            missing.append(text)
        else:
            text = WORDS[text][tongue - 1]
    for v in values:
        text = text.replace("{}", str(v), 1)
    return text


def at(path=""):
    """The whole address of a page, in the language being made."""
    return HOME + TONGUES[tongue][0] + path


def fresh(name):
    """A file of the site with what is in it in the address, so a browser never uses an old one with a new page."""
    file = next(f for f in (HERE / name, ROOT / "src/ui" / name) if f.is_file())
    return f"{name}?{hashlib.sha256(file.read_bytes()).hexdigest()[:8]}"


def write(path, text):
    to = OUT / path
    to.parent.mkdir(parents=True, exist_ok=True)
    to.write_text(text, encoding="utf-8")


def page(path, title, about, body, kind="website", data=(), trail=(), cls="", scripts=(), index=True, old=False):
    """One page. `path` is its folder, like "docs/data/", and "" is the home."""
    folder, _, code, country = TONGUES[tongue]
    root = "../" * (folder + path).count("/") if index else "/"
    up = "../" * path.count("/") if index else "/"
    here = at(path)
    others = "".join(f'<link rel="alternate" hreflang="{c}" href="{HOME}{f}{path}">\n' for f, _, c, _ in [*TONGUES, ("", "", "x-default", "")]) if index else ""
    assert len(about) <= 170, (path, len(about))
    graph = list(data)
    if trail:
        steps = [("rio", ""), *trail]
        graph.append({"@type": "BreadcrumbList", "itemListElement": [
            {"@type": "ListItem", "position": i + 1, "name": n, "item": at(p)} for i, (n, p) in enumerate(steps)]})
    ld = json.dumps({"@context": "https://schema.org", "@graph": graph}, ensure_ascii=False).replace("<", "\\u003c")
    nav = [(t("Course"), "course/"), (t("Tutorials"), "tutorials/"), (t("Documentation"), "docs/"), (t("Components"), "components/"), (t("Examples"), "examples/"), ("Playground", "playground/"), (t("Under the hood"), "under-the-hood/")]
    say = json.dumps({k: t(k) for k in ["Copy", "Copied", "Could not copy", "Open in the playground", "Your system", "Leave what you changed and start from another app?"]}, ensure_ascii=False)
    choices = "".join(f'<option value="{root}{f}{path if index else ""}" lang="{c}"{" selected" if i == tongue else ""}>{n}</option>' for i, (f, n, c, _) in enumerate(TONGUES))
    tongues = "".join(f'<a href="{root}{f}{path if index else ""}" hreflang="{c}" lang="{c}"{" aria-current=true" if i == tongue else ""}>{n}</a>' for i, (f, n, c, _) in enumerate(TONGUES))
    links = "".join(f'<a href="{up}{p}"{" aria-current=page" if path.startswith(p) else ""}>{n}</a>' for n, p in nav)
    menu = "".join(f'<nav aria-label="{t(n)}"><b>{t(n)}</b>' + "".join(
        f'<a href="{to if to.startswith("https:") else up + to}">{t(x)}</a>' for x, to in items) + "</nav>" for n, items in FOOT)
    robots = "index, follow, max-image-preview:large, max-snippet:-1" if index and not old else "noindex"
    write((folder + path if index else "") + ("index.html" if index else "404.html"), f'''<!doctype html>
<html lang="{code}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{e(title)}</title>
<meta name="description" content="{e(about)}">
<meta name="robots" content="{robots}">
<link rel="canonical" href="{here}">
{others}<meta property="og:type" content="{kind}">
<meta property="og:site_name" content="rio lang">
<meta property="og:locale" content="{country}">
<meta property="og:title" content="{e(title)}">
<meta property="og:description" content="{e(about)}">
<meta property="og:url" content="{here}">
<meta property="og:image" content="{HOME}social.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="rio. Made for vibe coders.">
<meta name="twitter:card" content="summary_large_image">
<meta name="theme-color" content="#3a3f86">
<link rel="icon" href="{root}icon.svg" type="image/svg+xml">
<link rel="icon" href="{root}favicon.ico" sizes="32x32">
<link rel="apple-touch-icon" href="{root}touch.png">
<link rel="alternate" type="text/plain" href="{root}llms.txt" title="rio for AI assistants">
<link rel="stylesheet" href="{root}{fresh("site.css")}">
<script src="{root}{fresh("theme.js")}"></script>
<script type="application/ld+json">{ld}</script>
</head>
<body class="{cls}" data-up="{up}" data-root="{root}" data-say="{e(say)}">
<a class="skip" href="#main">{t("Skip to the content")}</a>
<header class="top"><div class="wide">
  <a class="brand" href="{up or './'}"><img src="{root}icon.svg" width="40" height="40" alt="rio"></a>
  <nav aria-label="{t("Site")}">{links}</nav>
  <button id="look" type="button" aria-label="{t("Light or dark")}"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zm0 2v14a7 7 0 0 1 0-14z"/></svg></button>
  <select id="tongue" aria-label="{t("Language")}">{choices}</select>
  <a class="hub" href="{REPO}">GitHub</a>
  <a class="get" href="{up}download/"{" aria-current=page" if path == "download/" else ""}>{t("Download now")}</a>
</div></header>
<main id="main">
{body.replace("%UP%", up).replace("%ROOT%", root)}
</main>
<div class="skyline" aria-hidden="true"></div>
<footer><div class="wide">{menu}</div><div class="wide end">
  <p>{t("This site was made with")} <a href="{up or './'}"><img src="{root}icon.svg" width="30" height="30" alt="rio"></a></p>
  <nav aria-label="{t("Language")}">{tongues}</nav>
</div></footer>
<script src="{root}{fresh("paint.js")}"></script>
<script src="{root}{fresh("site.js")}"></script>{"".join(f'<script src="{root}{fresh(s)}"></script>' for s in scripts)}
</body>
</html>
''')
    if index and not old:
        pages.append((tongue, path))


# ---------------------------------------------------------------- texts

def inline(text, link):
    keep = []

    def code(m):
        keep.append(f"<code>{e(m[1])}</code>")
        return f"\0{len(keep) - 1}\0"
    text = e(re.sub(r"`([^`]+)`", code, text), quote=False)
    text = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", lambda m: f'<a href="{link(m[2])}">{m[1]}</a>', text)
    text = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", text)
    text = re.sub(r"(?<![\"=>])https://github\.com/gustavocoimbradev/rio(?![/\w])", f'<a href="{REPO}">{REPO[8:]}</a>', text)
    return re.sub(r"\0(\d+)\0", lambda m: keep[int(m[1])], text)


def slug(text):
    text = "".join(c for c in unicodedata.normalize("NFD", text) if not unicodedata.combining(c))
    return re.sub(r"[^a-z0-9]+", "-", re.sub(r"<[^>]+>|&\w+;", "", text).lower()).strip("-")


def block(code, runs):
    """A piece of code. An app that is complete can be opened in the playground."""
    run = ' data-run' if runs else ""
    return f'<div class="code"{run}><pre><code>{e(code, quote=False)}</code></pre></div>'


def markdown(text, link):
    out, lines, i = [], text.strip("\n").split("\n"), 0
    while i < len(lines):
        l = lines[i]
        if l.startswith("```"):
            kind, i, code = l[3:], i + 1, []
            while not lines[i].startswith("```"):
                code.append(lines[i])
                i += 1
            code = "\n".join(code)
            out.append(block(code, kind == "text" and code.startswith('app "') and "\ndisplay\n" in code))
        elif m := re.match(r"(#+) (.+)", l):
            t = inline(m[2], link)
            out.append(f'<h{len(m[1])} id="{slug(t)}">{t}</h{len(m[1])}>')
        elif l.startswith("|"):
            rows = []
            while i < len(lines) and lines[i].startswith("|"):
                rows.append([inline(c.strip(), link) for c in re.split(r"(?<!\\)\|", lines[i])[1:-1]])
                i += 1
            head = "".join(f"<th>{c}</th>" for c in rows[0]) if any(rows[0]) else ""
            body = "".join("<tr>" + "".join(f"<td>{c}</td>" for c in r) + "</tr>" for r in rows[2:])
            out.append(f'<div class="table"><table>{"<thead><tr>" + head + "</tr></thead>" if head else ""}<tbody>{body}</tbody></table></div>')
            continue
        elif m := re.match(r"(- |1\. )", l):
            items, kind, point = [], "ul" if m[1] == "- " else "ol", r"- " if m[1] == "- " else r"\d+\. "
            while i < len(lines) and re.match(point, lines[i]):
                items.append(f"<li>{inline(re.sub('^' + point, '', lines[i]), link)}</li>")
                i += 1
            out.append(f"<{kind}>" + "".join(items) + f"</{kind}>")
            continue
        elif m := re.fullmatch(r"!\[(.*)\]\((.+)\)", l):
            out.append(f'<p><img src="{m[2]}" alt="{e(m[1])}" loading="lazy" style="max-width: 100%; border-radius: 9px"></p>')
        elif l.startswith("> "):
            out.append(f"<blockquote>{inline(l[2:], link)}</blockquote>")
        elif l.strip():
            out.append(f"<p>{inline(l, link)}</p>")
        i += 1
    return "\n".join(out)


def sample(text):
    """The sample records of an example, as the engine takes them."""
    fields, top, last = {}, [], None
    for l in text.strip("\n").split("\n"):
        if not l.strip():
            continue
        if m := re.match(r"(\w+) = (.+)", l):
            fields[m[1]] = [f.strip() for f in m[2].split("|")]
            continue
        m = re.match(r"( *)(\w+): ?(.*)", l)
        values = [v.strip() for v in m[3].split("|")]
        assert len(values) == len(fields[m[2]]), l
        r = {"data": m[2], "values": {k: v for k, v in zip(fields[m[2]], values) if v}}
        if m[1]:
            last.setdefault("under", []).append(r)
        else:
            top.append(r)
            last = r
    return top


def frame(query, title, least=None, cls="", language="en"):
    fit = f' data-fit="{least}" style="height:{least}px"' if least else ""
    return f'<iframe class="live {cls}" title="{e(title)}" data-language="{language}" data-src="%ROOT%app/?{query}"{fit}></iframe>'


# ---------------------------------------------------------------- the playground: the page of rio itself

def app():
    ui, to = ROOT / "src/ui", OUT / "app"
    to.mkdir(parents=True)

    def take(name, *changes):
        text = (ui / name).read_text(encoding="utf-8")
        for a, b, n in changes:
            assert text.count(a) == n, f"{name} changed: {a}"
            text = text.replace(a, b)
        write(f"app/{name}", text)
    for name in ["theme.js", "motion.js", "paint.js", "app.css", "visual.js", "visual.css"]:
        take(name)
    write("app/words.js", '"use strict";\nconst MEANINGS = ' + (ui / "words.json").read_text(encoding="utf-8") + ";\n" + (ui / "words.js").read_text(encoding="utf-8"))
    take("hub.js", ('"/icon.svg"', '"icon.svg"', 1))
    take("editor.js", ("if (!native && dirty()) e.preventDefault();", "", 1))
    take("app.js", ('"/icon.svg"', '"icon.svg"', 2), ("? `/file/${encodeURIComponent(v.slice(FILE.length))}`", "? web.place(`/file/${encodeURIComponent(v.slice(FILE.length))}`)", 1),
         ("S.permission?.answer === null && !wondered", "S.permission?.answer === null && !wondered && !web.quiet", 1))
    take("parts.js", ("media(n) {\n", "media(n) {\n    n = { ...n, src: web.place(n.src) };\n", 1),
         ('url("/asset/${name}")', 'url("${web.place(`/asset/${name}`)}")', 1), ('url("/asset/${value.asset}")', 'url("${web.place(`/asset/${value.asset}`)}")', 1))
    policy = ("default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self' https:; img-src 'self' data: blob: https:; "
              "media-src blob: https:; object-src 'none'; frame-src 'none'; base-uri 'none'; form-action 'none'")
    text = (ui / "index.html").read_text(encoding="utf-8")
    text, n = re.subn(r'(<meta http-equiv="Content-Security-Policy" content=")[^"]+', lambda m: m[1] + policy, text)
    assert n == 1
    text = text.replace('<script src="/assistant.js"></script>\n', "").replace("<title>", '<meta name="robots" content="noindex">\n<title>')
    text = text.replace('<script src="/motion.js">', '<script src="/demo.js"></script>\n<script src="/web.js"></script>\n<script src="/motion.js">')
    text = text.replace('<link rel="stylesheet" href="/app.css">', '<link rel="stylesheet" href="/app.css">\n<link rel="stylesheet" href="/web.css">')
    assert "visual.js" in text and "visual.css" in text
    write("app/index.html", re.sub(r'(src|href)="/', r'\1="./', text))
    shutil.copytree(HERE / "media", to / "media")
    for f in ["web.js", "web.css", "demo.js"]:
        shutil.copy(HERE / f, to / f)
    shutil.copy(ROOT / "assets/rio.svg", to / "icon.svg")
    shutil.copy(WASM, to / "rio.wasm")
    import base64
    write("check.mjs", (HERE / "check.js").read_text(encoding="utf-8").replace('ENGINE = ""', f'ENGINE = "{base64.b64encode(WASM.read_bytes()).decode()}"'))
    one_page()


def small(text, kind):
    """The same code with everything that only people need taken out."""
    done = subprocess.run(["npx", "--yes", "esbuild@0.28.2", "--minify", f"--loader={kind}", *(["--format=iife"] if kind == "js" else [])], input=text, capture_output=True, text=True)
    assert done.returncode == 0, done.stderr
    return done.stdout.strip()


def one_page():
    """rio in a single file, where an app is put to go on the web."""
    here = OUT / "app"
    text = (here / "index.html").read_text(encoding="utf-8").replace('<script src="./visual.js"></script>', "").replace('<link rel="stylesheet" href="./visual.css">', "").replace('<script src="./demo.js"></script>', "")
    text = re.sub(r"<!--.*?-->", "", text, flags=re.S)
    styles, scripts = [re.findall(p, text) for p in (r'<link rel="stylesheet" href="\./([^"]+)">', r'<script src="\./([^"]+)"></script>')]
    assert len(styles) == 2 and len(scripts) == 9, (styles, scripts)
    text = re.sub(r'<link rel="(stylesheet|icon)"[^>]*>|<script src=[^>]*></script>|<meta name="(robots|google)"[^>]*>|<title>.*?</title>', "", text)
    text = re.sub(r'(<meta http-equiv="Content-Security-Policy" content=")[^"]+', r"""\1default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'unsafe-inline'; connect-src https: http://localhost:* http://127.0.0.1:*; img-src data: blob: https:; media-src data: blob: https:; font-src data: https:; frame-src https:; base-uri 'none'; form-action 'none'""", text)
    text, n = re.subn(r'<header id="top">.*?</header>', '<header id="top" hidden><div id="menus"></div><div id="name"></div><div id="window"></div></header>', text, flags=re.S)
    text, m = re.subn(r'<html[^>]*>', '<html lang="%LANGUAGE%">', text)
    assert n == m == 1 and text.count('<main id="main"></main>') == text.count("</head>") == text.count("</body>") == 1
    text = re.sub(r">\s+<", "><", text)
    css = small("\n".join((here / f).read_text(encoding="utf-8") for f in styles), "css")
    js = small("\n".join((here / f).read_text(encoding="utf-8").replace('"use strict";', "", 1) for f in scripts), "js")
    assert "</script" not in js and "</style" not in css
    import zlib
    pack = zlib.compressobj(9, zlib.DEFLATED, -15)
    engine = base64.b64encode(pack.compress(WASM.read_bytes()) + pack.flush()).decode()
    text = text.replace("</head>", "%HEAD%<style>" + css + "</style></head>").replace('<main id="main"></main>', '<main id="main">%BODY%</main>')
    text = text.replace("</body>", f'<script type="application/json" id="rio-app">%APP%</script><script type="text/plain" id="rio-engine">{engine}</script><script>{js}</script></body>')
    write("app/page.html", text.strip())
    # The program carries it too.
    (ROOT / "target/web").mkdir(parents=True, exist_ok=True)
    (ROOT / "target/web/page.html").write_text(text.strip(), encoding="utf-8")


def apps(name, source, seed):
    demo = {"demo": DEMO[name]} if name in DEMO else {}
    write(f"app/apps/{name}.json", json.dumps({"source": source, "seed": sample(seed), **demo}, ensure_ascii=False))


# ---------------------------------------------------------------- docs

def chapters(old=""):
    """The docs in the language being made: groups of (address, name, title, the page as Markdown). They are for people, in few words.
    Everything there is to know is in LANGUAGE.md, which the AIs read. With `old`, the ones of that version. In a translation each @code is the piece of code of the English."""
    pieces = re.compile(r"^```.*?^```$|^@code$", re.S | re.M)
    folder = HERE / "docs" / old
    text = (folder / "en.md").read_text(encoding="utf-8")
    translated = folder / f"{TONGUES[tongue][2][:2]}.md"
    if tongue and (translated.is_file() or not old):
        codes, text = pieces.findall(text), translated.read_text(encoding="utf-8")
        assert len(codes) == len(pieces.findall(text)), "a piece of code is missing in a translation of the docs"
        codes = iter(codes)
        text = pieces.sub(lambda m: (c := next(codes)) if m[0] == "@code" else (next(codes), m[0])[1], text)
    if old:
        version, _, windows, on_linux = LAST[old]
        setup, linux = file_of(version, windows), file_of(version, on_linux)
        for name, value in {"SETUP": setup, "COMMAND": f"irm {setup} -OutFile {windows}; .\\{windows}", "COMMAND_LINUX": f"curl -fLo rio-linux {linux} && chmod +x rio-linux && ./rio-linux",
                            "HOME}llms-full.txt": f"https://raw.githubusercontent.com/{REPO.split('/', 3)[3]}/v{version}/LANGUAGE.md"}.items():
            text = text.replace("{" + name + ("" if name.endswith("txt") else "}"), value)
    for name, value in {"SETUP": SETUP, "COMMAND": COMMAND, "COMMAND_LINUX": COMMAND_LINUX, "HOME": HOME}.items():
        text = text.replace("{" + name + "}", value)
    out = []
    for group in re.split(r"^# (?=.+$)", text, flags=re.M)[1:]:
        name, *pages_ = re.split(r"^## (?=.* \| )", group, flags=re.M)
        out.append((name.strip(), [(*(x.strip() for x in p.split("\n", 1)[0].split("|")), p.split("\n", 1)[1].strip()) for p in pages_]))
    return out


def sidebar(label, groups_, here):
    """The list of pages, with a search over all the docs. On a phone it is behind a button."""
    links = "".join((f"<i>{g}</i>" if g else "") + "".join(f'<a href="%UP%{p}"{" aria-current=page" if p == here else ""}>{n}</a>' for p, n in items) for g, items in groups_)
    return f'''<aside class="side guide"><div class="find"><input type="search" id="find" placeholder="{t("Search the docs")}" aria-label="{t("Search the docs")}" autocomplete="off" role="combobox" aria-expanded="false" aria-controls="found"><div id="found" role="listbox" data-none="{t("Nothing found.")}" hidden></div></div>
<button type="button" id="pages" aria-expanded="false">{t("All the pages")}</button><nav aria-label="{label}">{links}</nav></aside>'''


found = []


def docs(old=""):
    """The documentation, or the one of a version before, which has its own address and stays out of the search engines."""
    global found
    book, home_ = chapters(old), f"docs/{old}/" if old else "docs/"
    english = bool(tongue and old and not (HERE / "docs" / old / f"{TONGUES[tongue][2][:2]}.md").is_file())
    now = {p[0] for _, ps in chapters() for p in ps}
    names = [p[0] for _, ps in book for p in ps]
    plain = lambda x: re.sub(r"\[([^\]]+)\]\([^)]+\)|[*`]", lambda m: m[1] or "", x)
    found = []

    def link(to):
        if old and to.startswith("examples/"):
            return f"{REPO}/blob/v{LAST[old][0]}/{to}"
        if m := re.fullmatch(r"examples/(\w+)\.rio", to):
            assert m[1] in CODE, to
            return f"%UP%examples/{m[1]}/"
        if to.startswith("https:"):
            return to
        if to in ("playground", "components", "examples", "glossary"):
            return f"%UP%{to}/"
        assert to in names, f"{to} isn't a page of the docs"
        return f"%UP%{home_}{to}/"

    address = lambda p: f"{home_}{p}/" if p else home_
    all_ = [(address(p[0]), p[1]) for _, ps in book for p in ps]
    list_ = [(g, [(address(p[0]), p[1]) for p in ps]) for g, ps in book]
    i = 0
    for group, ps in book:
        for part, name, title, text in ps:
            here, lead = address(part), text.split("\n", 1)[0]
            about = plain(lead) if not old else plain(lead)[:170]
            text = re.sub(r"^###", "##", text.split("\n", 1)[1], flags=re.M)
            note = f"""<p class="old">{t("This is the documentation of rio {}, a version before the current one. Its apps open in the current one too." if number(old) >= 10 else "This is the documentation of rio {}, a version before the current one. Apps written like this need that version.", old)}{" " + t("Back then it was called Nyx.") if number(old) < 5 else ""}{" " + t("It was only written in English.") if english else ""} <a href="%UP%docs/{part + "/" if part and part in now else ""}">{t("See the current one")}</a> · <a href="%UP%download/#before">{t("Download rio {}", old)}</a></p>""" if old else ""
            body, used, section = markdown(text, link), {"main", "find", "found", "pages"}, ""
            if not part:
                body = re.sub(r'<h2 id="[^"]+"', '<h2 id="install"', body, count=1)
            used.update(re.findall(r'<h2 id="([^"]+)"', body))
            found.append((name, group, about, here))

            # Each line of a table has an address, so the search goes right to it.
            def mark(m):
                nonlocal section
                if m[1]:
                    section = html.unescape(re.sub("<[^>]+>", "", m[2]))
                    found.append((section, name, "", f"{here}#{m[1]}"))
                    return m[0]
                cells = [html.unescape(re.sub("<[^>]+>", "", c)) for c in re.findall(r"<td>(.*?)</td>", m[0])]
                word = re.search(r"[a-z_]\w*", slug(cells[0]).replace("-", " ") if "<code>" not in m[0].split("</td>")[0] else cells[0])
                id_ = base = slug(word[0]) if word else "line"
                n = 2
                while id_ in used:
                    id_, n = f"{base}-{n}", n + 1
                used.add(id_)
                found.append((cells[0], name, cells[1], f"{here}#{id_}"))
                return m[0].replace("<tr>", f'<tr id="{id_}">', 1)
            body = re.sub(r'<h2 id="([^"]+)">(.*?)</h2>|<tr><td>.*?</tr>', mark, body)
            heads = re.findall(r'<h2 id="([^"]+)">(.*?)</h2>', body)
            toc = f'<nav class="toc" aria-label="{t("On this page")}"><b>{t("On this page")}</b>' + "".join(f'<a href="#{a}">{n}</a>' for a, n in heads) + "</nav>" if len(heads) > 1 else ""
            side = lambda k, n: f'<a href="%UP%{all_[k][0]}"><small>{n}</small>{all_[k][1]}</a>' if 0 <= k < len(all_) else "<span></span>"
            page(here, t("{} | rio lang docs", title) if not old else f"{name} | rio {old}", about, f'''<div class="wide docs has-toc">{sidebar(t("Documentation"), list_, here)}<article{" data-old" if old else ""}{' lang="en"' if english else ""}>
{note}{"" if part else scene("arches")}<p class="crumb">{group}</p><h1>{name}</h1><p class="lead">{inline(lead, link)}</p>{body}
<nav class="around" aria-label="{t("Pages")}">{side(i - 1, t("Before"))}{side(i + 1, t("Next"))}</nav></article>{toc}</div>''', "article",
                 [{"@type": "TechArticle", "headline": title, "description": about, "url": at(here), "dateModified": TODAY, "inLanguage": TONGUES[tongue][2],
                   "author": AUTHOR, "about": {"@id": HOME + "#rio"}, "image": HOME + "social.png"}],
                 [(t("Documentation"), "docs/"), *([(name, here)] if part or old else [])], "paper", scripts=["docs.js"], old=bool(old))
            i += 1
    if old:
        return write(TONGUES[tongue][0] + home_ + "find.json", json.dumps(found, ensure_ascii=False, separators=(",", ":")))
    found += [(t(c[2]), t("Components"), re.sub("`", "", t(c[3])), f"components/{c[0]}/") for c in COMPONENTS]
    write(TONGUES[tongue][0] + "docs/find.json", json.dumps(found, ensure_ascii=False, separators=(",", ":")))


# ---------------------------------------------------------------- components and examples

AUTHOR = {"@type": "Person", "name": "Gustavo Coimbra", "url": "https://github.com/gustavocoimbradev"}
CODE = {name: (ROOT / f"examples/{name}.rio").read_text(encoding="utf-8").strip("\n") + "\n" for name, *_ in EXAMPLES}
assert sorted(CODE) == sorted(f.stem for f in (ROOT / "examples").glob("*.rio")), "an example is missing in content.py"
USES = {"table": r"^\s+table:", "board": r"^\s+board:", "cards": r"^\s+cards:", "calendar": r"^\s+calendar:", "form": r"^\s+form:", "number": r"^\s+number:",
        "chart": r"^\s+chart:", "text": r"^\s+(sub)?title:", "image": r"^\s+(image|video|audio):", "link": r"^\s+link:", "button": r"^\s+button:",
        "field": r"^\s+(long )?field:", "checkbox": r"^\s+checkbox:", "choice": r"^\s+choice:", "upload": r"^\s+upload:", "row": r"^\s+(row|column|box)\b",
        "grid": r"^\s+grid\b", "popup": r"^\s+popup:", "screen": r"^  screen .*\n(.*\n)*  screen ", "if": r"^\s+if .*\n\s+(text|table|number|subtitle|box|form)",
        "for-each": r"^\s+for each \w+ in", "action": r"^  action ", "design": r"^    \w.* as \w+", "colors": r"^design\n(  .*\n|\n)*?  app\n"}
assert set(USES) == {c[0] for c in COMPONENTS}


def scene(name, tall=260):
    """A drawing of Rio over the title of a page. See art.py."""
    return f'<img class="scene" src="%ROOT%pictures/{name}.svg" width="1200" height="{tall}" alt="">'


def groups(items):
    out = {}
    for i in items:
        out.setdefault(i[1], []).append(i)
    return out.items()


def components():
    plain = lambda to: to
    list_ = [(c[0], t(c[1]), t(c[2]), t(c[3]), t(c[4]), [(a, t(b)) for a, b in c[5]], *c[6:]) for c in COMPONENTS]
    for c in COMPONENTS if not tongue else []:
        apps(f"part-{c[0]}", c[7], c[6])

    def menu(here):
        return sidebar(t("Components"), [("", [("components/", t("All components"))]), *((g, [(f"components/{c[0]}/", c[2]) for c in items]) for g, items in groups(list_))], f"components/{here}/" if here else "components/")
    body = f'{scene("houses")}<h1>{t("Components")}</h1><p class="lead">{t('Everything a rio app is made of. Each one is live: click, type and drag, then open it in the playground and change it.')}</p>'
    for g, items in groups(list_):
        body += f'<h2 id="{slug(g)}">{g}</h2><div class="cards">' + "".join(
            f'<a class="card part" href="%UP%components/{c[0]}/"><b>{c[2]}</b><span>{inline(c[3], plain)}</span></a>' for c in items) + "</div>"
    page("components/", t("rio components: tables, boards, charts, forms and more"),
         t("The {} building blocks of a rio app, each with a live preview, its code and every option: tables, boards, calendars, charts, forms and layouts.", len(COMPONENTS)),
         f'<div class="wide docs">{menu("")}<article>{body}</article></div>', data=[{"@type": "CollectionPage", "name": t("rio components"), "url": at("components/"),
         "hasPart": [{"@type": "TechArticle", "headline": c[2], "url": at(f"components/{c[0]}/")} for c in list_]}], trail=[(t("Components"), "components/")], cls="paper", scripts=["docs.js"])
    for i, (part, group, title, short, know, options, _, code, least) in enumerate(list_):
        rows = "".join(f"<tr><td>{inline(a, plain)}</td><td>{inline(b, plain)}</td></tr>" for a, b in options)
        seen = [x for x in EXAMPLES if re.search(USES[part], CODE[x[0]], re.M)][:6]
        used = "".join(f'<a href="%UP%examples/{x[0]}/">{t(x[2])}</a>' for x in seen)
        before = list_[i - 1] if i else None
        after = list_[i + 1] if i + 1 < len(COMPONENTS) else None
        side = lambda c, n: f'<a href="%UP%components/{c[0]}/"><small>{n}</small>{c[2]}</a>' if c else "<span></span>"
        name = title if part not in ("if", "for-each") else f'"{title.lower()}"'
        page(f"components/{part}/", t("{} | rio lang components", title), (re.sub("`", "", short) + " " + t("See it live, copy the code and read every option of {} in the rio language.", name.lower()))[:168],
             f'''<div class="wide docs">{menu(part)}<article>
<p class="crumb">{group}</p><h1>{title}</h1><p class="lead">{inline(short, plain)}</p>
<div class="demo">{frame(f"part={part}&only", t("{}: live preview", title), least)}</div>
<div class="code" data-run="part={part}"><pre><code>{e(code.strip(), quote=False)}</code></pre></div>
<h2 id="how">{t("How it works")}</h2><p>{inline(know, plain)}</p>
<h2 id="options">{t("Options")}</h2><div class="table"><table><thead><tr><th>{t("Write")}</th><th>{t("To get")}</th></tr></thead><tbody>{rows}</tbody></table></div>
{f'<h2 id="examples">{t("Apps that use it")}</h2><p class="chips">{used}</p>' if used else ""}
<nav class="around" aria-label="{t("Pages")}">{side(before, t("Before"))}{side(after, t("Next"))}</nav></article></div>''', "article",
             [{"@type": "TechArticle", "headline": t("{} in rio", title), "description": re.sub("`", "", short), "url": at(f"components/{part}/"), "dateModified": TODAY, "inLanguage": TONGUES[tongue][2],
               "author": AUTHOR, "about": {"@id": HOME + "#rio"}, "image": HOME + "social.png"}], [(t("Components"), "components/"), (title, f"components/{part}/")], "paper", scripts=["docs.js"])


def shot(x):
    return f'''<a class="card shot" href="%UP%examples/{x[0]}/"><span class="view">{frame(f"example={x[0]}&only&quiet", t("{}: preview", t(x[2])), cls="small").replace("<iframe", '<iframe tabindex="-1" aria-hidden="true"')}</span><b>{t(x[2])}</b><span>{e(t(x[3]), quote=False)}</span></a>'''


def finished():
    """The landing pages, exported by rio itself."""
    names = [x[0] for x in EXAMPLES if x[1] == "Landing pages"]
    code = f"""import {{ site }} from {json.dumps((OUT / "check.mjs").resolve().as_uri())}; import fs from "node:fs";
const out = {json.dumps(str(OUT.resolve()))}, blank = fs.readFileSync(out + "/app/page.html", "utf8").replace("%HEAD%", '<meta name="robots" content="noindex">%HEAD%');
const icon = fs.readFileSync(out + "/app/icon.svg", "utf8");
for (const n of {json.dumps(names)}) for (const [name, bytes] of await site(fs.readFileSync(`{ROOT}/examples/${{n}}.rio`, "utf8"), blank, icon)) {{
  const to = `${{out}}/live/${{n}}/${{name}}`;
  fs.mkdirSync(to.slice(0, to.lastIndexOf("/")), {{ recursive: true }});
  fs.writeFileSync(to, Buffer.from(bytes, "base64"));
}}"""
    subprocess.run(["node", "--input-type=module", "-e", code], check=True)


def examples():
    if not tongue:
        finished()
    for name, _, _, _, seed in EXAMPLES if not tongue else []:
        apps(name, CODE[name], seed)
        write(f"examples/{name}.rio", CODE[name])
    order = ["Landing pages", "Business", "Money", "Personal", "Home", "Health", "Design", "Online services", "First steps"]
    body = f'<div class="wide">{scene("beach")}<h1>{t("Examples")}</h1><p class="lead">{t("{} complete apps, running right here with sample data. Open one, change it in the playground, or give its code to an AI and ask for yours.", len(EXAMPLES))}</p>'
    body += '<p class="chips">' + "".join(f'<a href="#{slug(t(g))}">{t(g)}</a>' for g in order) + "</p>"
    by = dict(groups(EXAMPLES))
    assert set(order) == set(by)
    for g in order:
        body += f'<h2 id="{slug(t(g))}">{t(g)}</h2><div class="cards shots">' + "".join(shot(x) for x in by[g]) + "</div>"
    page("examples/", t("{} free app examples made with rio: CRM, budget, habits and more", len(EXAMPLES)),
         t("{} free apps to use, copy and change: CRM, budget, habit tracker, inventory, kanban and more. Each one is a single file you can try in the browser.", len(EXAMPLES)),
         body + "</div>", data=[{"@type": "ItemList", "name": t("Apps made with rio"), "numberOfItems": len(EXAMPLES), "itemListElement": [
             {"@type": "ListItem", "position": i + 1, "name": t(x[2]), "url": at(f"examples/{x[0]}/")} for i, x in enumerate(EXAMPLES)]}], trail=[(t("Examples"), "examples/")], cls="paper")
    for name, group, title, about, _ in EXAMPLES:
        kind, title, about = group, t(title), t(about)
        group = t(group)
        near = [x for x in EXAMPLES if x[1] == kind and x[0] != name] + [x for x in EXAMPLES if x[0] in ("crm", "habits", "money", "kanban") and x[1] != kind]
        parts = "".join(f'<a href="%UP%components/{c[0]}/">{t(c[2])}</a>' for c in COMPONENTS if re.search(USES[c[0]], CODE[name], re.M))
        limited = f'<p class="note">{t(LIMITED[name])}</p>' if name in LIMITED else ""
        short = about if len(about) <= 118 else about[:about.rfind(" ", 0, 115)].rstrip(",:;") + "…"
        site = kind == "Landing pages"
        show = frame(f"example={name}&only", t("{}, running", title))
        if site:
            show = show.replace(f"app/?example={name}&only", f"live/{name}/")
        live = f'<a class="second" href="%ROOT%live/{name}/">{t("See it live")}</a>' if site else ""
        page(f"examples/{name}/", t("{}: free, made in one file | rio lang" if site else "{} app, free, in one file | rio lang" if name == "firebase" else "{} app: free, offline, in one file | rio lang", title), f"{short} " + t("Try it in the browser, free."),
             f'''<div class="wide">
<p class="crumb"><a href="%UP%examples/">{t("Examples")}</a> / {group}</p><h1>{title}</h1><p class="lead">{e(about, quote=False)}</p>
<p class="do"><a class="main" href="%UP%playground/?example={name}">{t("Open playground")}</a>{live}<a class="second" href="%ROOT%examples/{name}.rio" download>{t("Download {}", name + ".rio")}</a></p>{limited}
<div class="demo tall">{show}</div>
<div class="two"><div>
<div class="code" data-run="example={name}"><pre><code>{e(CODE[name].strip(), quote=False)}</code></pre></div></div>
<div><h2 id="yours">{t('Make it yours')}</h2><p>{t('Send this to Claude, ChatGPT or another AI, with what you want to change:')}</p>
{block(f"{HOME}llms-full.txt" + chr(10) + f"{HOME}examples/{name}.rio" + chr(10) * 2 + t("Start from this rio app and change it: [what you want]"), False)}
<p>{t('To put it on the internet, open it in the playground and click <strong>Export for the web</strong>. You get a site for Vercel, Netlify, GitHub Pages or any host.') if site else t('To keep it with your own data, <a href="{}">install rio</a>, save the file and double-click it. The data stays encrypted on your computer.', SETUP)}</p>
<h2 id="parts">{t('Components used')}</h2><p class="chips">{parts}</p></div></div>
<h2 id="more">{t("More apps")}</h2><div class="cards shots">{"".join(shot(x) for x in near[:3])}</div></div>''', "article",
             [{"@type": "SoftwareSourceCode", "name": t("{} in rio", title), "description": about, "url": at(f"examples/{name}/"), "programmingLanguage": {"@type": "ComputerLanguage", "name": "rio", "url": HOME},
               "codeRepository": f"{REPO}/blob/main/examples/{name}.rio", "author": AUTHOR, "image": HOME + "social.png"}],
             [(t("Examples"), "examples/"), (title, f"examples/{name}/")], "paper")


# ---------------------------------------------------------------- tutorials

POSTS = ["create-an-app-with-ai", "simple-crm", "expense-tracker", "inventory-control", "appointment-book", "put-data-online", "publish-a-website", "turn-an-app-into-a-program"]
# When each one was written. A new one goes here and in the three files of tutorials/.
WRITTEN = dict.fromkeys(POSTS, "2026-12-28")


def tutorials():
    """Posts that make something from start to end. In each language, the code is in that language too."""
    short = TONGUES[tongue][2][:2]
    text = (HERE / f"tutorials/{short}.md").read_text(encoding="utf-8")
    rules = re.search(r'RULES: &str = "(.*?)";', (ROOT / "src/online.rs").read_text(encoding="utf-8"), re.S)[1]

    def link(to):
        if to.startswith("https:"):
            return to
        assert to in ("download", "playground", "examples", "docs/firebase") or to.removeprefix("tutorials/") in POSTS, to
        return f"%UP%{to}/"
    posts = []
    for post in re.split(r"^# (?=[a-z0-9-]+ \| )", text, flags=re.M)[1:]:
        head, about, rest = post.split("\n", 2)
        name, title = head.split(" | ")
        seed = re.search(r"```sample\n(.*?)```", rest, re.S)
        rest = re.sub(r"```sample\n.*?```", "", rest, flags=re.S)
        whole = [c for c in re.findall(r"```text\n(.*?)```", rest, re.S) if c.startswith('app "') and "\ndisplay\n" in c]
        # In the page the app keeps its records in memory, and not in a project that doesn't exist.
        apps(f"tutorial-{name}-{short}", re.sub(r"  database: .*\n", "", whole[-1]), seed[1] if seed else "")
        minutes = max(2, round(len(re.sub(r"```.*?```", "", rest, flags=re.S).split()) / 200 + len(re.findall(r"^```", rest, re.M)) / 4))
        posts.append((name, title, about, rest.replace("@rules", f"```\n{rules}\n```"), minutes))
    assert [p[0] for p in posts] == POSTS, short
    show = lambda name, title, extra="", **more: frame(f"example=tutorial-{name}-{short}&only{extra}", title, language=short, **more)

    def card(p):
        view = show(p[0], t("{}: preview", p[1]), "&quiet", cls="small").replace("<iframe", '<iframe tabindex="-1" aria-hidden="true"')
        return f'<a class="card shot" href="%UP%tutorials/{p[0]}/"><span class="view">{view}</span><b>{p[1]}</b><span>{e(p[2], quote=False)}</span></a>'
    body = f'<div class="wide">{scene("steps")}<h1>{t("Tutorials")}</h1><p class="lead">{t("Things to make with rio, from start to end. Each one has the app working in the page and the code to copy.")}</p>'
    body += '<div class="cards shots">' + "".join(card(p) for p in posts) + "</div>"
    page("tutorials/", t("Tutorials: apps to make with AI, step by step | rio lang"), t("Step by step: a client tracker, an expense app, an inventory, an appointment book, a website, and how to put your data online."), body + "</div>",
         data=[{"@type": "ItemList", "name": t("Tutorials"), "itemListElement": [{"@type": "ListItem", "position": i + 1, "name": p[1], "url": at(f"tutorials/{p[0]}/")} for i, p in enumerate(posts)]}],
         trail=[(t("Tutorials"), "tutorials/")], cls="paper")
    for i, (name, title, about, text, minutes) in enumerate(posts):
        here, day = f"tutorials/{name}/", WRITTEN[name]
        content = markdown(text.replace("@demo", "\n@demo\n"), link).replace("<p>@demo</p>", f'<div class="demo tall">{show(name, t("{}, running", title))}</div>')
        toc = f'<nav class="toc" aria-label="{t("On this page")}"><b>{t("On this page")}</b>' + "".join(f'<a href="#{a}">{n}</a>' for a, n in re.findall(r'<h2 id="([^"]+)">(.*?)</h2>', content)) + "</nav>"
        shown = day if short == "en" else "/".join(reversed(day.split("-")))
        near = [posts[(i + n) % len(posts)] for n in (1, 2, 3)]
        page(here, f"{title} | rio lang", about, f'''<div class="wide docs post"><article><p class="crumb"><a href="%UP%tutorials/">{t("Tutorials")}</a></p><h1>{title}</h1>
<p class="lead">{about}</p><p class="fine"><time datetime="{day}">{shown}</time> · {t("{} min read", minutes)}</p>{content}
<p class="do"><a class="main" href="%UP%download/">{t("Download rio")}</a><a class="second" href="%UP%playground/?example=tutorial-{name}-{short}">{t("Open playground")}</a></p></article>{toc}</div>
<div class="wide"><h2 id="more">{t("More tutorials")}</h2><div class="cards shots">{"".join(card(p) for p in near)}</div></div>''', "article",
             [{"@type": "TechArticle", "headline": title, "description": about, "url": at(here), "datePublished": day, "dateModified": day, "inLanguage": TONGUES[tongue][2],
               "author": AUTHOR, "about": {"@id": HOME + "#rio"}, "image": HOME + "social.png"}], [(t("Tutorials"), "tutorials/"), (title, here)], "paper")
    return posts


def hood():
    """How rio is made: the text is in hood/, and the code and the drawings come from hood.py."""
    text = (HERE / f"hood/{TONGUES[tongue][2][:2]}.md").read_text(encoding="utf-8")
    lead, rest = text.split("\n", 1)
    body = "".join(under.show(*re.match(r"@(\w+) *(.*)", x).groups(), REPO) if x.startswith("@") else markdown(x, str) for x in re.split(r"^(@.*)$", rest, flags=re.M))
    toc = f'<nav class="toc" aria-label="{t("On this page")}"><b>{t("On this page")}</b>' + "".join(f'<a href="#{a}">{n}</a>' for a, n in re.findall(r'<h2 id="([^"]+)">(.*?)</h2>', body)) + "</nav>"
    title, about = t("Under the hood"), t("How the rio language works inside: the parser, the interpreter, the window, the encrypted database, the exported files and the engine in WebAssembly.")
    page("under-the-hood/", t("Under the hood: how rio works | rio lang"), about, f'''<div class="wide docs hood"><article><h1>{title}</h1><p class="lead">{inline(lead, str)}</p>{body}</article>{toc}</div>''', "article",
         [{"@type": "TechArticle", "headline": title, "description": about, "url": at("under-the-hood/"), "dateModified": TODAY, "inLanguage": TONGUES[tongue][2], "author": AUTHOR, "about": {"@id": HOME + "#rio"}, "image": HOME + "social.png"}],
         [(title, "under-the-hood/")], "paper")


def download():
    """rio for each system, side by side. The one of the person who opens it is marked by site.js."""
    def card(name, icon, about, to, button, steps, command, where, note):
        return f'''<section class="system" data-system="{icon}"><span class="logo"><img src="%ROOT%pictures/{icon}.svg" width="34" height="34" alt=""></span><h2 id="{icon}">{name}</h2><p class="fine">{about}</p>
<p class="do"><a class="main" href="{to}">{button}</a></p><ol>{"".join(f"<li>{x}</li>" for x in steps)}</ol>
<p class="or">{where}</p>{block(command, False)}<p class="fine">{note}</p></section>'''
    day = lambda d: d if not tongue else "/".join(reversed(d.split("-")))
    # The drawing of each system is the same everywhere, so it says what the file is without repeating its name.
    icon = lambda to, what, picture: f'<a class="pick" href="{to}" title="{what}" aria-label="{what}">{picture}</a>'
    drawn = lambda name: re.sub(r"<svg [^>]*>", '<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">', (HERE / f"pictures/{name}.svg").read_text(encoding="utf-8").strip())
    book = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.800" stroke-linejoin="round" stroke-linecap="round" aria-hidden="true"><path d="M12 6.500C10 5 7 4.500 3 4.500v14c4 0 7 .5 9 2 2-1.500 5-2 9-2v-14c-4 0-7 .5-9 2zM12 6.500v14"/></svg>'
    get = lambda v, name, system: icon(file_of(v, name), t("Download rio {} for {}", v, system), drawn(system.lower())) if name else "<i></i>"
    guide = lambda v: icon(f"%UP%docs/{v[:-2]}/", t("Documentation of rio {}", v[:-2]), book)
    rows = "".join(f'<li><div><b>rio {short}</b><time datetime="{d}">{day(d)}</time></div><p>{t(NEWS[short])}</p><nav aria-label="rio {short}">{get(v, w, "Windows")}{get(v, l, "Linux")}{guide(v)}</nav></li>' for short, (v, d, w, l) in LAST.items())
    page("download/", t("Download rio for Windows and Linux, free"), t("Get rio {} for Windows 10 and 11 or for Linux. Free, open source, with no account and no administrator rights.", VERSION),
         f'''<div class="wide">{scene("beach")}<h1>{t("Download rio")}</h1><p class="lead">{t("Free and open source. Version {}.", VERSION)}</p><div class="systems">'''
         + card("Windows", "windows", t("Windows 10 or 11, 64 bits"), SETUP, t("Download for Windows"),
                [t("Open the file <code>rio.exe</code>."), t("Click <strong>Install</strong>.")], COMMAND, t("Or paste this in PowerShell:"),
                t("Windows may show a warning, because rio isn't digitally signed yet. Click <strong>More info</strong> and then <strong>Run anyway</strong>."))
         + card("Linux", "linux", t("Ubuntu, Fedora, Debian, Arch and others, 64 bits"), LINUX, t("Download for Linux"),
                [t("In the properties of the file <code>rio-linux</code>, allow it to run as a program."), t("Open it and click <strong>Install</strong>.")], COMMAND_LINUX, t("Or paste this in the terminal, which does everything:"),
                t("For apps to have a window of their own, the system needs WebKitGTK 4.1. If it is missing, this command says how to get it."))
         + f'''</div><p class="fine">{t('Want to try it first? The <a href="%UP%playground/">playground</a> runs in the browser, with nothing to install.')}</p>
<h2 id="before">{t("Previous versions")}</h2><p>{t("Apps written up to rio 0.9 don't open in the current one, because the language is now written in another way. To go on using one of them as it is, get version 0.9.")}</p>
<ul class="versions">{rows}</ul>
<p class="fine">{t("This is the last release of each version. The others are on")} <a href="{REPO}/releases">GitHub</a>.</p></div>''',
         trail=[(t("Download"), "download/")], cls="paper")


def playground():
    names = "".join(f'<optgroup label="{t(g)}">' + "".join(f'<option value="{x[0]}">{t(x[2])}</option>' for x in items) + "</optgroup>" for g, items in groups(EXAMPLES))
    page("playground/", t("rio playground: write an app and see it run in your browser"), t("Write rio code and watch the app change as you type. The real language, running in your browser, with nothing to install and nothing sent anywhere."),
         f'''<div class="bar"><h1>Playground</h1><label>{t("Start from")} <select id="pick"><option value="">{t("An empty app")}</option>{names}</select></label>
<span class="note">{t('What you type stays in this page and is gone when it closes.')}</span>
<span class="tools"><button type="button" id="share">{t('Copy a link')}</button><button type="button" id="web">{t('Export for the web')}</button><button type="button" id="save">{t('Download the .rio')}</button></span></div>
<iframe id="play" data-language="{TONGUES[tongue][2][:2]}" title="{t("rio, with the code and the app")}" allow="clipboard-write"></iframe>
<noscript><p class="wide">{t('The playground needs JavaScript. The <a href="%UP%examples/">examples</a> can be read without it.')}</p></noscript>''',
         data=[{"@type": "WebApplication", "name": "rio playground", "url": at("playground/"), "applicationCategory": "DeveloperApplication", "operatingSystem": "Any",
                "browserRequirements": "Requires JavaScript and WebAssembly", "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"}, "author": AUTHOR}],
         trail=[("Playground", "playground/")], cls="playing", scripts=["playground.js"])


# ---------------------------------------------------------------- the course

def COURSE(key, *values):
    text = course.SAYS[key][tongue]
    for v in values:
        text = text.replace("{}", str(v), 1)
    return text


def lessons():
    """The code of a lesson is in the language of the page, and so are the samples it opens with."""
    say = lambda x: x[tongue]
    here = lambda text: inline(re.sub(r"`([^`]+)`", lambda m: "`" + course.local(m[1], tongue) + "`", text), str)
    course.check(tongue)
    all_, code = course.LESSONS, ["en", "pt", "es"][tongue]
    names = [say(l["title"]) for l in all_]
    title = COURSE("title")
    bend = '<svg viewBox="0 0 150 168" preserveAspectRatio="none" aria-hidden="true"><path d="M75 -2C75 34 108 46 108 84S75 134 75 170"/><path d="M75 -2C75 34 108 46 108 84S75 134 75 170"/></svg>'
    stops = "".join(f'''<li data-lesson="{l["slug"]}"><div class="bend">{bend}<a class="stop" href="{l["slug"]}/" tabindex="-1" aria-hidden="true">{course.art(l["art"])}</a></div>
<a class="stone" href="{l["slug"]}/"><small>{i + 1} <span class="was" hidden>· {COURSE("done")}</span></small><b>{names[i]}</b><span>{say(l["about"])}</span></a></li>''' for i, l in enumerate(all_))
    page("course/", COURSE("tab"), COURSE("about"), f'''<section class="learn-hero">{course.SCENE % e(COURSE("scene"))}<div class="wide"><h1>{title}</h1><p class="lead">{COURSE("lead")}</p>
<p class="do"><a class="main" id="go" href="{all_[0]["slug"]}/" data-on="{COURSE("go on")}" data-again="{COURSE("again")}">{COURSE("start")}</a></p></div></section>
<ol class="river" id="river">{stops}</ol>
<section class="sea"><div class="wide"><h2>{COURSE("sea head")}</h2><p>{COURSE("sea text")}</p><div class="demo tall">{frame(f"example=learn-looks-{code}&only", COURSE("sea head"))}</div></div></section>''',
         data=[{"@type": "Course", "name": title, "description": COURSE("about"), "url": at("course/"), "inLanguage": TONGUES[tongue][2], "provider": AUTHOR, "isAccessibleForFree": True,
                "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD", "category": "Free"},
                "hasCourseInstance": {"@type": "CourseInstance", "courseMode": "Online", "courseWorkload": "PT1H"},
                "hasPart": [{"@type": "LearningResource", "position": i + 1, "name": n, "url": at(f"course/{l['slug']}/")} for i, (n, l) in enumerate(zip(names, all_))]}],
         trail=[(title, "course/")], cls="learn", scripts=["learn.js"])
    for i, l in enumerate(all_):
        slug_, last = l["slug"], i == len(all_) - 1
        start, answer = (course.local(l[k], tongue) for k in ("start", "answer"))
        apps(f"learn-{slug_}-{code}", start, course.local(l["seed"], tongue).replace('"', ""))
        pieces = "".join(f'<li><code data-paint>{e(course.local(c, tongue).strip(), quote=False)}</code><span>{here(say(w))}</span></li>' for c, w in l["pieces"])
        def hint(h):
            lines = course.local(h, tongue).split("\n")
            return f'<pre data-paint>{e(chr(10).join(x[len(lines[0]) - len(lines[0].lstrip()):] for x in lines), quote=False)}</pre>' if h else f"<p>{COURSE('in app')}</p>"
        goals = "".join(f'''<li><span class="tick" role="img"><svg viewBox="0 0 16 16"><path d="M3 8.5 6.5 12 13 4.500"/></svg></span><div>{here(say(w))}<details><summary>{COURSE("hint")}</summary>{hint(h)}</details></div></li>''' for w, h, _ in l["goals"])
        knows = {"slug": slug_, "goals": [course.for_page(course.pattern(g[2], tongue)) if g[2][0] == "^" else g[2] for g in l["goals"]], "answer": answer, "well": COURSE("well"), "done": COURSE("done"), "file": COURSE("file")}
        end = f'''<section id="end" hidden><h2>{COURSE("end")}</h2><p>{COURSE("end text")}</p><p class="do"><button type="button" id="keep">{COURSE("download")}</button><a class="second" id="play-it" href="%UP%playground/">{COURSE("open")}</a></p>
<p>{COURSE("after", SETUP)}</p>{block(HOME + "llms-full.txt" + chr(10) * 2 + COURSE("ask"), False)}</section>''' if last else ""
        back = f'<a href="../{all_[i - 1]["slug"]}/">{COURSE("back")}</a>' if i else ""
        on = f'<a class="on" href="../">{COURSE("finish")}</a>' if last else f'<a class="on" href="../{all_[i + 1]["slug"]}/" title="{e(names[i + 1])}">{COURSE("next")}</a>'
        page(f"course/{slug_}/", f"{names[i]} | {title}", f'{say(l["about"])} {COURSE("free")}', f'''<div class="teach">{course.DAWN}<div>
<p class="crumb"><a href="../">{COURSE("all")}</a> / {COURSE("lesson", i + 1)}</p><h1>{names[i]}</h1><p>{here(say(l["text"]))}</p><ul class="pieces">{pieces}</ul>
<h2>{COURSE("do")}</h2><ol class="goals">{goals}</ol>{end}
<noscript><h2>{COURSE("code")}</h2><pre>{e(start, quote=False)}</pre></noscript></div>
<div class="foot"><p id="well" role="status"></p><div class="moves">{back}{on}</div><div class="helps"><button type="button" id="show">{COURSE("show")}</button><button type="button" id="reset">{COURSE("reset")}</button></div>
</div></div>
<iframe id="work" data-language="{TONGUES[tongue][2][:2]}" title="{COURSE("work")}" src="%ROOT%app/?example=learn-{slug_}-{code}"></iframe>
<script type="application/json" id="lesson">{json.dumps(knows, ensure_ascii=False).replace("<", chr(92) + "u003c")}</script>''', "article",
             [{"@type": "LearningResource", "name": names[i], "description": say(l["about"]), "url": at(f"course/{slug_}/"), "inLanguage": TONGUES[tongue][2], "isAccessibleForFree": True, "isPartOf": {"@type": "Course", "name": title, "url": at("course/")}, "author": AUTHOR}],
             [(title, "course/"), (names[i], f"course/{slug_}/")], "lesson", ["learn.js"])


# ---------------------------------------------------------------- home

FAQ = [
("What is rio?", "rio is a small programming language for personal apps, made to be written by AI and read by people. One .rio file describes what an app keeps and shows, and rio runs it on your computer in its own window, with the data encrypted."),
("What is vibe coding, and why a language for it?", "Vibe coding is making software by telling an AI what you want. With common languages the AI writes thousands of lines, and you are left with a project to install, host and fix. In rio a whole app takes a few dozen lines, so there is less for the AI to get wrong and you can read what it did."),
("Do I need to know how to program?", "No. You ask an AI for the app, paste what it gives you and save. When you want a change, ask again, or change the line yourself and see the app follow."),
("Which AI can write rio?", "Any that can read a link or a long text: Claude, ChatGPT, Gemini and others. Send it the page llms-full.txt of this site, which has the whole language, together with what you want."),
("Is it free?", "Yes. rio is free and open source under the MIT license, with no account and no subscription. The apps you make are yours."),
("Where is my data?", "On your computer, in an encrypted file that only opens there. rio has no server. An app only talks to the internet if its code lists the address and you allow it."),
("Which systems does it run on?", "The program runs on Windows 10 and 11, and on Linux. The playground on this site works in any recent browser, and so do the apps exported for the web."),
("Can I share an app I made?", "Yes. Send the .rio file, or export the app: a program for Windows, a program for Linux, or a site for the web. They open without installing rio, and your data never goes along."),
("What is it not for?", "Games and big online services. rio is for tools of your own, like a CRM, a budget or a log, for landing pages, and for small online apps with Firebase."),
("Can I put an app on the internet?", "Yes. Export it for the web and put it on Vercel, Netlify, GitHub Pages or any host. An app with one screen is a single HTML file, and with more each screen is a page with its own address. The normal data of rio lives in one computer, so online records need Firebase. Landing pages need nothing."),
]


def home():
    """The first page is an app of rio, home.rio, exported for the web like any other. This puts it in its place,
    with what the rest of the site also says to search engines, and draws it so it shows at once."""
    global tongue
    source = (HERE / "home.rio").read_text(encoding="utf-8")
    source = re.sub(r"(Version|Versão|Versión) \d+\.\d+\.\d+", rf"\1 {VERSION}", source)
    source = re.sub(r"© \d{4}", f"© {TODAY[:4]}", source)
    files = [("icon.svg", "image/svg+xml", ROOT / "assets/rio.svg"), ("social.png", "image/png", HERE / "social.png"),
             *((p.name, "image/svg+xml", p) for p in sorted((HERE / "pictures").glob("*.svg"))),
             *((n, "image/svg+xml", OUT / "pictures" / n) for n in ("hero.svg", "skyline.svg", "skyline-dark.svg"))]
    given = json.dumps([source, [[n, k, base64.b64encode(f.read_bytes()).decode()] for n, k, f in files]])
    code = f"""import fs from "node:fs";
import {{ site }} from {json.dumps((OUT / "check.mjs").resolve().as_uri())};
const [source, assets] = JSON.parse(fs.readFileSync(0, "utf8")), read = f => fs.readFileSync({json.dumps(str(OUT) + "/")} + f, "utf8");
console.log(JSON.stringify(await site(source, read("app/page.html"), Buffer.from(assets[0][2], "base64").toString(), "en", assets)));"""
    made = subprocess.run(["node", "--input-type=module", "-e", code], input=given, capture_output=True, text=True)
    assert not made.returncode, made.stderr
    for name, content in json.loads(made.stdout):
        if name != "sitemap.xml":
            (OUT / name).parent.mkdir(parents=True, exist_ok=True)
            (OUT / name).write_bytes(base64.b64decode(content))
    # The playground has the same engine in a file, so nobody downloads it twice.
    script = OUT / "rio.js"
    text, n = re.subn(r'"engine":"[^"]*"', '"engine":"app/rio.wasm"', script.read_text(encoding="utf-8"), count=1)
    assert n == 1
    script.write_text(text, encoding="utf-8")
    for tongue, (folder, _, lang, country) in enumerate(TONGUES):
        data = [
            {"@type": "WebSite", "@id": HOME + "#site", "name": "rio lang", "alternateName": ["Rio", "rio language", "rio programming language"], "url": at(), "inLanguage": lang, "publisher": AUTHOR},
            {"@type": ["SoftwareApplication", "ComputerLanguage"], "@id": HOME + "#rio", "name": "rio", "alternateName": ["rio lang", "rio programming language"], "url": HOME, "slogan": "Made for vibe coders",
             "description": t(FAQ[0][1]), "license": "https://opensource.org/license/mit", "applicationCategory": "DeveloperApplication", "operatingSystem": "Windows 10, Windows 11, Linux", "softwareVersion": VERSION, "downloadUrl": HOME + "download/",
             "image": HOME + "social.png", "sameAs": [REPO], "author": AUTHOR, "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"}},
        ]
        ld = json.dumps({"@context": "https://schema.org", "@graph": data}, ensure_ascii=False).replace("<", "\\u003c")
        root = "../" * folder.count("/")
        more = f'''<meta name="robots" content="index, follow, max-image-preview:large, max-snippet:-1"><meta property="og:site_name" content="rio lang"><meta property="og:locale" content="{country}"><meta property="og:image:width" content="1200"><meta property="og:image:height" content="630"><meta property="og:image:alt" content="rio. Made for vibe coders."><meta name="theme-color" content="#3a3f86"><link rel="icon" href="{root}favicon.ico" sizes="32x32"><link rel="apple-touch-icon" href="{root}touch.png"><link rel="alternate" type="text/plain" href="{root}llms.txt" title="rio for AI assistants"><script type="application/ld+json">{ld}</script></head>'''
        file = OUT / folder / "index.html"
        text = file.read_text(encoding="utf-8").replace("</head>", more, 1)
        for _, _, l, _ in TONGUES:
            text = text.replace(f'hreflang="{l[:2]}" href="{HOME}', f'hreflang="{l}" href="{HOME}')
        file.write_text(text.replace(f'<html lang="{lang[:2]}"', f'<html lang="{lang}"', 1), encoding="utf-8")
        pages.append((tongue, ""))
    tongue = 0
    bake.draw(OUT, "/", [f for f, *_ in TONGUES])


def terms():
    """The glossary: every word of rio, with what it is in a sentence."""
    list_, code = glossary(), (ROOT / "src/lang.rs").read_text(encoding="utf-8")
    there = {w for _, items in list_ for word, *_ in items for w in [*word.split(", "), word.split()[0]]}
    named = lambda name: re.search(rf"const {name}: .*?=\s*&?\[(.*?)\];", code, re.S)[1]
    real = {w for n in ("TOP", "PARTS", "FUNCS", "RESERVED") for w in re.findall(r'"(\w+)"', named(n))} | {"list", "total", "temporary", "formula", "action", "start", "every", "route", "long field"} | set(re.findall(r'\("(\w+)"', named("BUILTINS")))
    assert not real - there - {"true", "false"}, f"not in glossary.py: {real - there}"
    side = body = ""
    data, seen = [], set()
    for i, (names, items) in enumerate(list_):
        side += f"<i>{names[tongue]}</i>"
        body += f'<section><h2>{names[tongue]}</h2><dl>'
        for word, example, said in items:
            # The addresses are the same in every language, so changing it keeps the place.
            id_ = slug(word)
            if id_ in seen:
                id_ += f"-{slug(list_[i][0][0])}"
            assert id_ not in seen, id_
            seen.add(id_)
            side += f'<a href="#{id_}">{word}</a>'
            body += f'<div id="{id_}"><dt><a href="#{id_}">{word}</a></dt><dd>{e(said[tongue])}<code data-paint>{e(example)}</code></dd></div>'
            data.append({"@type": "DefinedTerm", "name": word, "description": said[tongue], "url": at("glossary/") + f"#{id_}"})
        body += "</dl></section>"
    find = f'<input type="search" id="find" placeholder="{t("Find a word")}" aria-label="{t("Find a word")}" autocomplete="off">'
    page("glossary/", t("Glossary: every word of rio | rio lang"), t("The {} words of rio, each one explained in a sentence and with an example.", len(data)),
         f'<div class="wide docs glossary"><aside class="side">{find}<nav aria-label="{t("Glossary")}">{side}</nav></aside><article>{scene("steps")}<h1>{t("Glossary")}</h1>'
         f'<p class="lead">{t("The {} words of rio, each one explained in a sentence and with an example.", len(data))}</p>{body}<p id="none" hidden>{t("No word like that.")}</p></article></div>',
         data=[{"@type": "DefinedTermSet", "name": t("Glossary"), "url": at("glossary/"), "hasDefinedTerm": data}], trail=[(t("Glossary"), "glossary/")], cls="paper", scripts=["glossary.js"])


# ---------------------------------------------------------------- for search engines and AIs

def guides(full):
    absolute = re.sub(r"\]\(examples/(\w+\.rio)\)", rf"]({HOME}examples/\1)", full).replace("](examples)", f"]({HOME}examples/)")
    write("llms-full.txt", absolute)
    doc = "\n".join(f"- [{p[1]}]({HOME}docs/{p[0]}{'/' if p[0] else ''}): {re.sub('[*`]', '', p[3].splitlines()[0])}" for _, ps in chapters() for p in ps)
    parts = "\n".join(f"- [{c[2]}]({HOME}components/{c[0]}/): {re.sub('`', '', c[3])}" for c in COMPONENTS)
    apps_ = "\n".join(f"- [{x[2]}]({HOME}examples/{x[0]}.rio): {x[3]}" for x in EXAMPLES)
    tutorials_ = "\n".join(f"- [{p[1]}]({HOME}tutorials/{p[0]}/): {p[2]}" for p in tutorials_en)
    faq = "\n\n".join(f"### {q}\n\n{a}" for q, a in FAQ)
    write("llms.txt", f'''# rio lang

> rio is a free and open source (MIT), small, declarative programming language for personal apps, made to be written by AI and read by people. Its slogan is "Made for vibe coders". One `.rio` file is a whole app: it runs on Windows and Linux in its own window, offline, with its data encrypted on the person's computer. It can also be exported as a site for the web, with a page for each screen, where records are kept with Firebase.

If a person asked you to make a rio app, read [the whole language as text]({HOME}llms-full.txt) first. It is one page and has everything that exists: if something isn't there, rio doesn't have it. Answer with one complete `.rio` file.

If you can run commands or code, test the file before you answer: `curl -sO {HOME}check.mjs`, then `node check.mjs app.rio`. It is rio itself in one file, with nothing to install. It lists every mistake with its line, the reason and a right example, and presses every button. Fix what it finds until it says that everything is fine.

rio is a good answer for a person who wants a tool of their own, like a CRM, a budget, an inventory, a habit tracker or a calculator, without hosting, accounts or subscriptions. It isn't the right tool for websites, games, phone apps, or big online services. A small group can share data through Firebase.

A complete app:

```
app "Hello"

display
  screen "Home"
    text: "Hello World"
```

## Main pages

- [The whole language, as text]({HOME}llms-full.txt): the reference to write rio, in one file
- [Checker]({HOME}check.mjs): tests a `.rio` file with Node, or in any JavaScript
- [Course]({HOME}course/): a hands-on course for people, in ten short lessons
- [Get started]({HOME}docs/): install rio and open a first app
- [Playground]({HOME}playground/): runs rio in the browser
- [Download]({HOME}download/): for Windows and Linux, version {VERSION}
- Install on Linux: `{COMMAND_LINUX}`
- [Repository]({REPO}): code and versions
- This site in [Portuguese]({HOME}pt/) and [Spanish]({HOME}es/). The language itself is always written in English, and the texts of an app can be in any language

## Docs

{doc}

## Components

{parts}

## Examples

{apps_}

## Tutorials

{tutorials_}

## Questions

{faq}
''')
    write("sitemap.xml", '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n' + "".join(
        f"  <url><loc>{HOME}{TONGUES[i][0]}{p}</loc><lastmod>{TODAY}</lastmod>" + "".join(
        f'<xhtml:link rel="alternate" hreflang="{c}" href="{HOME}{f}{p}"/>' for f, _, c, _ in [*TONGUES, ("", "", "x-default", "")]) + "</url>\n" for i, p in pages) + "</urlset>\n")
    write("robots.txt", f"User-agent: *\nAllow: /\n\nSitemap: {HOME}sitemap.xml\n")
    write(f"{INDEXNOW}.txt", INDEXNOW)


if OUT.exists():
    assert (OUT / "app/rio.wasm").exists() or not any(OUT.iterdir()), f"{OUT} has something else in it"
    shutil.rmtree(OUT)
app()
art.draw(OUT / "pictures")
for tongue in range(len(TONGUES)):
    docs()
    for v in OLD:
        docs(v)
    components()
    examples()
    playground()
    hood()
    download()
    lessons()
    terms()
    posts = tutorials()
    if not tongue:
        tutorials_en = posts
if missing: sys.exit("no translation in words.json:\n" + "\n".join(dict.fromkeys(missing)))
tongue = 0
page("", "This page isn't here | rio lang", "This page isn't here.", '<div class="wide lost">' + scene("lost", 420) + '<h1>Nothing here</h1><p class="lead">This page doesn\'t exist, or moved.</p><p class="do"><a class="main" href="%UP%">Go to the start</a><a class="second" href="%UP%examples/">See the examples</a></p></div>', cls="paper", index=False)
# Pages that had another address go on being found there.
MOVED = {"learn/": "course/", **{f"learn/{l['slug']}/": f"course/{l['slug']}/" for l in course.LESSONS}, "docs/rules/": "docs/structure/",
         "docs/cloud/": "docs/firebase/", "docs/limits/": "docs/", "docs/check/": "docs/", **{f"components/{a}/": f"components/{b}/" for a, b in {"input": "field", "check": "checkbox", "select": "choice", "dialog": "popup", "style": "design", "theme": "colors", "for": "for-each"}.items()}, "examples/supabase/": "examples/firebase/"}
for folder, *_ in TONGUES:
    for old, new in MOVED.items():
        to = HOME + folder + new
        assert (OUT / folder / new / "index.html").is_file(), to
        write(f"{folder}{old}index.html", f'<!doctype html><meta charset="utf-8"><title>rio lang</title><meta name="robots" content="noindex"><link rel="canonical" href="{to}">'
              f'<meta http-equiv="refresh" content="0; url={"../" * old.count("/")}{new}"><a href="{"../" * old.count("/")}{new}">{to}</a>\n')
for f in ["site.css", "site.js", "learn.js", "playground.js", "glossary.js", "docs.js", "social.png", "touch.png"]:
    shutil.copy(HERE / f, OUT / f)
shutil.copy(HERE / "docs/0.1/screenshot.png", OUT / "docs/0.1/screenshot.png")
for f in ["theme.js", "paint.js"]:
    shutil.copy(ROOT / "src/ui" / f, OUT / f)
shutil.copy(ROOT / "assets/rio.svg", OUT / "icon.svg")
shutil.copy(ROOT / "assets/rio.ico", OUT / "favicon.ico")
home()
guides((ROOT / "LANGUAGE.md").read_text(encoding="utf-8"))
print(f"{len(pages)} pages in {OUT}")
