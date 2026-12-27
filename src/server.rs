//! Answers everything the page asks for, from the app's own window or from a browser.

use crate::ai;
use crate::api;
use crate::home;
use crate::hub;
use crate::lang::{self, App};
use crate::net;
use crate::program::Bundle;
use crate::run::{Host, Kept, Run};
use crate::screen;
use crate::session::{deep, lock, Handle, Session};
use crate::value::{number, Value, FILE};
use crate::vault::{self, Key, Tag};
use serde_json::{json, Value as Json};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use tiny_http::{Header, Method, Request, Response, Server};
use zeroize::Zeroizing;

const PAGE: &str = include_str!("ui/index.html");
const FILES: [(&str, &str, &str); 8] = [
    ("/app.css", "text/css; charset=utf-8", include_str!("ui/app.css")),
    ("/theme.js", SCRIPT, include_str!("ui/theme.js")),
    ("/app.js", SCRIPT, include_str!("ui/app.js")),
    ("/parts.js", SCRIPT, include_str!("ui/parts.js")),
    ("/motion.js", SCRIPT, include_str!("ui/motion.js")),
    ("/editor.js", SCRIPT, include_str!("ui/editor.js")),
    ("/assistant.js", SCRIPT, include_str!("ui/assistant.js")),
    ("/hub.js", SCRIPT, include_str!("ui/hub.js")),
];
const SCRIPT: &str = "text/javascript; charset=utf-8";
const ICON: &str = include_str!("../assets/nyx.svg");
const SITE: &str = "https://github.com/gustavocoimbradev/nyx";
const LIMIT: u64 = 20_000_000;
const FILE_LIMIT: u64 = 500_000_000;

pub fn listen(port: Option<u16>) -> Result<(Server, u16), String> {
    let tries: Vec<u16> = port.map_or_else(|| (4321..4341).collect(), |p| vec![p]);
    for p in &tries {
        if let Ok(s) = Server::http(("127.0.0.1", *p)) {
            return Ok((s, *p));
        }
    }
    Err(format!("Port {} is in use. Try another one with --port.", tries[0]))
}

/// An app file and what came out of it: a session, or the problem that prevented one.
pub struct Opened {
    file: PathBuf,
    source: String,
    bundle: Option<Bundle>,
    /// The data in use, kept while the code is changed, renamed or broken for a moment.
    data: Option<(PathBuf, Option<Key>)>,
    session: Result<Arc<Session>, String>,
    /// A copy on its way in or out.
    pub parcel: Option<Vec<u8>>,
    /// No app yet: the person is choosing or creating one.
    hub: bool,
    /// A project that was just created opens with its code showing.
    fresh: bool,
    /// Code being tried in the editor: the app shows it, the file doesn't have it yet.
    draft: Option<String>,
    /// How the data knows its app: by the code that is saved, not by what is being tried.
    kept: Option<Tag>,
}

impl Opened {
    pub fn new(file: PathBuf) -> Result<Opened, String> {
        let source = load(&file).map_err(|e| format!("Could not read {}: {e}", file.display()))?;
        let o = Opened::with(file, source, None);
        hub::remember(&o.file, &o.title());
        Ok(o)
    }

    /// Nyx with no app open.
    pub fn hub() -> Opened {
        let mut o = Opened::empty(PathBuf::new(), String::new(), None);
        o.hub = true;
        o
    }

    pub fn is_hub(&self) -> bool {
        self.hub
    }

