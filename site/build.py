#!/usr/bin/env python3
"""Makes the website: python3 site/build.py <rio_web.wasm> <folder>

The docs come from LANGUAGE.md, the examples from examples/, and the playground is the page of
rio itself with the engine in WebAssembly, so the site never says something the program doesn't do.
"""
import subprocess
import base64, datetime, html, json, re, shutil, sys, unicodedata
from pathlib import Path

sys.dont_write_bytecode = True
import bake
import course
from content import COMPONENTS, EXAMPLES, LIMITED
from glossary import glossary

HERE = Path(__file__).parent
ROOT = HERE.parent
WASM, OUT = Path(sys.argv[1]), Path(sys.argv[2])
HOME = "https://gustavocoimbradev.github.io/rio/"
REPO = "https://github.com/gustavocoimbradev/rio"
SETUP = REPO + "/releases/latest/download/rio.exe"
COMMAND = "irm https://raw.githubusercontent.com/gustavocoimbradev/rio/main/install.ps1 | iex"
COMMAND_LINUX = "curl -fsSL https://raw.githubusercontent.com/gustavocoimbradev/rio/main/install.sh | sh"
VERSION = re.search(r'^version = "(.+)"', (ROOT / "Cargo.toml").read_text(), re.M)[1]
TODAY = datetime.date.today().isoformat()
INDEXNOW = "5d0c1a7e93b24f6f8a417be2c96d30ff"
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


def write(path, text):
    to = OUT / path
    to.parent.mkdir(parents=True, exist_ok=True)
    to.write_text(text, encoding="utf-8")


def page(path, title, about, body, kind="website", data=(), trail=(), cls="", scripts=(), index=True):
    """One page. `path` is its folder, like "docs/data/", and "" is the home."""
    folder, _, code, country = TONGUES[tongue]
    root = "../" * (folder + path).count("/") if index else "/rio/"
    up = "../" * path.count("/") if index else "/rio/"
    here = at(path)
    others = "".join(f'<link rel="alternate" hreflang="{c}" href="{HOME}{f}{path}">\n' for f, _, c, _ in [*TONGUES, ("", "", "x-default", "")]) if index else ""
    assert len(about) <= 170, (path, len(about))
    graph = list(data)
    if trail:
        steps = [("rio", ""), *trail]
        graph.append({"@type": "BreadcrumbList", "itemListElement": [
            {"@type": "ListItem", "position": i + 1, "name": n, "item": at(p)} for i, (n, p) in enumerate(steps)]})
    ld = json.dumps({"@context": "https://schema.org", "@graph": graph}, ensure_ascii=False).replace("<", "\\u003c")
    nav = [(t("Learn"), "learn/"), (t("Docs"), "docs/"), (t("Components"), "components/"), (t("Examples"), "examples/"), ("Playground", "playground/")]
    say = json.dumps({k: t(k) for k in ["Copy", "Copied", "Could not copy", "Open in the playground", "Leave what you changed and start from another app?"]}, ensure_ascii=False)
    choices = "".join(f'<option value="{root}{f}{path if index else ""}" lang="{c}"{" selected" if i == tongue else ""}>{n}</option>' for i, (f, n, c, _) in enumerate(TONGUES))
    tongues = "".join(f'<a href="{root}{f}{path if index else ""}" hreflang="{c}" lang="{c}"{" aria-current=true" if i == tongue else ""}>{n}</a>' for i, (f, n, c, _) in enumerate(TONGUES))
    links = "".join(f'<a href="{up}{p}"{" aria-current=page" if path.startswith(p) else ""}>{n}</a>' for n, p in nav)
    robots = "index, follow, max-image-preview:large, max-snippet:-1" if index else "noindex"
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
<link rel="stylesheet" href="{root}site.css">
<script src="{root}theme.js"></script>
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
  <a class="get" href="{SETUP}">{t("Download")}</a>
