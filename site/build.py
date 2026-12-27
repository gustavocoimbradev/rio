#!/usr/bin/env python3
"""Makes the website: python3 site/build.py <nyx_web.wasm> <folder>

The docs come from LANGUAGE.md, the examples from examples/, and the playground is the page of
Nyx itself with the engine in WebAssembly, so the site never says something the program doesn't do.
"""
import datetime, html, json, re, shutil, sys
from pathlib import Path

sys.dont_write_bytecode = True
from content import COMPONENTS, EXAMPLES, LIMITED

HERE = Path(__file__).parent
ROOT = HERE.parent
WASM, OUT = Path(sys.argv[1]), Path(sys.argv[2])
HOME = "https://gustavocoimbradev.github.io/nyx/"
REPO = "https://github.com/gustavocoimbradev/nyx"
SETUP = REPO + "/releases/latest/download/nyx.exe"
COMMAND = "irm https://raw.githubusercontent.com/gustavocoimbradev/nyx/main/install.ps1 | iex"
VERSION = re.search(r'^version = "(.+)"', (ROOT / "Cargo.toml").read_text(), re.M)[1]
TODAY = datetime.date.today().isoformat()
INDEXNOW = "5d0c1a7e93b24f6f8a417be2c96d30ff"
e = html.escape
pages = []


def write(path, text):
    to = OUT / path
    to.parent.mkdir(parents=True, exist_ok=True)
    to.write_text(text, encoding="utf-8")


def page(path, title, about, body, kind="website", data=(), trail=(), cls="", scripts=(), index=True):
    """One page. `path` is its folder, like "docs/data/", and "" is the home."""
    up = "../" * path.count("/") if index else "/nyx/"
    here = HOME + path
    assert len(about) <= 170, (path, len(about))
    graph = list(data)
    if trail:
        steps = [("Nyx", ""), *trail]
        graph.append({"@type": "BreadcrumbList", "itemListElement": [
            {"@type": "ListItem", "position": i + 1, "name": n, "item": HOME + p} for i, (n, p) in enumerate(steps)]})
    ld = json.dumps({"@context": "https://schema.org", "@graph": graph}, ensure_ascii=False).replace("<", "\\u003c")
    nav = [("Docs", "docs/"), ("Components", "components/"), ("Examples", "examples/"), ("Playground", "playground/")]
    links = "".join(f'<a href="{up}{p}"{" aria-current=page" if path.startswith(p) else ""}>{n}</a>' for n, p in nav)
    robots = "index, follow, max-image-preview:large, max-snippet:-1" if index else "noindex"
    write((path if index else "") + ("index.html" if index else "404.html"), f'''<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{e(title)}</title>
<meta name="description" content="{e(about)}">
<meta name="robots" content="{robots}">
<link rel="canonical" href="{here}">
<meta property="og:type" content="{kind}">
<meta property="og:site_name" content="Nyx">
<meta property="og:title" content="{e(title)}">
<meta property="og:description" content="{e(about)}">
<meta property="og:url" content="{here}">
<meta property="og:image" content="{HOME}social.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="Nyx. Made for vibe coders.">
<meta name="twitter:card" content="summary_large_image">
<meta name="theme-color" content="#3a3f86">
<link rel="icon" href="{up}icon.svg" type="image/svg+xml">
<link rel="icon" href="{up}favicon.ico" sizes="32x32">
<link rel="apple-touch-icon" href="{up}touch.png">
<link rel="alternate" type="text/plain" href="{up}llms.txt" title="Nyx for AI assistants">
<link rel="stylesheet" href="{up}site.css">
<script src="{up}theme.js"></script>
<script type="application/ld+json">{ld}</script>
</head>
<body class="{cls}" data-up="{up}">
<a class="skip" href="#main">Skip to the content</a>
<header class="top"><div class="wide">
  <a class="brand" href="{up or './'}"><img src="{up}icon.svg" width="30" height="30" alt="">Nyx</a>
  <nav aria-label="Site">{links}</nav>
  <button id="look" type="button" aria-label="Light or dark"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zm0 2v14a7 7 0 0 1 0-14z"/></svg></button>
  <a class="hub" href="{REPO}">GitHub</a>
  <a class="get" href="{SETUP}">Download</a>
</div></header>
<main id="main">
{body.replace("%UP%", up)}
</main>
<footer><div class="wide">
  <div><a class="brand" href="{up or './'}"><img src="{up}icon.svg" width="26" height="26" alt="">Nyx</a><p>Made for vibe coders.</p></div>
  <nav aria-label="Learn"><b>Learn</b><a href="{up}docs/">Docs</a><a href="{up}components/">Components</a><a href="{up}examples/">Examples</a><a href="{up}playground/">Playground</a></nav>
  <nav aria-label="Get Nyx"><b>Get Nyx</b><a href="{SETUP}">Download for Windows</a><a href="{REPO}/releases">Versions</a><a href="{REPO}">GitHub</a></nav>
  <nav aria-label="For AI"><b>For AI</b><a href="{up}llms.txt">llms.txt</a><a href="{up}llms-full.txt">The whole language, as text</a></nav>
</div></footer>
<script src="{up}paint.js"></script>
<script src="{up}site.js"></script>{"".join(f'<script src="{up}{s}"></script>' for s in scripts)}
</body>
</html>
''')
    if index:
        pages.append(path)