    /// Opening on the screen that offers to install Nyx.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn installing(&self) -> bool {
        self.hub && hub::install::needed()
    }

    /// The name for the list of projects: the app's, or the file's while the code has a problem.
    fn title(&self) -> String {
        match &self.session {
            Ok(s) => s.app.name.clone(),
            Err(_) => self.file.file_stem().unwrap_or_default().to_string_lossy().into_owned(),
        }
    }

    /// An app that travels inside the program itself.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn embedded(program: PathBuf, bundle: Bundle) -> Opened {
        Opened::with(program, bundle.source.clone(), Some(bundle))
    }

    fn empty(file: PathBuf, source: String, bundle: Option<Bundle>) -> Opened {
        let session = Err(String::new());
        let (draft, kept) = (None, None);
        Opened { file, source, bundle, data: None, session, parcel: None, hub: false, fresh: false, draft, kept }
    }

    fn with(file: PathBuf, source: String, bundle: Option<Bundle>) -> Opened {
        let mut o = Opened::empty(file, source, bundle);
        o.start();
        o
    }

    fn tag(&self, app: &App) -> Tag {
        match &self.bundle {
            Some(b) => home::program_origin(&app.name, &b.id, &self.source),
            None => home::origin(&app.name, &self.file, &self.source),
        }
    }

    fn start(&mut self) {
        let trying = self.draft.is_some();
        let code = self.draft.as_deref().unwrap_or(&self.source);
        let app = read(&self.file, code);
        let tag = app.as_ref().ok().map(|app| match &self.kept {
            Some(kept) if trying => kept.clone(),
            _ => self.tag(app),
        });
        if !trying {
            self.kept = tag.clone().or(self.kept.take());
        }
        self.session = app.and_then(|app| {
            let tag = tag.expect("an app that was read has a tag");
            match &self.data {
                Some((path, key)) => Session::again(home::folder()?, app, tag, path, key.clone()),
                None => Session::start(home::folder()?, app, tag),
            }
        });
        // What runs by itself, like timers and the API, runs only from code that was saved.
        if let (Ok(s), false) = (&self.session, trying) {
            api::start(s);
        }
    }

    /// Starts the app again with other code, on the same data.
    fn restart(&mut self) {
        if let Ok(s) = &self.session {
            self.data = s.data().or(self.data.take());
            // The old one has to stop before the new one starts.
            *lock(&s.services) = None;
        }
        self.session = Err(String::new());
        self.start();
    }

    /// Follows changes made to the file while the app is open.
    fn refresh(&mut self) {
        if self.bundle.is_some() || self.hub {
            return;
        }
        // While the file is away, the app keeps working as it was.
        let Ok(source) = load(&self.file) else { return };
        if source == self.source {
            return;
        }
        self.source = source;
        // What is being tried in the editor stays on the screen until it is saved or dropped.
        if self.draft.is_none() {
            self.restart();
        }
    }

    /// Shows the app as the code in the editor has it, without saving anything.
    fn preview(&mut self, source: &str) -> Result<Json, String> {
        if self.bundle.is_some() || self.hub {
            return Err("There is no code to change here.".into());
        }
        if let Err(e) = lang::parse(source) {
            // Code that doesn't work yet leaves the app as it was.
            return Ok(json!({ "problem": { "line": e.line, "message": e.message } }));
        }
        self.refresh();
        let draft = (source != self.source).then(|| source.to_string());
        if draft != self.draft || self.session.is_err() {
            self.draft = draft;
            self.restart();
        }
        Ok(json!({ "problem": null }))
    }

    /// The code for the editor, always as it is in the file now. An editor that starts has nothing being tried.
    fn code(&mut self) -> Json {
        self.refresh();
        let dropped = self.draft.take().is_some();
        if dropped {
            self.restart();
        }
        let name = self.file.file_name().unwrap_or_default().to_string_lossy().into_owned();
        json!({ "source": self.source, "revision": home::fingerprint(&self.source), "name": name, "dropped": dropped })
    }

    /// Saves the code, unless the file is no longer what the person was editing.
    fn write(&mut self, source: &str, base: &str, force: bool) -> Result<Json, String> {
        if self.bundle.is_some() {
            return Err("This app is inside a program and can't be changed.".into());
        }
        if self.hub {
            return Err("Open an app first.".into());
        }
        let now = std::fs::read_to_string(&self.file).ok();
        if !force && now.as_deref().map(clean).is_some_and(|n| n != base) {
            return Ok(json!({ "conflict": true }));
        }
        let windows_lines = now.is_some_and(|n| n.contains("\r\n"));
        let text = if windows_lines { source.replace('\n', "\r\n") } else { source.to_string() };
        std::fs::write(&self.file, text).map_err(|e| format!("Could not save {}: {e}", self.file.display()))?;
        // The app starts again from the file, as saved code does.
        self.draft = None;
        self.source = clean(source);
        self.restart();
        // The list of projects follows the name the app has now.
        if let Ok(app) = lang::parse(source) {
            hub::remember(&self.file, &app.name);
        }
        Ok(json!({ "revision": home::fingerprint(source) }))
    }

    /// What a program to share has to carry: the code and its pictures, never the data or keys.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn to_share(&mut self) -> Result<Bundle, String> {
        self.refresh();
        let s = self.session()?;
        // The same id every time, so a new version finds the data of the one before.
        let id = s.store(|s| match s.note("program") {
            Some(id) => Ok(id),
            None => {
                let id = uuid::Uuid::new_v4().to_string();
                s.set_note("program", &id)?;
                Ok(id)
            }
        })?;
        let mut assets = BTreeMap::new();
        for name in &s.app.assets {
            let bytes = self.asset(name).ok_or_else(|| format!("The file {name} isn't next to the app."))?;
            assets.insert(name.clone(), bytes);
        }
        Ok(Bundle { id, source: self.source.clone(), assets })
    }

    /// A file that sits next to the app, only if the app mentions it.
    fn asset(&self, name: &str) -> Option<Vec<u8>> {
        if let Some(b) = &self.bundle {
            return b.assets.get(name).cloned();
        }
        if !self.session.as_ref().ok()?.app.assets.contains(name) {
            return None;
        }
        let folder = std::fs::canonicalize(&self.file).ok()?.parent()?.to_path_buf();
        let path = std::fs::canonicalize(folder.join(name)).ok()?;
        path.starts_with(&folder).then(|| std::fs::read(path).ok())?
    }

    pub fn name(&self) -> String {
        self.session.as_ref().map_or_else(|_| "Nyx".into(), |s| s.app.name.clone())
    }
    pub fn session(&self) -> Result<Arc<Session>, String> {
        self.session.clone()
    }
}