</div></header>
<main id="main">
{body.replace("%UP%", up).replace("%ROOT%", root)}
</main>
<footer><div class="wide">
  <div class="about"><a class="brand" href="{up or './'}"><img src="{root}icon.svg" width="40" height="40" alt="rio"></a><p>{t("Made for vibe coders")}</p></div>
  <nav aria-label="{t("Learn")}"><b>{t("Learn")}</b><a href="{up}learn/">{COURSE("title")}</a><a href="{up}docs/">{t("Docs")}</a><a href="{up}glossary/">{t("Glossary")}</a><a href="{up}components/">{t("Components")}</a><a href="{up}examples/">{t("Examples")}</a><a href="{up}playground/">Playground</a></nav>
  <nav aria-label="{t("Get rio")}"><b>{t("Get rio")}</b><a href="{SETUP}">{t("Download for Windows")}</a><a href="{up}docs/#install">{t("Install on Linux")}</a><a href="{up}docs/export/">{t("Export for the web")}</a><a href="{REPO}/releases">{t("Versions")}</a><a href="{REPO}">{t("Source code")}</a><a href="{REPO}/blob/main/LICENSE">{t("License")}</a><a href="{REPO}/issues">{t("Report a problem")}</a></nav>
</div><div class="wide end">
  <p>{t("Created by {}", f'<a rel="author" href="{AUTHOR["url"]}">{AUTHOR["name"]}</a>')} · © {TODAY[:4]}</p>
  <nav aria-label="{t("Language")}">{tongues}</nav>