# ---------------------------------------------------------------- texts

def inline(text, link):
    keep = []

    def code(m):
        keep.append(f"<code>{e(m[1])}</code>")
        return f"\0{len(keep) - 1}\0"
    text = e(re.sub(r"`([^`]+)`", code, text), quote=False)
    text = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", lambda m: f'<a href="{link(m[2])}">{m[1]}</a>', text)
    text = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", text)
    text = re.sub(r"(?<![\"=>])https://github\.com/gustavocoimbradev/nyx(?![/\w])", f'<a href="{REPO}">{REPO[8:]}</a>', text)
    return re.sub(r"\0(\d+)\0", lambda m: keep[int(m[1])], text)


def slug(text):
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
    return f'<iframe class="live {cls}" title="{e(title)}" data-src="%UP%app/?{query}"{fit}></iframe>'


# ---------------------------------------------------------------- the playground: the page of Nyx itself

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
    take("hub.js", ('"/icon.svg"', '"icon.svg"', 1))
    take("editor.js", ("if (!native && dirty()) e.preventDefault();", "", 1))
    take("app.js", ('"/icon.svg"', '"icon.svg"', 1), ("? `/file/${encodeURIComponent(v.slice(FILE.length))}`", "? web.place(`/file/${encodeURIComponent(v.slice(FILE.length))}`)", 1),
         ("S.permission?.answer === null && !wondered", "S.permission?.answer === null && !wondered && !web.quiet", 1))
    take("parts.js", ("media(n) {\n", "media(n) {\n    n = { ...n, src: web.place(n.src) };\n", 1))
    policy = ("default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self' https:; img-src 'self' data: blob: https:; "
              "media-src blob: https:; object-src 'none'; frame-src 'none'; base-uri 'none'; form-action 'none'")
    text = (ui / "index.html").read_text(encoding="utf-8")
    text, n = re.subn(r'(<meta http-equiv="Content-Security-Policy" content=")[^"]+', lambda m: m[1] + policy, text)
    assert n == 1
    text = text.replace('<script src="/assistant.js"></script>\n', "").replace("<title>", '<meta name="robots" content="noindex">\n<title>')
    text = text.replace('<script src="/motion.js">', '<script src="/web.js"></script>\n<script src="/motion.js">')
    text = text.replace('<link rel="stylesheet" href="/app.css">', '<link rel="stylesheet" href="/app.css">\n<link rel="stylesheet" href="/web.css">')
    write("app/index.html", re.sub(r'(src|href)="/', r'\1="./', text))
    for f in ["web.js", "web.css"]:
        shutil.copy(HERE / f, to / f)
    shutil.copy(ROOT / "assets/nyx.svg", to / "icon.svg")
    shutil.copy(WASM, to / "nyx.wasm")


def apps(name, source, seed):
    write(f"app/apps/{name}.json", json.dumps({"source": source, "seed": sample(seed)}, ensure_ascii=False))


# ---------------------------------------------------------------- docs