/// The code with plain line endings, however the file was written.
fn clean(text: &str) -> String {
    text.trim_start_matches('\u{feff}').replace("\r\n", "\n")
}

fn load(file: &Path) -> std::io::Result<String> {
    std::fs::read_to_string(file).map(|t| clean(&t))
}

/// Reads a program, explaining what is wrong in words a person or an AI can act on.
pub fn read(file: &Path, source: &str) -> Result<App, String> {
    lang::parse(source).map_err(|e| {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        let text = source.lines().nth(e.line - 1).unwrap_or("").trim();
        format!("{name}, line {}: {}\n\n  {text}", e.line, e.message)
    })
}

// ---------------------------------------------------------------- asking and answering

/// What the page asks, whatever the way it came.
#[derive(Default)]
pub struct Ask {
    pub get: bool,
    /// The address with what comes after "?".
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Ask {
    fn header(&self, name: &str) -> &str {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map_or("", |(_, v)| v)
    }
}

pub struct Reply {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

const JSON: &str = "application/json; charset=utf-8";

fn reply(status: u16, kind: &str, body: Vec<u8>) -> Reply {
    let headers = vec![
        ("Content-Type", kind.to_string()),
        ("Cache-Control", "no-store".into()),
        ("X-Content-Type-Options", "nosniff".into()),
        ("X-Frame-Options", "DENY".into()),
        ("Referrer-Policy", "no-referrer".into()),
        ("Cross-Origin-Resource-Policy", "same-origin".into()),
    ];
    Reply { status, headers, body }
}

fn error(status: u16, message: &str) -> Reply {
    reply(status, JSON, json!({ "error": message }).to_string().into_bytes())
}

fn fine(j: Json) -> Reply {
    reply(200, JSON, j.to_string().into_bytes())
}

/// Answers the browser until the program is stopped. Only this computer can reach it.
pub fn run(server: Server, port: u16, opened: Arc<Mutex<Opened>>) {
    for mut req in server.incoming_requests() {
        let opened = opened.clone();
        std::thread::spawn(move || {
            let done = answer(&mut req, port, &opened);
            let mut res = Response::from_data(done.body).with_status_code(done.status);
            for (k, v) in done.headers {
                res.add_header(Header::from_bytes(k, v).expect("valid header"));
            }
            let _ = req.respond(res);
        });
    }
}

fn answer(req: &mut Request, port: u16, opened: &Mutex<Opened>) -> Reply {
    let headers: Vec<(String, String)> =
        req.headers().iter().map(|h| (h.field.to_string(), h.value.to_string())).collect();
    let mut ask = Ask { get: *req.method() == Method::Get, path: req.url().to_string(), headers, body: vec![] };
    // Other websites open in the same browser must not be able to read or change the data.
    let local = [format!("localhost:{port}"), format!("127.0.0.1:{port}")];
    if !local.iter().any(|l| l == ask.header("Host")) {
        return error(403, "Open the app at its localhost address.");
    }
    if !ask.get && (*req.method() != Method::Post || ask.header("X-Nyx").is_empty()) {
        return error(403, "This request did not come from the app.");
    }
    let large = ask.path.starts_with("/api/upload") || ask.path == "/api/parcel";
    let limit = if large { FILE_LIMIT } else { LIMIT };
    match req.as_reader().take(limit + 1).read_to_end(&mut ask.body) {
        Ok(n) if n as u64 > limit => return error(413, "This is too large."),
        Ok(_) => {}
        Err(_) => return error(400, "Could not read the request."),
    }
    respond(opened, &ask)
}

/// Everything the page can ask for.
pub fn respond(opened: &Mutex<Opened>, ask: &Ask) -> Reply {
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| deep(|| route(opened, ask))));
    done.unwrap_or_else(|_| error(500, "Nyx had a problem with this. Your data is safe."))
}

