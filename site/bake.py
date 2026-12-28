"""Opens each page of a site made with rio in a browser, once, and keeps it as it was drawn.

So the page shows at once, and rio arrives later to make it work. Used as bake.draw(folder, pages).
"""
import base64, functools, hashlib, http.server, json, os, re, shutil, subprocess, tempfile, threading
from pathlib import Path

# Runs in the page. When it is drawn, it says how it looks and goes to the next one.
ASK = """<script>(async () => {
  while (!document.body.classList.contains("started") || !document.getElementById("main")._parts) await new Promise(r => setTimeout(r, 20));
  await document.fonts.ready;
  const next = await (await window.realFetch("/drawn", { method: "POST", body: JSON.stringify({ at: location.pathname, ...web.picture() }) })).text();
  if (next) location.href = next;
})();</script>"""
KEEP = "<script>window.realFetch = window.fetch.bind(window);</script>"
# Runs in the finished page, before it is seen.
THEME = """<script>(() => { let id = null; try { id = localStorage.getItem("theme"); } catch {} id = %s ?? id ?? "system";
document.documentElement.dataset.theme = id === "dark" || (id === "system" && matchMedia("(prefers-color-scheme: dark)").matches) ? "dark" : "light"; })();</script>"""
DARK = """<script>if (document.documentElement.dataset.theme === "dark") { const m = document.getElementById("main"), all = [m, ...m.querySelectorAll("*")];
for (const [i, ...v] of %s) ["data-on", "data-faint", "data-kept", "style"].forEach((n, k) => v[k] == null ? all[i].removeAttribute(n) : all[i].setAttribute(n, v[k])); }</script>"""


def browser():
    for name in (os.environ.get("CHROME"), "google-chrome", "chromium", "chromium-browser"):
        if name and shutil.which(name):
            return shutil.which(name)
    found = sorted(Path.home().glob(".cache/ms-playwright/chromium_headless_shell-*/*/*headless*shell"))
    if not found:
        raise SystemExit("bake.py needs Chrome or Chromium. Say where it is in CHROME.")
    return str(found[-1])


def draw(folder, root, pages):
    """`folder` is served at `root`, like /rio/. `pages` are addresses inside it: "", "pt/"."""
    folder, got, done = Path(folder), {}, threading.Event()
    left = list(pages)

    class Handler(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *a):
            pass

        def translate_path(self, path):
            path = path.split("?")[0].split("#")[0]
            return super().translate_path("/" + path[len(root):] if path.startswith(root) else "/nothing")

        def do_GET(self):
            page = self.path[len(root):]
            if self.path.startswith(root) and page in pages:
                text = (folder / page / "index.html").read_text(encoding="utf-8")
                text = text.replace("script-src 'self'", "script-src 'self' 'unsafe-inline'", 1)
                text = text.replace("<style>", KEEP + "<style>", 1) if "<style>" in text else text.replace("</head>", KEEP + "</head>", 1)
                text = text.replace("</body>", ASK + "</body>", 1).encode()
                self.send_response(200)
                self.send_header("Content-Type", "text/html; charset=utf-8")
                self.send_header("Content-Length", str(len(text)))
                self.end_headers()
                return self.wfile.write(text)
            super().do_GET()

        def do_POST(self):
            seen = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            page = seen["at"][len(root):]
            got[page] = seen
            left.remove(page)
            answer = (root + left[0] if left else "").encode()
            self.send_response(200)
            self.send_header("Content-Length", str(len(answer)))
            self.end_headers()
            self.wfile.write(answer)
            if not left:
                done.set()

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Handler, directory=str(folder)))
    # The browser leaves for the next page without waiting for all the files of this one.
    server.handle_error = lambda *a: None
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as home:
        # Without a sandbox only because the page is our own and the machines that build sites don't have one.
        run = subprocess.Popen([browser(), "--headless", "--no-sandbox", "--disable-gpu", "--remote-debugging-port=0", f"--user-data-dir={home}", "--window-size=1280,900",
                                f"http://localhost:{server.server_port}{root}{left[0]}"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            if not done.wait(60 + 10 * len(pages)):
                raise SystemExit(f"these pages were not drawn: {left}")
        finally:
            run.terminate()
            run.wait()
            server.shutdown()
    for page, seen in got.items():
        file = folder / page / "index.html"
        text = file.read_text(encoding="utf-8")
        safe = lambda s: s.replace("</", "<\\/")
        text, n = re.subn(r'<main id="main">.*?</main>', lambda m: seen["body"] + (DARK % safe(json.dumps(seen["dark"], ensure_ascii=False)) if seen["dark"] else ""), text, count=1, flags=re.S)
        assert n == 1, page
        if seen["tabs"]:
            text = re.sub(r'<nav id="tabs"[^>]*></nav>', lambda m: seen["tabs"], text, count=1)
        text = text.replace("<html ", f'<html style="{seen["root"].replace(chr(34), "&quot;")}" ', 1) if seen["root"] else text
        text = text.replace("</head>", THEME % json.dumps(seen["forced"]) + f'<style id="drawn">{seen["css"]}</style></head>', 1)
        # Only these scripts can run inside the page, known by what is in them.
        ours = [base64.b64encode(hashlib.sha256(s.encode()).digest()).decode() for s in re.findall(r"<script>(.*?)</script>", text, re.S)]
        text = text.replace("script-src 'self'", "script-src 'self' " + " ".join(f"'sha256-{h}'" for h in ours), 1)
        text = text.replace("<body>", f'<body class="{seen["cls"]}">', 1)
        file.write_text(text, encoding="utf-8")