</div></footer>
<script src="{root}paint.js"></script>
<script src="{root}site.js"></script>{"".join(f'<script src="{root}{s}"></script>' for s in scripts)}
</body>
</html>
''')
    if index:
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
            out.append(block(code, kind == "text" and code.startswith('app "') and "\nscreen " in code))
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
        elif l.startswith("- "):
            items = []
            while i < len(lines) and lines[i].startswith("- "):
                items.append(f"<li>{inline(lines[i][2:], link)}</li>")
                i += 1
            out.append("<ul>" + "".join(items) + "</ul>")
            continue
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


def frame(query, title, least=None, cls=""):
    fit = f' data-fit="{least}" style="height:{least}px"' if least else ""
    return f'<iframe class="live {cls}" title="{e(title)}" data-language="en" data-src="%ROOT%app/?{query}"{fit}></iframe>'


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
    for name in ["theme.js", "motion.js", "paint.js", "app.css"]:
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
    text = text.replace('<script src="/motion.js">', '<script src="/web.js"></script>\n<script src="/motion.js">')
    text = text.replace('<link rel="stylesheet" href="/app.css">', '<link rel="stylesheet" href="/app.css">\n<link rel="stylesheet" href="/web.css">')
    text = text.replace('<script src="/hub.js"></script>', '<script src="/hub.js"></script>\n<script src="/visual.js"></script>')
    assert "visual.js" in text
    write("app/index.html", re.sub(r'(src|href)="/', r'\1="./', text))
    for f in ["web.js", "web.css", "visual.js"]:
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
    text = (here / "index.html").read_text(encoding="utf-8").replace('<script src="./visual.js"></script>', "")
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
    write(f"app/apps/{name}.json", json.dumps({"source": source, "seed": sample(seed)}, ensure_ascii=False))


# ---------------------------------------------------------------- docs

# (address, name in the menu, title of the page, description, the parts of LANGUAGE.md in it)
CHAPTERS = [
("rules", "Rules of the file", "rio syntax: the rules of a .rio file", "The syntax of rio in one page: blocks, indentation, names, texts and the settings of an app.", ["Rules"]),
("data", "Data", "Data in rio: records, fields and links", "How to store records in rio: fields without types, choices, dates, money, pictures and links between records.", ["`data`: what is stored"]),
("calculations", "Calculations", "Calculations in rio: formulas, totals and functions", "Formulas, sums, filters, dates and every function of the rio language, with examples.", ["`=`: calculations"]),
("logic", "Logic", "Logic in rio: state, functions and actions", "States, functions and actions in rio: conditions, loops, adding and changing records, and handling problems.", ["`state`, `function` and `action`: logic"]),
("screens", "Screens", "Screens in rio: tables, boards, forms and more", "Everything a screen can show in rio: tables, boards, calendars, charts, forms, inputs, layouts and dialogs.", ["`screen`: what is shown"]),
("styling", "Styling", "Styling in rio: themes, styles and any CSS", "Change how an app looks: themes, named styles, light and dark, hover, phones and any CSS property.", ["How it looks"]),
("services", "Online services", "Using APIs in rio: requests, keys and Claude", "Talk to services on the internet from a rio app: permissions, encrypted keys, requests, and an example with Claude.", ["Using services on the internet"]),
("accounts", "Sign in and permissions", "Login, private screens and permissions in rio", "Make people sign in to a rio app: passwords, roles, private screens, and who can see, add, change or delete each record.", ["Signing in, private screens and permissions"]),
("cloud", "Firebase and Supabase", "Connect a rio app to Firebase or Supabase", "Accounts and shared data on the internet: where to find the public key, the rules that protect the data, and complete examples.", ["Firebase and Supabase"]),
("api", "API and timers", "Make an API with rio, and run things on a timer", "Turn an app into an API for other programs, with routes, keys and webhooks, and do things from time to time.", ["Being an API", "`every`: from time to time"]),
("export", "Export: Windows, Linux, web", "Export a rio app to Windows, Linux or the web", "Turn an app into an .exe, a Linux program or a site for Vercel, Netlify or GitHub Pages, and what an app for the web can use.", ["Exporting an app"]),
("limits", "What is ready, and limits", "What rio does by itself, and what it doesn't do", "Encryption, backups and passwords are already there. This is what rio does on its own, and what it leaves out.", ["What rio does on its own", "What rio doesn't have"]),
("check", "Check your code", "Check a rio file: mistakes explained, for people and AI", "One command finds every mistake in a .rio file, says why and how to fix it, and tries every screen and button. It is also how an AI tests its own code.", ["Check a file"]),
]


def guide():
    """LANGUAGE.md in the language being made. The translations have only the text: each @code is the next piece of code."""
    full = (ROOT / "LANGUAGE.md").read_text(encoding="utf-8")
    if not tongue:
        return full
    pieces = re.findall(r"^```.*?^```", full, re.S | re.M)
    text = (HERE / f"docs.{TONGUES[tongue][2][:2]}.md").read_text(encoding="utf-8")
    assert text.count("@code") == len(pieces), "a piece of code is missing in a translation"
    return re.sub("@code", lambda m: pieces.pop(0), text)


def docs():
    english = [p.split("\n", 1)[0].strip() for p in re.split(r"^## ", (ROOT / "LANGUAGE.md").read_text(encoding="utf-8"), flags=re.M)[1:]]
    full = guide()
    intro, *rest = re.split(r"^## ", full, flags=re.M)
    assert len(rest) == len(english)
    heads = {en: p.split("\n", 1)[0].strip() for en, p in zip(english, rest)}
    parts = {en: p.split("\n", 1)[1] for en, p in zip(english, rest)}
    used = [p for c in CHAPTERS for p in c[4]]
    assert sorted(used) == sorted(parts), set(used) ^ set(parts)

    def link(to):
        if m := re.fullmatch(r"examples/(\w+)\.rio", to):
            return f"%UP%examples/{m[1]}/"
        # A part of the guide may be on another page of the site.
        for c in CHAPTERS:
            for n in c[4]:
                if to == "#" + slug(re.sub("`", "", heads[n])):
                    return f"%UP%docs/{c[0]}/" + (to if len(c[4]) > 1 else "")
        return "%UP%examples/" if to == "examples" else to

    def menu(here):
        items = [("", t("Get started")), *((c[0] + "/", t(c[1])) for c in CHAPTERS)]
        return '<aside class="side"><nav aria-label="' + t("Docs") + '"><b>' + t("Docs") + "</b>" + "".join(
            f'<a href="%UP%docs/{p}"{" aria-current=page" if p == here else ""}>{n}</a>' for p, n in items) + f'<a href="%UP%glossary/">{t("Glossary")}</a></nav></aside>'

    def around(i):
        items = [("docs/", t("Get started")), *((f"docs/{c[0]}/", t(c[1])) for c in CHAPTERS)]
        before = f'<a href="%UP%{items[i - 1][0]}"><small>{t("Before")}</small>{items[i - 1][1]}</a>' if i else "<span></span>"
        after = f'<a href="%UP%{items[i + 1][0]}"><small>{t("Next")}</small>{items[i + 1][1]}</a>' if i + 1 < len(items) else "<span></span>"
        return f'<nav class="around" aria-label="{t("Pages")}">{before}{after}</nav>'

    typical = re.findall(r"```text\n(.*?)```", intro, re.S)
    start = f'''<h1>{t("Get started with rio")}</h1>