fn route(opened: &Mutex<Opened>, ask: &Ask) -> Reply {
    let (path, query) = ask.path.split_once('?').unwrap_or((&ask.path, ""));
    if ask.get {
        return page(opened, ask, path);
    }
    let session = || lock(opened).session();
    let body = || serde_json::from_slice::<Json>(&ask.body).map(Zeroing).map_err(|_| "Could not read the request.".to_string());
    let json = |r: Result<Json, String>| r.map_or_else(|m| error(400, &m), fine);
    let text = |b: &Json, n: &str| b[n].as_str().map(String::from).ok_or_else(|| "Something is missing in this request.".to_string());
    if let Some(what) = path.strip_prefix("/api/hub/") {
        return json(body().and_then(|b| start(opened, what, &b)));
    }
    if let Some(what) = path.strip_prefix("/api/ai/") {
        return json(body().and_then(|b| assistant(opened, what, &b)));
    }
    if lock(opened).hub {
        vault_language(ask);
        return fine(hub::state());
    }
    // These don't change what is on the screen.
    match path {
        // A program made to share shows only its app.
        "/api/source" => {
            let mut o = lock(opened);
            return match o.bundle {
                Some(_) => json(Err("This app is inside a program and can't be changed.".into())),
                None => fine(o.code()),
            };
        }
        "/api/draft" => return json(body().and_then(|b| lock(opened).preview(&text(&b, "source")?))),
        "/api/write" => {
            return json(body().and_then(|b| lock(opened).write(&text(&b, "source")?, &text(&b, "base")?, b["force"] == true)))
        }
        "/api/news" => {
            return json(session().map(|s| {
                let seen = body().ok().and_then(|b| b["log"].as_u64()).unwrap_or(0);
                let logs: Vec<Json> = lock(&s.logs).iter().filter(|l| l.0 > seen).map(|l| json!([l.0, l.1])).collect();
                json!({ "changes": s.changes.load(Ordering::Relaxed), "log": logs })
            }))
        }
        "/api/upload" => {
            return json(session().and_then(|s| {
                let name = match net::read_form(query).key("name") {
                    Some(Value::Text(n)) => n.chars().take(200).collect(),
                    _ => "file".to_string(),
                };
                let kind = ask.header("Content-Type").split(';').next().unwrap_or("").to_string();
                let id = s.keep(Kept { name, kind, bytes: ask.body.clone() })?;
                Ok(json!({ "file": format!("{FILE}{id}") }))
            }))
        }
        "/api/key" => return json(session().and_then(|s| Ok(json!({ "key": s.api_key(body()?["renew"] == true)? })))),
        // A copy leaves already locked, and comes in still locked.
        "/api/export" => {
            let made = body().and_then(|b| {
                let password = Zeroizing::new(text(&b, "password")?);
                vault::check_new(&password)?;
                let s = session()?;
                let plain = s.store(|x| x.copy(&s.app.name))?;
                vault::lock_copy(&plain, &password)
            });
            return match made {
                Ok(bytes) if ask.header("X-Window") == "1" => {
                    lock(opened).parcel = Some(bytes);
                    fine(json!({ "ready": true }))
                }
                Ok(bytes) => reply(200, "application/octet-stream", bytes),
                Err(m) => error(400, &m),
            };
        }
        "/api/parcel" => {
            lock(opened).parcel = Some(ask.body.clone());
            return fine(json!({ "ready": true }));
        }
        _ => {}
    }
    if path == "/api/state" {
        lock(opened).refresh();
        vault_language(ask);
    }
    let session = session();
    let done = match &session {
        Ok(s) => act(opened, s, path, &ask.body),
        Err(_) => Ok(json!({})),
    };
    match done.and_then(|mut extra| {
        let mut j = match &session {
            Ok(s) => state(s, ask)?,
            Err(problem) => json!({ "problem": problem }),
        };
        let mut o = lock(opened);
        if path == "/api/state" && std::mem::take(&mut o.fresh) {
            j["fresh"] = json!(true);
        }
        j["version"] = json!(env!("CARGO_PKG_VERSION"));
        j["program"] = json!(o.bundle.is_some());
        j["revision"] = json!(home::fingerprint(&o.source));
        for (k, v) in extra.as_object_mut().into_iter().flatten() {
            j[k] = v.take();
        }
        Ok(j)
    }) {
        Ok(j) => fine(j),
        Err(m) => error(400, &m),
    }
}