# (address, name in the menu, title of the page, description, the parts of LANGUAGE.md in it)
CHAPTERS = [
("rules", "Rules of the file", "Nyx syntax: the rules of a .nyx file", "The syntax of Nyx in one page: blocks, indentation, names, texts and the settings of an app.", ["Rules"]),
("data", "Data", "Data in Nyx: records, fields and links", "How to store records in Nyx: fields without types, choices, dates, money, pictures and links between records.", ["`data`: what is stored"]),
("calculations", "Calculations", "Calculations in Nyx: formulas, totals and functions", "Formulas, sums, filters, dates and every function of the Nyx language, with examples.", ["`=`: calculations"]),
("logic", "Logic", "Logic in Nyx: state, functions and actions", "States, functions and actions in Nyx: conditions, loops, adding and changing records, and handling problems.", ["`state`, `function` and `action`: logic"]),
("screens", "Screens", "Screens in Nyx: tables, boards, forms and more", "Everything a screen can show in Nyx: tables, boards, calendars, charts, forms, inputs, layouts and dialogs.", ["`screen`: what is shown"]),
("styling", "Styling", "Styling in Nyx: themes, styles and any CSS", "Change how an app looks: themes, named styles, light and dark, hover, phones and any CSS property.", ["How it looks"]),
("services", "Online services", "Using APIs in Nyx: requests, keys and Claude", "Talk to services on the internet from a Nyx app: permissions, encrypted keys, requests, and an example with Claude.", ["Using services on the internet"]),
("api", "API and timers", "Make an API with Nyx, and run things on a timer", "Turn an app into an API for other programs, with routes, keys and webhooks, and do things from time to time.", ["Being an API", "`every`: from time to time"]),
("limits", "What is ready, and limits", "What Nyx does by itself, and what it doesn't do", "Encryption, backups and passwords are already there. This is what Nyx does on its own, and what it leaves out.", ["What Nyx does on its own", "What Nyx doesn't have", "Check a file"]),
]


def docs():
    full = (ROOT / "LANGUAGE.md").read_text(encoding="utf-8")
    intro, *rest = re.split(r"^## ", full, flags=re.M)
    parts = {p.split("\n", 1)[0].strip(): p.split("\n", 1)[1] for p in rest}
    used = [p for c in CHAPTERS for p in c[4]]
    assert sorted(used) == sorted(parts), set(used) ^ set(parts)

    def link(to):
        if m := re.fullmatch(r"examples/(\w+)\.nyx", to):
            return f"%UP%examples/{m[1]}/"
        return "%UP%examples/" if to == "examples" else to

    def menu(here):
        items = [("", "Get started"), *((c[0] + "/", c[1]) for c in CHAPTERS)]
        return '<aside class="side"><nav aria-label="Docs"><b>Docs</b>' + "".join(
            f'<a href="%UP%docs/{p}"{" aria-current=page" if p == here else ""}>{n}</a>' for p, n in items) + "</nav></aside>"

    def around(i):
        items = [("docs/", "Get started"), *((f"docs/{c[0]}/", c[1]) for c in CHAPTERS)]
        before = f'<a href="%UP%{items[i - 1][0]}"><small>Before</small>{items[i - 1][1]}</a>' if i else "<span></span>"
        after = f'<a href="%UP%{items[i + 1][0]}"><small>Next</small>{items[i + 1][1]}</a>' if i + 1 < len(items) else "<span></span>"
        return f'<nav class="around" aria-label="Pages">{before}{after}</nav>'

    typical = re.findall(r"```text\n(.*?)```", intro, re.S)
    start = f'''<h1>Get started with Nyx</h1>
<p class="lead">Nyx is a small language for personal apps. An app is one <code>.nyx</code> file: you describe what you keep and what you want to see, and Nyx makes the window, the forms and the encrypted data.</p>
<h2 id="install">1. Install Nyx</h2>
<p>Nyx runs on Windows 10 and 11. <a href="{SETUP}">Download the installer</a>, open it and click <strong>Install</strong>. It doesn't ask for administrator rights.</p>
<p>Or open PowerShell, paste this and press Enter:</p>
{block(COMMAND, False)}
<p class="note">Nyx isn't digitally signed yet, so Windows may show a warning. Not ready to install? <a href="%UP%playground/">Try it in the browser</a>.</p>
<h2 id="ask">2. Ask an AI for an app</h2>
<p>Send this to Claude, ChatGPT, Gemini or another AI. The link teaches it the whole language.</p>
{block(HOME + "llms-full.txt" + chr(10) * 2 + "Make a Nyx app to track my plants: when I watered each one and which are thirsty today.", False)}
<h2 id="open">3. Open it</h2>
<p>In Nyx, click <strong>New project</strong>, paste the code and click <strong>Save</strong>. Or save it as a file, like <code>plants.nyx</code>, and double-click it.</p>
<h2 id="read">Read your first app</h2>
<p>You don't have to write Nyx to use it, but it was made to be read. This is the smallest app:</p>
{block(typical[0].rstrip(), True)}
<p>And this one keeps clients, shows a board to drag them through the sales, adds up the forecast and marks who was forgotten:</p>
{block(typical[1].rstrip(), True)}
<p>Each line says what there is, never how to do it. The forms to add and edit, the search and the drag come by themselves.</p>
<h2 id="next">Where to go next</h2>
<div class="cards three">
<a class="card" href="%UP%playground/"><b>Playground</b><span>Change an app and see it change, right here.</span></a>
<a class="card" href="%UP%components/"><b>Components</b><span>Everything a screen can show, one by one.</span></a>
<a class="card" href="%UP%examples/"><b>Examples</b><span>{len(EXAMPLES)} complete apps to start from.</span></a>
</div>'''
    article = lambda t, d, p: {"@type": "TechArticle", "headline": t, "description": d, "url": HOME + p, "dateModified": TODAY, "inLanguage": "en",
                               "author": AUTHOR, "about": {"@id": HOME + "#nyx"}, "image": HOME + "social.png"}
    t, d = "Get started with Nyx: make your first app with AI", "Install Nyx on Windows, ask an AI for an app and open it: a three-step guide to your first personal app, with nothing to set up."
    page("docs/", t, d, f'<div class="wide docs">{menu("")}<article>{start}{around(0)}</article></div>', "article", [article(t, d, "docs/")], [("Docs", "docs/")], "paper")
    for i, (at, name, title, about, names) in enumerate(CHAPTERS):
        body = f"<h1>{e(name)}</h1>\n" + "\n".join(markdown(("" if len(names) == 1 else f"## {n}\n") + parts[n], link) for n in names)
        page(f"docs/{at}/", f"{title} | Nyx docs", about, f'<div class="wide docs">{menu(at + "/")}<article>{body}{around(i + 1)}</article></div>', "article",
             [article(title, about, f"docs/{at}/")], [("Docs", "docs/"), (name, f"docs/{at}/")], "paper")
    return full