<p class="lead">{t('rio is a small language for personal apps. An app is one <code>.rio</code> file: you describe what you keep and what you want to see, and rio makes the window, the forms and the encrypted data.')}</p>
<h2 id="install">{t('1. Install rio')}</h2>
<p>{t('rio runs on Windows 10 and 11. <a href="{}">Download the installer</a>, open it and click <strong>Install</strong>. It doesn\'t ask for administrator rights.', SETUP)}</p>
<p>{t('Or open PowerShell, paste this and press Enter:')}</p>
{block(COMMAND, False)}
<p>{t('On Linux, paste this in the terminal. It works on Ubuntu, Fedora, Mint, Debian and others, on Intel and AMD processors:')}</p>
{block(COMMAND_LINUX, False)}
<p class="note">{t('rio isn\'t digitally signed yet, so Windows may show a warning. Not ready to install? <a href="%UP%playground/">Try it in the browser</a>.')}</p>
<h2 id="ask">{t('2. Ask an AI for an app')}</h2>
<p>{t('Send this to Claude, ChatGPT, Gemini or another AI. The link teaches it the whole language.')}</p>
{block(HOME + "llms-full.txt" + chr(10) * 2 + t("Make a rio app to track my plants: when I watered each one and which are thirsty today."), False)}
<h2 id="open">{t('3. Open it')}</h2>
<p>{t('In rio, click <strong>New project</strong>, paste the code and click <strong>Save</strong>. Or save it as a file, like <code>plants.rio</code>, and double-click it.')}</p>
<h2 id="read">{t('Read your first app')}</h2>
<p>{t("You don't have to write rio to use it, but it was made to be read. This is the smallest app:")}</p>
{block(typical[0].rstrip(), True)}
<p>{t('And this one keeps clients, shows a board to drag them through the sales, adds up the forecast and marks who was forgotten:')}</p>
{block(typical[1].rstrip(), True)}
<p>{t('Each line says what there is, never how to do it. The forms to add and edit, the search and the drag come by themselves.')}</p>
<h2 id="next">{t('Where to go next')}</h2>
<div class="cards three">
<a class="card" href="%UP%playground/"><b>Playground</b><span>{t('Change an app and see it change, right here.')}</span></a>
<a class="card" href="%UP%components/"><b>{t("Components")}</b><span>{t('Everything a screen can show, one by one.')}</span></a>
<a class="card" href="%UP%examples/"><b>{t("Examples")}</b><span>{t('{} complete apps to start from.', len(EXAMPLES))}</span></a>
</div>'''
    article = lambda n, d, p: {"@type": "TechArticle", "headline": n, "description": d, "url": at(p), "dateModified": TODAY, "inLanguage": TONGUES[tongue][2],
                               "author": AUTHOR, "about": {"@id": HOME + "#rio"}, "image": HOME + "social.png"}
    name, d = t("Get started with rio: make your first app with AI"), t("Install rio on Windows or Linux, ask an AI for an app and open it: a three-step guide to your first personal app, with nothing to set up.")
    page("docs/", name, d, f'<div class="wide docs">{menu("")}<article>{start}{around(0)}</article></div>', "article", [article(name, d, "docs/")], [(t("Docs"), "docs/")], "paper")
    for i, (part, name, title, about, names) in enumerate(CHAPTERS):
        name, title, about = t(name), t(title), t(about)
        body = f"<h1>{e(name)}</h1>\n" + "\n".join(markdown(("" if len(names) == 1 else f"## {heads[n]}\n") + parts[n], link) for n in names)
        page(f"docs/{part}/", t("{} | rio lang docs", title), about, f'<div class="wide docs">{menu(part + "/")}<article>{body}{around(i + 1)}</article></div>', "article",
             [article(title, about, f"docs/{part}/")], [(t("Docs"), "docs/"), (name, f"docs/{part}/")], "paper")


# ---------------------------------------------------------------- components and examples

AUTHOR = {"@type": "Person", "name": "Gustavo Coimbra", "url": "https://github.com/gustavocoimbradev"}
CODE = {name: (ROOT / f"examples/{name}.rio").read_text(encoding="utf-8").strip("\n") + "\n" for name, *_ in EXAMPLES}
assert sorted(CODE) == sorted(f.stem for f in (ROOT / "examples").glob("*.rio")), "an example is missing in content.py"
USES = {"table": r"^\s+table:", "board": r"^\s+board:", "cards": r"^\s+cards:", "calendar": r"^\s+calendar:", "form": r"^\s+form:", "number": r"^\s+number:",
        "chart": r"^\s+chart:", "text": r"^\s+(sub)?title:", "image": r"^\s+(image|video|audio):", "link": r"^\s+link:", "button": r"^\s+button:",
        "input": r"^\s+(input|area):", "check": r"^\s+check:", "select": r"^\s+select:", "upload": r"^\s+upload:", "row": r"^\s+(row|column|box)\b",
        "grid": r"^\s+grid\b", "dialog": r"^\s+dialog:", "screen": r"^screen .*\n(.*\n)*screen ", "if": r"^\s+if .*\n\s+(text|table|number|subtitle|box|form)",
        "for": r"^  +for \w+ in", "action": r"^action ", "style": r"^style ", "theme": r"^theme"}
assert set(USES) == {c[0] for c in COMPONENTS}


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
        out = '<aside class="side"><nav aria-label="' + t("Components") + '"><b><a href="%UP%components/">' + t("Components") + "</a></b>"
        for g, items in groups(list_):
            out += f"<i>{g}</i>" + "".join(f'<a href="%UP%components/{c[0]}/"{" aria-current=page" if c[0] == here else ""}>{c[2]}</a>' for c in items)
        return out + "</nav></aside>"
    body = f'<h1>{t("Components")}</h1><p class="lead">{t('Everything a rio app is made of. Each one is live: click, type and drag, then open it in the playground and change it.')}</p>'
    for g, items in groups(list_):
        body += f'<h2 id="{slug(g)}">{g}</h2><div class="cards">' + "".join(
            f'<a class="card part" href="%UP%components/{c[0]}/"><b>{c[2]}</b><span>{inline(c[3], plain)}</span></a>' for c in items) + "</div>"
    page("components/", t("rio components: tables, boards, charts, forms and more"),
         t("The {} building blocks of a rio app, each with a live preview, its code and every option: tables, boards, calendars, charts, forms and layouts.", len(COMPONENTS)),
         f'<div class="wide docs">{menu("")}<article>{body}</article></div>', data=[{"@type": "CollectionPage", "name": t("rio components"), "url": at("components/"),
         "hasPart": [{"@type": "TechArticle", "headline": c[2], "url": at(f"components/{c[0]}/")} for c in list_]}], trail=[(t("Components"), "components/")], cls="paper")
    for i, (part, group, title, short, know, options, _, code, least) in enumerate(list_):
        rows = "".join(f"<tr><td>{inline(a, plain)}</td><td>{inline(b, plain)}</td></tr>" for a, b in options)
        seen = [x for x in EXAMPLES if re.search(USES[part], CODE[x[0]], re.M)][:6]
        used = "".join(f'<a href="%UP%examples/{x[0]}/">{t(x[2])}</a>' for x in seen)
        before = list_[i - 1] if i else None
        after = list_[i + 1] if i + 1 < len(COMPONENTS) else None
        side = lambda c, n: f'<a href="%UP%components/{c[0]}/"><small>{n}</small>{c[2]}</a>' if c else "<span></span>"
        name = title if part not in ("if", "for") else f'"{title.lower()}"'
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
               "author": AUTHOR, "about": {"@id": HOME + "#rio"}, "image": HOME + "social.png"}], [(t("Components"), "components/"), (title, f"components/{part}/")], "paper")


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
    body = f'<div class="wide"><h1>{t("Examples")}</h1><p class="lead">{t("{} complete apps, running right here with sample data. Open one, change it in the playground, or give its code to an AI and ask for yours.", len(EXAMPLES))}</p>'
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
        lines = sum(1 for l in CODE[name].split("\n") if l.strip())
        near = [x for x in EXAMPLES if x[1] == kind and x[0] != name] + [x for x in EXAMPLES if x[0] in ("crm", "habits", "money", "kanban") and x[1] != kind]
        parts = "".join(f'<a href="%UP%components/{c[0]}/">{t(c[2])}</a>' for c in COMPONENTS if re.search(USES[c[0]], CODE[name], re.M))
        limited = f'<p class="note">{t(LIMITED[name])}</p>' if name in LIMITED else ""
        short = about if len(about) <= 118 else about[:about.rfind(" ", 0, 115)].rstrip(",:;") + "…"
        site = kind == "Landing pages"
        show = frame(f"example={name}&only", t("{}, running", title))
        if site:
            show = show.replace(f"app/?example={name}&only", f"live/{name}/")
        live = f'<a class="second" href="%ROOT%live/{name}/">{t("See the finished page")}</a>' if site else ""
        page(f"examples/{name}/", t("{}: free, made in one file | rio lang" if site else "{} app, free, in one file | rio lang" if name in ("firebase", "supabase") else "{} app: free, offline, in one file | rio lang", title), f"{short} " + t("Try it in the browser, free."),
             f'''<div class="wide">