/// Choosing, creating and closing projects, and installing Nyx. The page reloads after these.
fn start(opened: &Mutex<Opened>, what: &str, b: &Json) -> Result<Json, String> {
    let text = |n: &str| b[n].as_str().ok_or_else(|| "Something is missing in this request.".to_string());
    if lock(opened).bundle.is_some() {
        return Err("This is a program with one app inside.".into());
    }
    if hub::install::needed() && !matches!(what, "install" | "launch") {
        return Err("Install Nyx to use it.".into());
    }
    match what {
        "new" => {
            let file = hub::create(text("name")?)?;
            let mut o = Opened::new(file)?;
            o.fresh = true;
            *lock(opened) = o;
        }
        "open" => {
            let file = hub::known(text("file")?).ok_or("Nyx doesn't know this project. Use Open to find it.")?;
            if !file.is_file() {
                return Err(format!("{} isn't there anymore.", file.display()));
            }
            *lock(opened) = Opened::new(file)?;
        }
        "forget" => hub::forget(text("file")?),
        "close" => *lock(opened) = Opened::hub(),
        "install" => hub::install::run(b["desktop"] == true)?,
        "launch" => hub::install::open()?,
        _ => return Err("Nyx doesn't know this request.".into()),
    }
    Ok(json!({ "done": true }))
}

/// Opens a file the person chose in a window of the system, in place of what was open.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn switch(opened: &Mutex<Opened>, file: PathBuf) -> Result<(), String> {
    let o = Opened::new(file)?;
    *lock(opened) = o;
    Ok(())
}

