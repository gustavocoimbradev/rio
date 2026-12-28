"""The website on this computer, at http://localhost:3000. It is built again when a file changes, and the browser follows.

    python3 site/dev.py [port]
"""
import http.server, os, shutil, subprocess, sys, threading, time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MADE, SHOWN = ROOT / "target/site/dev-new", ROOT / "target/site/dev"
WATCHED = ["site", "src", "examples", "assets", "LANGUAGE.md", "Cargo.toml"]
WASM = ROOT / "target/site/wasm32-wasip1/release/rio_web.wasm"
HOT = b"""let now;
setInterval(async () => {
  try {
    const next = await (await fetch("/hot")).text();
    if (now && next !== now) location.reload();
    now = next;
  } catch { /* the server is starting again */ }
}, 700);"""
turn = 0
port = int(sys.argv[1]) if len(sys.argv) > 1 else 3000


def seen():
    files = [f for w in WATCHED for f in ([ROOT / w] if (ROOT / w).is_file() else (ROOT / w).rglob("*"))]
    return {f: f.stat().st_mtime_ns for f in files if f.is_file() and "__pycache__" not in f.parts and "target" not in f.relative_to(ROOT).parts}


def build(engine):
    """Only a build that worked is shown. The one before stays until then."""
    global turn
    start = time.time()
    if engine or not WASM.exists():
        if subprocess.run(["cargo", "build", "--release", "--quiet", "--target", "wasm32-wasip1", "--target-dir", str(ROOT / "target/site")], cwd=ROOT / "site/engine").returncode:
            return
    shutil.rmtree(MADE, ignore_errors=True)
    if subprocess.run([sys.executable, str(ROOT / "site/build.py"), str(WASM), str(MADE)], cwd=ROOT).returncode:
        return
    old = SHOWN.with_name("dev-old")
    shutil.rmtree(old, ignore_errors=True)
    if SHOWN.exists():
        SHOWN.rename(old)
    MADE.rename(SHOWN)
    shutil.rmtree(old, ignore_errors=True)
    turn = time.time_ns()
    print(f"shown after {time.time() - start:.0f}s", flush=True)


def watch():
    before = seen()
    build(True)
    while True:
        time.sleep(.5)
        now = seen()
        if now != before:
            # Whoever is saving many files gets one build.
            while (later := seen()) != now:
                now = later
                time.sleep(.5)
            changed = [f for f in now.keys() | before.keys() if now.get(f) != before.get(f)]
            before = now
            print("changed:", ", ".join(str(f.relative_to(ROOT)) for f in changed[:5]), flush=True)
            build(any(f.suffix in (".rs", ".toml", ".md") or f.name == "words.json" for f in changed))


class Handler(http.server.SimpleHTTPRequestHandler):
    def translate_path(self, path):
        return str(SHOWN / os.path.relpath(super().translate_path(path), Path.cwd()).removeprefix("rio").lstrip("/"))

    def say(self, body, kind):
        self.send_response(200)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        path = self.path.split("?")[0]
        if path == "/hot":
            return self.say(str(turn).encode(), "text/plain")
        if path == "/hot.js":
            return self.say(HOT, "text/javascript")
        if not path.startswith("/rio/"):
            self.send_response(302)
            self.send_header("Location", "/rio/")
            return self.end_headers()
        for _ in range(600):
            if SHOWN.exists():
                break
            time.sleep(.1)
        file = Path(self.translate_path(path))
        page = file / "index.html" if file.is_dir() else file
        if file.is_dir() and not path.endswith("/"):
            return super().do_GET()
        if not page.exists():
            page = SHOWN / "404.html"
        if page.suffix == ".html":
            text = page.read_bytes()
            # The apps inside a page follow it.
            return self.say(text if "/app/" in path else text.replace(b"</body>", b'<script src="/hot.js"></script></body>'), "text/html; charset=utf-8")
        super().do_GET()

    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def log_message(self, *a):
        pass


server = http.server.ThreadingHTTPServer(("127.0.0.1", port), Handler)
server.handle_error = lambda *a: None
threading.Thread(target=watch, daemon=True).start()
print(f"http://localhost:{port}", flush=True)
try:
    server.serve_forever()
except KeyboardInterrupt:
    pass