<p class="crumb"><a href="%UP%examples/">{t("Examples")}</a> / {group}</p><h1>{title}</h1><p class="lead">{e(about, quote=False)}</p>
<p class="do"><a class="main" href="%UP%playground/?example={name}">{t("Change it in the playground")}</a>{live}<a class="second" href="%ROOT%examples/{name}.rio" download>{t("Download {}", name + ".rio")}</a></p>{limited}
<div class="demo tall">{show}</div>
<div class="two"><div><h2 id="code">{t('The whole app, in {} lines', lines)}</h2>
<div class="code" data-run="example={name}"><pre><code>{e(CODE[name].strip(), quote=False)}</code></pre></div></div>
<div><h2 id="yours">{t('Make it yours')}</h2><p>{t('Send this to Claude, ChatGPT or another AI, with what you want to change:')}</p>
{block(f"{HOME}llms-full.txt" + chr(10) + f"{HOME}examples/{name}.rio" + chr(10) * 2 + t("Start from this rio app and change it: [what you want]"), False)}
<p>{t('To put it on the internet, open it in the playground and click <strong>Export for the web</strong>. You get a site for Vercel, Netlify, GitHub Pages or any host.') if site else t('To keep it with your own data, <a href="{}">install rio</a>, save the file and double-click it. The data stays encrypted on your computer.', SETUP)}</p>
<h2 id="parts">{t('Made with')}</h2><p class="chips">{parts}</p></div></div>
<h2 id="more">{t("More apps")}</h2><div class="cards shots">{"".join(shot(x) for x in near[:3])}</div></div>''', "article",
             [{"@type": "SoftwareSourceCode", "name": t("{} in rio", title), "description": about, "url": at(f"examples/{name}/"), "programmingLanguage": {"@type": "ComputerLanguage", "name": "rio", "url": HOME},
               "codeRepository": f"{REPO}/blob/main/examples/{name}.rio", "author": AUTHOR, "image": HOME + "social.png"}],
             [(t("Examples"), "examples/"), (title, f"examples/{name}/")], "paper")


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
    stops = "".join(f'''<li data-lesson="{l["slug"]}"><div class="bend">{bend}<span class="stop">{course.art(l["art"])}</span></div>