# ---------------------------------------------------------------- components and examples

AUTHOR = {"@type": "Person", "name": "Gustavo Coimbra", "url": "https://github.com/gustavocoimbradev"}
CODE = {name: (ROOT / f"examples/{name}.nyx").read_text(encoding="utf-8").strip("\n") + "\n" for name, *_ in EXAMPLES}
assert sorted(CODE) == sorted(f.stem for f in (ROOT / "examples").glob("*.nyx")), "an example is missing in content.py"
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
    plain = lambda t: t
    for c in COMPONENTS:
        apps(f"part-{c[0]}", c[7], c[6])

    def menu(here):
        out = '<aside class="side"><nav aria-label="Components"><b><a href="%UP%components/">Components</a></b>'
        for g, items in groups(COMPONENTS):
            out += f"<i>{g}</i>" + "".join(f'<a href="%UP%components/{c[0]}/"{" aria-current=page" if c[0] == here else ""}>{c[2]}</a>' for c in items)
        return out + "</nav></aside>"
    body = f'<h1>Components</h1><p class="lead">Everything a Nyx app is made of. Each one is live: click, type and drag, then open it in the playground and change it.</p>'
    for g, items in groups(COMPONENTS):
        body += f'<h2 id="{slug(g)}">{g}</h2><div class="cards">' + "".join(
            f'<a class="card part" href="%UP%components/{c[0]}/"><b>{c[2]}</b><span>{inline(c[3], plain)}</span></a>' for c in items) + "</div>"
    page("components/", "Nyx components: tables, boards, charts, forms and more",
         f"The {len(COMPONENTS)} building blocks of a Nyx app, each with a live preview, its code and every option: tables, boards, calendars, charts, forms and layouts.",
         f'<div class="wide docs">{menu("")}<article>{body}</article></div>', data=[{"@type": "CollectionPage", "name": "Nyx components", "url": HOME + "components/",
         "hasPart": [{"@type": "TechArticle", "headline": c[2], "url": f"{HOME}components/{c[0]}/"} for c in COMPONENTS]}], trail=[("Components", "components/")], cls="paper")
    for i, (at, group, title, short, know, options, _, code, least) in enumerate(COMPONENTS):
        rows = "".join(f"<tr><td>{inline(a, plain)}</td><td>{inline(b, plain)}</td></tr>" for a, b in options)
        seen = [x for x in EXAMPLES if re.search(USES[at], CODE[x[0]], re.M)][:6]
        used = "".join(f'<a href="%UP%examples/{x[0]}/">{x[2]}</a>' for x in seen)
        before = COMPONENTS[i - 1] if i else None
        after = COMPONENTS[i + 1] if i + 1 < len(COMPONENTS) else None
        side = lambda c, n: f'<a href="%UP%components/{c[0]}/"><small>{n}</small>{c[2]}</a>' if c else "<span></span>"
        name = title if at not in ("if", "for") else f'"{title.lower()}"'
        page(f"components/{at}/", f"{title} | Nyx components", f"{re.sub('`', '', short)} See it live, copy the code and read every option of {name.lower()} in the Nyx language."[:168],
             f'''<div class="wide docs">{menu(at)}<article>
<p class="crumb">{group}</p><h1>{title}</h1><p class="lead">{inline(short, plain)}</p>
<div class="demo">{frame(f"part={at}&only", f"{title}: live preview", least)}</div>
<div class="code" data-run="part={at}"><pre><code>{e(code.strip(), quote=False)}</code></pre></div>
<h2 id="how">How it works</h2><p>{inline(know, plain)}</p>
<h2 id="options">Options</h2><div class="table"><table><thead><tr><th>Write</th><th>To get</th></tr></thead><tbody>{rows}</tbody></table></div>
{f'<h2 id="examples">Apps that use it</h2><p class="chips">{used}</p>' if used else ""}
<nav class="around" aria-label="Pages">{side(before, "Before")}{side(after, "Next")}</nav></article></div>''', "article",
             [{"@type": "TechArticle", "headline": f"{title} in Nyx", "description": re.sub("`", "", short), "url": f"{HOME}components/{at}/", "dateModified": TODAY,
               "author": AUTHOR, "about": {"@id": HOME + "#nyx"}, "image": HOME + "social.png"}], [("Components", "components/"), (title, f"components/{at}/")], "paper")