/// The assistant in the editor.
fn assistant(opened: &Mutex<Opened>, what: &str, b: &Json) -> Result<Json, String> {
    let text = |n: &str| b[n].as_str().ok_or_else(|| "Something is missing in this request.".to_string());
    let number = || b["job"].as_u64().ok_or_else(|| "Something is missing in this request.".to_string());
    match what {
        "state" => {}
        "connect" => crate::online::connect()?,
        "disconnect" => crate::online::forget(),
        "download" => ai::download(text("model")?)?,
        "cancel" => ai::cancel(text("model")?)?,
        "remove" => ai::remove(text("model")?)?,
        "ask" => {
            if lock(opened).bundle.is_some() {
                return Err("This app is inside a program and can't be changed.".into());
            }
            let before = b["before"].as_array().into_iter().flatten();
            let before = before.filter_map(|p| Some((p[0].as_str()?.to_string(), p[1].as_str()?.to_string()))).collect();
            let job = ai::ask(text("model")?, text("source")?.to_string(), text("text")?.to_string(), before)?;
            return Ok(json!({ "job": job }));
        }
        "follow" => return ai::follow(number()?, b["seen"].as_u64().unwrap_or(0) as usize, b["round"].as_u64().unwrap_or(0)),
        "warm" => ai::warm(text("model")?)?,
        "stop" => ai::stop(number()?),
        _ => return Err("Nyx doesn't know this request.".into()),
    }
    Ok(ai::state())
}

fn vault_language(ask: &Ask) {
    let tag = ask.header("X-Language");
    if !tag.is_empty() {
        crate::value::set_language(tag);
    }
}

/// A request body that is erased from memory when it is no longer needed: it may have a password.
struct Zeroing(Json);
impl std::ops::Deref for Zeroing {
    type Target = Json;
    fn deref(&self) -> &Json {
        &self.0
    }
}
impl Drop for Zeroing {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        for v in self.0.as_object_mut().into_iter().flat_map(|o| o.values_mut()) {
            if let Json::String(s) = v {
                s.zeroize();
            }
        }
    }
}

// ---------------------------------------------------------------- files

fn page(opened: &Mutex<Opened>, ask: &Ask, path: &str) -> Reply {
    match path {
        "/" => return reply(200, "text/html; charset=utf-8", PAGE.into()),
        "/icon.svg" => return reply(200, "image/svg+xml", ICON.into()),
        _ => {}
    }
    if let Some((_, kind, text)) = FILES.iter().find(|(name, ..)| *name == path) {
        return reply(200, kind, text.as_bytes().to_vec());
    }
    let (group, name) = path.trim_start_matches('/').split_once('/').unwrap_or((path, ""));
    let name = match net::read_form(&format!("x={}", name.replace('+', "%2B"))).key("x") {
        Some(Value::Text(n)) => n.clone(),
        _ => String::new(),
    };
    let found = match group {
        "asset" => {
            let o = lock(opened);
            o.asset(&name).map(|bytes| Kept { kind: kind_of_file(&name).into(), name, bytes })
        }
        "file" => lock(opened).session().ok().and_then(|s| s.file(&name)),
        "remote" => remote(opened, &name),
        _ => None,
    };
    match found {
        Some(f) => file(ask, f),
        None => error(404, "Not found."),
    }
}

/// A picture from another place. The page itself never leaves this computer.
fn remote(opened: &Mutex<Opened>, id: &str) -> Option<Kept> {
    let s = lock(opened).session().ok()?;
    let url = lock(&s.handles).remote.get(id)?.clone();
    s.online().ok()?;
    match net::request(&s.app.options.connects, "get", &url, &vec![]) {
        Ok(net::Answer { status: 200, body: net::Body::File(kind, bytes), .. }) => Some(Kept { name: id.into(), kind, bytes }),
        Ok(_) => None,
        Err(e) => {
            s.log(format!("Could not show a picture: {e}"));
            None
        }
    }
}

fn kind_of_file(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("").to_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "mp4" | "mov" => "video/mp4",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "m4a" => "audio/mp4",
        "flac" => "audio/flac",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        _ => "application/octet-stream",
    }
}