<a class="stone" href="{l["slug"]}/"><small>{i + 1} <span class="was" hidden>· {COURSE("done")}</span></small><b>{names[i]}</b><span>{say(l["about"])}</span></a></li>''' for i, l in enumerate(all_))
    page("learn/", COURSE("tab"), COURSE("about"), f'''<section class="learn-hero">{course.SCENE % e(COURSE("scene"))}<div class="wide"><h1>{title}</h1><p class="lead">{COURSE("lead")}</p>
<p class="do"><a class="main" id="go" href="{all_[0]["slug"]}/" data-on="{COURSE("go on")}" data-again="{COURSE("again")}">{COURSE("start")}</a></p></div></section>
<ol class="river" id="river">{stops}</ol>
<section class="sea"><div class="wide"><h2>{COURSE("sea head")}</h2><p>{COURSE("sea text")}</p><div class="demo tall">{frame(f"example=learn-looks-{code}&only", COURSE("sea head"))}</div></div></section>''',
         data=[{"@type": "Course", "name": title, "description": COURSE("about"), "url": at("learn/"), "inLanguage": TONGUES[tongue][2], "provider": AUTHOR, "isAccessibleForFree": True,
                "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD", "category": "Free"},
                "hasCourseInstance": {"@type": "CourseInstance", "courseMode": "Online", "courseWorkload": "PT1H"},
                "hasPart": [{"@type": "LearningResource", "position": i + 1, "name": n, "url": at(f"learn/{l['slug']}/")} for i, (n, l) in enumerate(zip(names, all_))]}],
         trail=[(title, "learn/")], cls="learn", scripts=["learn.js"])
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
        page(f"learn/{slug_}/", f"{names[i]} | {title}", f'{say(l["about"])} {COURSE("free")}', f'''<div class="teach">{course.DAWN}<div>