def shot(x):
    return f'''<a class="card shot" href="%UP%examples/{x[0]}/"><span class="view">{frame(f"example={x[0]}&only&quiet", x[2] + ": preview", cls="small").replace("<iframe", '<iframe tabindex="-1" aria-hidden="true"')}</span><b>{x[2]}</b><span>{e(x[3], quote=False)}</span></a>'''


def examples():
    for name, _, _, _, seed in EXAMPLES:
        apps(name, CODE[name], seed)
        write(f"examples/{name}.nyx", CODE[name])
    order = ["Business", "Money", "Personal", "Home", "Health", "Design", "Online services", "First steps"]
    body = f'<div class="wide"><h1>Examples</h1><p class="lead">{len(EXAMPLES)} complete apps, running right here with sample data. Open one, change it in the playground, or give its code to an AI and ask for yours.</p>'
    body += '<p class="chips">' + "".join(f'<a href="#{slug(g)}">{g}</a>' for g in order) + "</p>"
    by = dict(groups(EXAMPLES))
    assert set(order) == set(by)
    for g in order:
        body += f'<h2 id="{slug(g)}">{g}</h2><div class="cards shots">' + "".join(shot(x) for x in by[g]) + "</div>"
    page("examples/", f"{len(EXAMPLES)} free app examples made with Nyx: CRM, budget, habits and more",
         f"{len(EXAMPLES)} free apps to use, copy and change: CRM, budget, habit tracker, inventory, kanban and more. Each one is a single file you can try in the browser.",
         body + "</div>", data=[{"@type": "ItemList", "name": "Apps made with Nyx", "numberOfItems": len(EXAMPLES), "itemListElement": [
             {"@type": "ListItem", "position": i + 1, "name": x[2], "url": f"{HOME}examples/{x[0]}/"} for i, x in enumerate(EXAMPLES)]}], trail=[("Examples", "examples/")], cls="paper")
    for name, group, title, about, _ in EXAMPLES:
        lines = sum(1 for l in CODE[name].split("\n") if l.strip())
        near = [x for x in EXAMPLES if x[1] == group and x[0] != name] + [x for x in EXAMPLES if x[0] in ("crm", "habits", "money", "kanban") and x[1] != group]
        parts = "".join(f'<a href="%UP%components/{c[0]}/">{c[2]}</a>' for c in COMPONENTS if re.search(USES[c[0]], CODE[name], re.M))
        limited = f'<p class="note">{LIMITED[name]}</p>' if name in LIMITED else ""
        short = about if len(about) <= 118 else about[:about.rfind(" ", 0, 115)].rstrip(",:;") + "…"
        page(f"examples/{name}/", f"{title} app: free, offline, in one file | Nyx", f"{short} Try it in the browser, free.",
             f'''<div class="wide">
<p class="crumb"><a href="%UP%examples/">Examples</a> / {group}</p><h1>{title}</h1><p class="lead">{e(about, quote=False)}</p>
<p class="do"><a class="main" href="%UP%playground/?example={name}">Change it in the playground</a><a class="second" href="%UP%examples/{name}.nyx" download>Download {name}.nyx</a></p>{limited}
<div class="demo tall">{frame(f"example={name}&only", f"{title}, running")}</div>
<div class="two"><div><h2 id="code">The whole app, in {lines} lines</h2>
<div class="code" data-run="example={name}"><pre><code>{e(CODE[name].strip(), quote=False)}</code></pre></div></div>
<div><h2 id="yours">Make it yours</h2><p>Send this to Claude, ChatGPT or another AI, with what you want to change:</p>
{block(f"{HOME}llms-full.txt" + chr(10) + f"{HOME}examples/{name}.nyx" + chr(10) * 2 + "Start from this Nyx app and change it: {{ what you want }}", False)}
<p>To keep it with your own data, <a href="{SETUP}">install Nyx</a>, save the file and double-click it. The data stays encrypted on your computer.</p>
<h2 id="parts">Made with</h2><p class="chips">{parts}</p></div></div>
<h2 id="more">More apps</h2><div class="cards shots">{"".join(shot(x) for x in near[:3])}</div></div>''', "article",
             [{"@type": "SoftwareSourceCode", "name": f"{title} in Nyx", "description": about, "url": f"{HOME}examples/{name}/", "programmingLanguage": {"@type": "ComputerLanguage", "name": "Nyx", "url": HOME},
               "codeRepository": f"{REPO}/blob/main/examples/{name}.nyx", "author": AUTHOR, "image": HOME + "social.png"}],
             [("Examples", "examples/"), (title, f"examples/{name}/")], "paper")