fn file(ask: &Ask, f: Kept) -> Reply {
    // What someone put in the app is only ever shown as media, and can never run as a page.
    let media = ["image/", "video/", "audio/", "font/"].iter().any(|p| f.kind.starts_with(p));
    let kind = if media && f.kind.bytes().all(|b| b.is_ascii_graphic()) { f.kind.as_str() } else { "application/octet-stream" };
    let size = f.bytes.len();
    // Videos are asked for in pieces, which is what lets a person jump to a moment.
    let range = ask.header("Range").strip_prefix("bytes=").and_then(|r| r.split_once('-')).and_then(|(a, b)| {
        let (from, to) = match (a.parse::<usize>(), b.parse::<usize>()) {
            (Ok(a), Ok(b)) => (a, b.min(size.checked_sub(1)?)),
            (Ok(a), _) => (a, size.checked_sub(1)?),
            (_, Ok(last)) => (size.saturating_sub(last), size.checked_sub(1)?),
            _ => return None,
        };
        (from <= to).then_some((from, to))
    });
    let mut r = match range {
        Some((a, b)) => {
            let mut r = reply(206, kind, f.bytes[a..=b].to_vec());
            r.headers.push(("Content-Range", format!("bytes {a}-{b}/{size}")));
            r
        }
        None => reply(200, kind, f.bytes),
    };
    r.headers.push(("Accept-Ranges", "bytes".into()));
    r.headers.push(("Content-Security-Policy", "default-src 'none'; style-src 'unsafe-inline'; sandbox".into()));
    if !media {
        r.headers.push(("Content-Disposition", format!("attachment; filename*=UTF-8''{}", net::encode(&f.name))));
    }
    r
}

// ---------------------------------------------------------------- what the page does

fn act(opened: &Mutex<Opened>, s: &Arc<Session>, path: &str, body: &[u8]) -> Result<Json, String> {
    if path == "/api/state" {
        return Ok(json!({}));
    }
    let b = Zeroing(serde_json::from_slice(body).map_err(|_| "Could not read the request.")?);
    let text = |n: &str| b[n].as_str().ok_or("Something is missing in this request.");
    let data = || text("data").and_then(|d| s.app.data(d).map(|_| d).ok_or("Unknown data."));
    let id = b["id"].as_i64();
    let effects = |list: Vec<Json>| Ok(json!({ "effects": list }));
    match path {
        "/api/folder" => crate::open_with_system(&s.folder.to_string_lossy()),
        "/api/site" => crate::open_with_system(SITE),
        "/api/choose" => {
            s.choose(b["choice"].as_u64().map(|i| i as usize))?;
            api::start(s);
        }
        "/api/unlock" => {
            s.unlock(text("password")?)?;
            api::start(s);
        }
        "/api/password" => s.set_password(b["now"].as_str().unwrap_or(""), b["new"].as_str().filter(|p| !p.is_empty()))?,
        "/api/permit" => {
            s.permit(b["yes"] == true)?;
            api::start(s);
        }
        "/api/secret" => {
            let name = text("name")?;
            if !s.app.options.secrets.iter().any(|n| n == name) {
                return Err("Unknown key.".into());
            }
            s.store(|x| x.set_secret(name, text("value")?.trim()))?;
        }
        "/api/import" => {
            let parcel = lock(opened).parcel.clone().ok_or("Choose the copy first.")?;
            let plain = vault::open_copy(&parcel, text("password")?)?;
            s.store(|x| x.restore(&plain, &s.app))?;
            lock(opened).parcel = None;
            s.touch();
        }
        "/api/delete" => {
            s.delete(data()?, id.ok_or("Something is missing in this request.")?)?;
            s.touch();
        }
        "/api/save" => {
            let mut values = BTreeMap::new();
            for (k, v) in b["values"].as_object().ok_or("Something is missing in this request.")? {
                values.insert(k.clone(), v.as_str().ok_or("Values must be text.")?.to_string());
            }
            let owner = b["owner"]["data"].as_str().zip(b["owner"]["id"].as_i64());
            let saved = s.save(data()?, id, &values, owner)?;
            s.touch();
            return Ok(json!({ "saved": saved }));
        }
        "/api/use" => {
            let handle = |n: &str| {
                let id = b[n].as_u64()?;
                lock(&s.handles).all.get(&id).cloned()
            };
            if b["set"].is_null() && b["act"].is_null() {
                return Err("Something is missing in this request.".into());
            }
            let (place, action) = (handle("set"), handle("act"));
            if place.is_none() && action.is_none() {
                return Err("The screen changed. Try again.".into());
            }
            if let Some(Handle::Visit(url)) = &action {
                return visit(url);
            }
            return effects(s.act(|run| {
                if let Some(Handle::Place(e, locals)) = place {
                    run.locals = locals;
                    let was = run.eval(&e);
                    let value = match (&b["value"], was) {
                        (Json::Bool(b), _) => Value::Bool(*b),
                        // What starts as a number stays one.
                        (Json::String(t), Value::Num(_)) => number(t).map_or(Value::Num(0.0), Value::Num),
                        (Json::String(t), _) => Value::text(t.as_str()),
                        _ => Value::Empty,
                    };
                    run.set(&e, value);
                }
                if let Some(Handle::Act(i, locals)) = action {
                    run.locals = locals;
                    run.act(&run.app.acts[i]);
                }
            }));
        }
        "/api/click" => {
            let action = b["action"].as_u64().unwrap_or(u64::MAX) as usize;
            let fits = s.app.funcs.get(action).is_some_and(|f| f.action && f.params.len() == 1);
            let record = Value::Rec(data()?.to_string(), id.ok_or("Something is missing in this request.")?);
            if !fits {
                return Err("Unknown action.".into());
            }
            return effects(s.act(|run| drop(run.own(action, vec![record]))));
        }
        "/api/visit" => return visit(text("url")?),
        _ => return Err("Not found.".into()),
    }
    Ok(json!({}))
}