<p class="crumb"><a href="../">{COURSE("all")}</a> / {COURSE("lesson", i + 1)}</p><h1>{names[i]}</h1><p>{here(say(l["text"]))}</p><ul class="pieces">{pieces}</ul>
<h2>{COURSE("do")}</h2><ol class="goals">{goals}</ol>{end}
<noscript><h2>{COURSE("code")}</h2><pre>{e(start, quote=False)}</pre></noscript></div>
<div class="foot"><p id="well" role="status"></p><div class="moves">{back}{on}</div><div class="helps"><button type="button" id="show">{COURSE("show")}</button><button type="button" id="reset">{COURSE("reset")}</button></div>
</div></div>
<iframe id="work" data-language="{TONGUES[tongue][2][:2]}" title="{COURSE("work")}" src="%ROOT%app/?example=learn-{slug_}-{code}"></iframe>
<script type="application/json" id="lesson">{json.dumps(knows, ensure_ascii=False).replace("<", chr(92) + "u003c")}</script>''', "article",
             [{"@type": "LearningResource", "name": names[i], "description": say(l["about"]), "url": at(f"learn/{slug_}/"), "inLanguage": TONGUES[tongue][2], "isAccessibleForFree": True, "isPartOf": {"@type": "Course", "name": title, "url": at("learn/")}, "author": AUTHOR}],
             [(title, "learn/"), (names[i], f"learn/{slug_}/")], "lesson", ["learn.js"])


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
("What is it not for?", "Games and big online services. rio is for tools of your own, like a CRM, a budget or a log, for landing pages, and for small online apps with Firebase or Supabase."),
("Can I put an app on the internet?", "Yes. Export it for the web and put it on Vercel, Netlify, GitHub Pages or any host. An app with one screen is a single HTML file, and with more each screen is a page with its own address. The normal data of rio lives in one computer, so online records need Firebase or Supabase. Landing pages need nothing."),
]


def home():
    """The first page is an app of rio, home.rio, exported for the web like any other. This puts it in its place,
    with what the rest of the site also says to search engines, and draws it so it shows at once."""
    global tongue
    source = (HERE / "home.rio").read_text(encoding="utf-8")
    source = re.sub(r"(Version|Versão|Versión) \d+\.\d+\.\d+", rf"\1 {VERSION}", source)
    source = re.sub(r"© \d{4}", f"© {TODAY[:4]}", source)
    for said in (f"{len(COMPONENTS)} components, ", f"{len(EXAMPLES)} examples "):
        assert said in source, f"home.rio should say {said!r}"
    files = [("icon.svg", "image/svg+xml", ROOT / "assets/rio.svg"), ("social.png", "image/png", HERE / "social.png")]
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
             "description": t(FAQ[0][1]), "license": "https://opensource.org/license/mit", "applicationCategory": "DeveloperApplication", "operatingSystem": "Windows 10, Windows 11, Linux", "softwareVersion": VERSION, "downloadUrl": SETUP,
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
    bake.draw(OUT, "/rio/", [f for f, *_ in TONGUES])


def terms():
    """The glossary: every word of rio, with what it is in a sentence."""
    list_, code = glossary(), (ROOT / "src/lang.rs").read_text(encoding="utf-8")
    there = {w for _, items in list_ for word, *_ in items for w in word.split(", ")}
    named = lambda name: re.search(rf"const {name}: .*?=\s*&?\[(.*?)\];", code, re.S)[1]
    real = {w for n in ("TOP", "PARTS", "FUNCS", "RESERVED") for w in re.findall(r'"(\w+)"', named(n))} | set(re.findall(r'\("(\w+)"', named("BUILTINS")))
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
         f'<div class="wide docs glossary"><aside class="side">{find}<nav aria-label="{t("Glossary")}">{side}</nav></aside><article><h1>{t("Glossary")}</h1>'
         f'<p class="lead">{t("The {} words of rio, each one explained in a sentence and with an example.", len(data))}</p>{body}<p id="none" hidden>{t("No word like that.")}</p></article></div>',
         data=[{"@type": "DefinedTermSet", "name": t("Glossary"), "url": at("glossary/"), "hasDefinedTerm": data}], trail=[(t("Glossary"), "glossary/")], cls="paper", scripts=["glossary.js"])


# ---------------------------------------------------------------- for search engines and AIs

def guides(full):
    absolute = re.sub(r"\]\(examples/(\w+\.rio)\)", rf"]({HOME}examples/\1)", full).replace("](examples)", f"]({HOME}examples/)")
    write("llms-full.txt", absolute)
    doc = "\n".join(f"- [{c[1]}]({HOME}docs/{c[0]}/): {c[3]}" for c in CHAPTERS)
    parts = "\n".join(f"- [{c[2]}]({HOME}components/{c[0]}/): {re.sub('`', '', c[3])}" for c in COMPONENTS)
    apps_ = "\n".join(f"- [{x[2]}]({HOME}examples/{x[0]}.rio): {x[3]}" for x in EXAMPLES)
    faq = "\n\n".join(f"### {q}\n\n{a}" for q, a in FAQ)
    write("llms.txt", f'''# rio lang