def playground():
    names = "".join(f'<optgroup label="{g}">' + "".join(f'<option value="{x[0]}">{x[2]}</option>' for x in items) + "</optgroup>" for g, items in groups(EXAMPLES))
    page("playground/", "Nyx playground: write an app and see it run in your browser", "Write Nyx code and watch the app change as you type. The real language, running in your browser, with nothing to install and nothing sent anywhere.",
         f'''<div class="bar"><h1>Playground</h1><label>Start from <select id="pick"><option value="">An empty app</option>{names}</select></label>
<span class="note">What you type stays in this page and is gone when it closes.</span>
<span class="tools"><button type="button" id="share">Copy a link</button><button type="button" id="save">Download the .nyx</button></span></div>
<iframe id="play" title="Nyx, with the code and the app" allow="clipboard-write"></iframe>
<noscript><p class="wide">The playground needs JavaScript. The <a href="%UP%examples/">examples</a> can be read without it.</p></noscript>''',
         data=[{"@type": "WebApplication", "name": "Nyx playground", "url": HOME + "playground/", "applicationCategory": "DeveloperApplication", "operatingSystem": "Any",
                "browserRequirements": "Requires JavaScript and WebAssembly", "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"}, "author": AUTHOR}],
         trail=[("Playground", "playground/")], cls="playing", scripts=["playground.js"])


# ---------------------------------------------------------------- home

FAQ = [
("What is Nyx?", "Nyx is a small programming language for personal apps, made to be written by AI and read by people. One .nyx file describes what an app keeps and shows, and Nyx runs it on your computer in its own window, with the data encrypted."),
("What is vibe coding, and why a language for it?", "Vibe coding is making software by telling an AI what you want. With common languages the AI writes thousands of lines, and you are left with a project to install, host and fix. In Nyx a whole app takes a few dozen lines, so there is less for the AI to get wrong and you can read what it did."),
("Do I need to know how to program?", "No. You ask an AI for the app, paste what it gives you and save. When you want a change, ask again, or change the line yourself and see the app follow."),
("Which AI can write Nyx?", "Any that can read a link or a long text: Claude, ChatGPT, Gemini and others. Send it the page llms-full.txt of this site, which has the whole language, together with what you want."),
("Is it free?", "Yes. Nyx is free to download and use, with no account and no subscription."),
("Where is my data?", "On your computer, in an encrypted file that only opens there. Nyx has no server. An app only talks to the internet if its code lists the address and you allow it."),
("Which systems does it run on?", "The program runs on Windows 10 and 11. The playground on this site works in any recent browser."),
("Can I share an app I made?", "Yes. Send the .nyx file, or turn the app into a Windows program that opens without installing Nyx. Your data never goes along."),
("What is it not for?", "Games, apps for many people sharing the same data over the internet, and websites. Nyx is for tools of your own: a CRM, a budget, a log, a calculator."),
]