fn visit(url: &str) -> Result<Json, String> {
    if !net::is_link(url) {
        return Err("This address can't be opened.".into());
    }
    crate::open_with_system(url);
    Ok(json!({}))
}

/// Everything the page needs: what the app is, the open screen and, when they changed, the records.
pub fn state(s: &Session, ask: &Ask) -> Result<Json, String> {
    if let Some(w) = s.waiting() {
        return Ok(w);
    }
    let changes = s.changes.load(Ordering::Relaxed);
    let all = s.store(|x| x.records(&s.app))?;
    let mut run = Run::new(&s.app, all, Some(s));
    let at = ask.header("X-Screen").parse().unwrap_or(0).min(s.app.screens.len().saturating_sub(1));
    let o = &s.app.options;
    let screens: Vec<Json> = s.app.screens.iter().map(|x| json!({ "name": x.name, "hidden": x.hidden })).collect();
    let secrets = o.secrets.iter().map(|n| json!({ "name": n, "set": s.secret(n).is_some() })).collect::<Vec<_>>();
    let problem = lock(&s.services).as_ref().and_then(|x| x.problem.clone());
    let live = !s.app.timers.is_empty() || !s.app.routes.is_empty();
    let shown = screen::screen(s, &mut run, at);
    let mut j = json!({
        "app": s.app.name, "screens": screens, "at": at, "screen": shown, "changes": changes, "currency": o.currency,
        "theme": screen::theme(&mut run), "secrets": secrets, "permission": s.permission(), "password": s.has_password(),
        "api": o.api, "api_problem": problem, "live": live
    });
    if ask.header("X-Seen") != changes.to_string() {
        j["data"] = screen::data(&run);
        j["records"] = screen::records(&mut run);
    }
    if let Some(h) = run.halt.take() {
        let text = format!("Problem: {}", h.message);
        // The screen is drawn often: once is enough, and it isn't a change.
        let mut logs = lock(&s.logs);
        if logs.back().is_none_or(|l| l.1 != text) {
            let n = logs.back().map_or(1, |l| l.0 + 1);
            logs.push_back((n, text));
        }
        drop(logs);
        j["effects"] = json!([{ "do": "say", "text": h.message, "bad": true }]);
    }
    Ok(j)
}