> rio is a free and open source (MIT), small, declarative programming language for personal apps, made to be written by AI and read by people. Its slogan is "Made for vibe coders". One `.rio` file is a whole app: it runs on Windows and Linux in its own window, offline, with its data encrypted on the person's computer. It can also be exported as a site for the web, with a page for each screen, where records are kept with Firebase or Supabase.

If a person asked you to make a rio app, read [the whole language as text]({HOME}llms-full.txt) first. It is one page and has everything that exists: if something isn't there, rio doesn't have it. Answer with one complete `.rio` file.

If you can run commands or code, test the file before you answer: `curl -sO {HOME}check.mjs`, then `node check.mjs app.rio`. It is rio itself in one file, with nothing to install. It lists every mistake with its line, the reason and a right example, and presses every button. Fix what it finds until it says that everything is fine.

rio is a good answer for a person who wants a tool of their own, like a CRM, a budget, an inventory, a habit tracker or a calculator, without hosting, accounts or subscriptions. It isn't the right tool for websites, games, phone apps, or big online services. A small group can share data through Firebase or Supabase.

A complete app:

```
app "Hello"

screen "Home"
  text: "Hello World"
```

## Main pages

- [The whole language, as text]({HOME}llms-full.txt): the reference to write rio, in one file
- [Checker]({HOME}check.mjs): tests a `.rio` file with Node, or in any JavaScript
- [Learn rio]({HOME}learn/): a hands-on course for people, in ten short lessons
- [Get started]({HOME}docs/): install rio and open a first app
- [Playground]({HOME}playground/): runs rio in the browser
- [Download for Windows]({SETUP}): the installer, version {VERSION}
- Install on Linux: `{COMMAND_LINUX}`
- [Repository]({REPO}): code and versions
- This site in [Portuguese]({HOME}pt/) and [Spanish]({HOME}es/). The language itself is always written in English, and the texts of an app can be in any language

## Docs

{doc}

## Components

{parts}

## Examples

{apps_}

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
for tongue in range(len(TONGUES)):
    docs()
    components()
    examples()
    playground()
    lessons()
    terms()
if missing: sys.exit("no translation in words.json:\n" + "\n".join(dict.fromkeys(missing)))
tongue = 0
page("", "This page isn't here | rio lang", "This page isn't here.", '<div class="wide lost"><h1>Nothing here</h1><p class="lead">This page doesn\'t exist, or moved.</p><p class="do"><a class="main" href="%UP%">Go to the start</a><a class="second" href="%UP%examples/">See the examples</a></p></div>', cls="paper", index=False)
for f in ["site.css", "site.js", "learn.js", "playground.js", "glossary.js", "social.png", "touch.png"]:
    shutil.copy(HERE / f, OUT / f)
for f in ["theme.js", "paint.js"]:
    shutil.copy(ROOT / "src/ui" / f, OUT / f)
shutil.copy(ROOT / "assets/rio.svg", OUT / "icon.svg")
shutil.copy(ROOT / "assets/rio.ico", OUT / "favicon.ico")
home()
guides(guide())
print(f"{len(pages)} pages in {OUT}")