def home():
    shown = [("crm", "CRM"), ("habits", "Habits"), ("money", "Budget"), ("kanban", "Kanban"), ("landing", "Any layout")]
    tabs = "".join(f'<button type="button" data-app="{n}" aria-pressed="{"true" if i == 0 else "false"}">{t}</button>' for i, (n, t) in enumerate(shown))
    faq = "".join(f"<details><summary>{e(q, quote=False)}</summary><p>{e(a, quote=False)}</p></details>" for q, a in FAQ)
    pick = {x[0]: x for x in EXAMPLES}
    first = next(c for c in COMPONENTS if c[0] == "board")
    small = '''app "Plants"

data plant
  name, waterings
  every_days: number
  last_watered = last(waterings.date)
  thirsty = today - last_watered >= every_days

data watering
  date

screen "Today"
  cards: plant(name, last_watered)
  highlight: thirsty'''
    body = f'''<section class="hero"><div class="wide">
<p class="over">The Nyx programming language</p>
<h1>Made for vibe coders</h1>
<p class="lead">Tell an AI what you need and get a real app: one small file, on your computer, with your data encrypted. No servers, no setup, no subscription.</p>
<p class="do"><a class="main" href="{SETUP}">Download for Windows</a><a class="second" href="%UP%playground/">Try it in the browser</a></p>
<p class="fine">Free. Windows 10 and 11. Version {VERSION}.</p>
<div class="stage"><div class="tabs" role="group" aria-label="App to show">{tabs}</div>
<iframe id="stage" class="live" title="Nyx, with the code and the app side by side" data-src="%UP%app/?example=crm"></iframe></div>
<p class="fine">This is Nyx itself, running in this page. Change the code on the left.</p>
</div></section>

<section class="wide"><h2>From a sentence to an app</h2>
<ol class="steps"><li><b>Say it</b><p>Tell Claude, ChatGPT or any AI what you need, with a link that teaches it Nyx.</p></li>
<li><b>Save it</b><p>Paste what it gives you in Nyx. It is one file, short enough to read.</p></li>
<li><b>Use it</b><p>Double-click it. It opens in its own window, like any program.</p></li></ol>
{block(HOME + "llms-full.txt" + chr(10) * 2 + "Make a Nyx app to track my plants: when I watered each one and which are thirsty today.", False)}</section>

<section class="wide split"><div><h2>You can read what the AI wrote</h2>
<p>Each line says what there is, not how to do it. The window, the forms, the search and the storage come by themselves, so an app is a page long, and a wrong line is easy to spot.</p>
<p>When something is off, Nyx says which line and why, in words that you, or the AI, can act on.</p>
<p><a href="%UP%docs/">Learn the language</a></p></div>
<div class="code" data-run><pre><code>{e(small, quote=False)}</code></pre></div></section>

<section class="wide split"><div class="demo">{frame("part=board&only", "A board, running", first[8])}</div>
<div><h2>{len(COMPONENTS)} components, already good looking</h2><p>Tables, boards, calendars, charts and forms, in light and dark. Drag a card in this one. And any layout that CSS can make is there when you want it.</p>
<p class="chips">{"".join(f'<a href="%UP%components/{c[0]}/">{c[2]}</a>' for c in COMPONENTS[:12])}</p><p><a href="%UP%components/">See all the components</a></p></div></section>

<section class="wide"><h2>Yours, for real</h2><dl class="facts">
<div><dt>Encrypted</dt><dd>The data only opens on the computer and for the person that created it.</dd></div>
<div><dt>Offline</dt><dd>There is no server behind it. Your apps keep working without internet.</dd></div>
<div><dt>Asks first</dt><dd>An app only reaches the addresses in its code, and only after you allow them.</dd></div>
<div><dt>Easy to share</dt><dd>Send the file, or turn the app into a program for someone who doesn't have Nyx.</dd></div></dl></section>

<section class="wide"><h2>Start from an app that works</h2><p>{len(EXAMPLES)} examples to use as they are, or to hand to an AI and ask for changes.</p>
<div class="cards shots">{"".join(shot(pick[n]) for n in ("money", "inventory", "appointments", "plants", "workouts", "calculator"))}</div>
<p><a href="%UP%examples/">See all the examples</a></p></section>

<section class="wide faq"><h2 id="questions">Questions</h2>{faq}</section>

<section class="last"><div class="wide"><h2>What will you make first?</h2>
<p class="do"><a class="main" href="{SETUP}">Download for Windows</a><a class="second" href="%UP%playground/">Open the playground</a></p>
<p>Or paste this in PowerShell:</p>{block(COMMAND, False)}
<p class="fine">Nyx isn't digitally signed yet, so Windows may show a warning.</p></div></section>'''
    data = [
        {"@type": "WebSite", "@id": HOME + "#site", "name": "Nyx", "alternateName": ["Nyx language", "Nyx programming language"], "url": HOME, "inLanguage": "en", "publisher": AUTHOR},
        {"@type": ["SoftwareApplication", "ComputerLanguage"], "@id": HOME + "#nyx", "name": "Nyx", "alternateName": "Nyx programming language", "url": HOME, "slogan": "Made for vibe coders",
         "description": FAQ[0][1], "applicationCategory": "DeveloperApplication", "operatingSystem": "Windows 10, Windows 11", "softwareVersion": VERSION, "downloadUrl": SETUP,
         "image": HOME + "social.png", "sameAs": [REPO], "author": AUTHOR, "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"}},
        {"@type": "FAQPage", "mainEntity": [{"@type": "Question", "name": q, "acceptedAnswer": {"@type": "Answer", "text": a}} for q, a in FAQ]},
    ]
    page("", "Nyx: the programming language made for vibe coders", "Nyx is a free, small language for personal apps written by AI. Describe what you need, save one file, and it runs on your computer with encrypted data.",
         body, data=data, cls="home", scripts=["home.js"])


# ---------------------------------------------------------------- for search engines and AIs

def guides(full):
    absolute = re.sub(r"\]\(examples/(\w+\.nyx)\)", rf"]({HOME}examples/\1)", full).replace("](examples)", f"]({HOME}examples/)")
    write("llms-full.txt", absolute)
    doc = "\n".join(f"- [{c[1]}]({HOME}docs/{c[0]}/): {c[3]}" for c in CHAPTERS)
    parts = "\n".join(f"- [{c[2]}]({HOME}components/{c[0]}/): {re.sub('`', '', c[3])}" for c in COMPONENTS)
    apps_ = "\n".join(f"- [{x[2]}]({HOME}examples/{x[0]}.nyx): {x[3]}" for x in EXAMPLES)
    faq = "\n\n".join(f"### {q}\n\n{a}" for q, a in FAQ)
    write("llms.txt", f'''# Nyx

> Nyx is a free, small, declarative programming language for personal apps, made to be written by AI and read by people. Its slogan is "Made for vibe coders". One `.nyx` file is a whole app: it runs on Windows in its own window, offline, with its data encrypted on the person's computer.

If a person asked you to make a Nyx app, read [the whole language as text]({HOME}llms-full.txt) first. It is one page and has everything that exists: if something isn't there, Nyx doesn't have it. Answer with one complete `.nyx` file.

Nyx is a good answer for a person who wants a tool of their own, like a CRM, a budget, an inventory, a habit tracker or a calculator, without hosting, accounts or subscriptions. It isn't the right tool for websites, games, phone apps, or many people sharing the same data online.

A complete app:

```
app "Hello"

screen "Home"
  text: "Hello World"
```

## Main pages

- [The whole language, as text]({HOME}llms-full.txt): the reference to write Nyx, in one file
- [Get started]({HOME}docs/): install Nyx and open a first app
- [Playground]({HOME}playground/): runs Nyx in the browser
- [Download for Windows]({SETUP}): the installer, version {VERSION}
- [Repository]({REPO}): code and versions

## Docs

{doc}

## Components

{parts}

## Examples

{apps_}

## Questions

{faq}
''')
    write("sitemap.xml", '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n' + "".join(
        f"  <url><loc>{HOME}{p}</loc><lastmod>{TODAY}</lastmod></url>\n" for p in pages) + "</urlset>\n")
    write("robots.txt", f"User-agent: *\nAllow: /\n\nSitemap: {HOME}sitemap.xml\n")
    write(f"{INDEXNOW}.txt", INDEXNOW)


if OUT.exists():
    assert (OUT / "app/nyx.wasm").exists() or not any(OUT.iterdir()), f"{OUT} has something else in it"
    shutil.rmtree(OUT)
app()
home()
full = docs()
components()
examples()
playground()
page("", "This page isn't here | Nyx", "This page isn't here.", '<div class="wide lost"><h1>Nothing here</h1><p class="lead">This page doesn\'t exist, or moved.</p><p class="do"><a class="main" href="%UP%">Go to the start</a><a class="second" href="%UP%examples/">See the examples</a></p></div>', cls="paper", index=False)
guides(full)
for f in ["site.css", "site.js", "home.js", "playground.js", "social.png", "touch.png"]:
    shutil.copy(HERE / f, OUT / f)
for f in ["theme.js", "paint.js"]:
    shutil.copy(ROOT / "src/ui" / f, OUT / f)
shutil.copy(ROOT / "assets/nyx.svg", OUT / "icon.svg")
shutil.copy(ROOT / "assets/nyx.ico", OUT / "favicon.ico")
print(f"{len(pages)} pages in {OUT}")
