//! Serves the app to the browser. Only this computer can reach it.

use crate::eval::{number, Eval, Value};
use crate::home::{self, Match, Origin};
use crate::lang::{self, App, Block, Expr, Field, Kind, Shape, Source};
use crate::store::{Known, Store};
use serde_json::{json, Map, Value as Json};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use tiny_http::{Header, Method, Request, Response, Server};

const PAGE: &str = include_str!("ui/index.html");
const FILES: [(&str, &str, &str); 4] = [
    ("/app.css", "text/css; charset=utf-8", include_str!("ui/app.css")),
    ("/theme.js", SCRIPT, include_str!("ui/theme.js")),
    ("/app.js", SCRIPT, include_str!("ui/app.js")),
    ("/editor.js", SCRIPT, include_str!("ui/editor.js")),
];
const SCRIPT: &str = "text/javascript; charset=utf-8";
const ICON: &str = include_str!("../assets/nyx.svg");
const SITE: &str = "https://github.com/gustavocoimbradev/nyx";
const LIMIT: u64 = 1_000_000;
const COPY_LIMIT: u64 = 500_000_000;

/// A running app. There is no store while the person still has to say which data is theirs.
pub struct Session {
    pub app: App,
    origin: Origin,
    folder: PathBuf,
    store: Option<Store>,
    choices: Vec<Known>,
}

impl Session {
    pub fn start(app: App, origin: Origin) -> Result<Session, String> {
        Session::start_in(home::folder()?, app, origin)
    }

    pub fn start_in(folder: PathBuf, app: App, origin: Origin) -> Result<Session, String> {
        let found = home::find(&folder, &origin);
        let mut s = Session { app, origin, folder, store: None, choices: vec![] };
        match found {
            Match::New => s.open(&home::new_file(&s.folder))?,
            Match::Found(path) => s.open(&path)?,
            Match::Ask(choices) => s.choices = choices,
        }
        Ok(s)
    }

    fn open(&mut self, path: &Path) -> Result<(), String> {
        let mut store = Store::open(path, &self.app)?;
        store.remember(&self.origin)?;
        self.store = Some(store);
        self.choices.clear();
        Ok(())
    }

    /// Answers "which data is yours?". Nothing chosen means starting empty.
    fn choose(&mut self, choice: Option<usize>) -> Result<(), String> {
        if self.store.is_some() {
            return Ok(());
        }
        let path = match choice {
            Some(i) => self.choices.get(i).ok_or("Unknown choice.")?.path.clone(),
            None => home::new_file(&self.folder),
        };
        self.open(&path)
    }

    fn state(&self) -> Result<Json, String> {
        match &self.store {
            Some(store) => state(&self.app, store),
            None => {
                let list: Vec<Json> = self
                    .choices
                    .iter()
                    .map(|k| json!({ "name": k.name, "file": k.file, "records": k.records, "used": k.used }))
                    .collect();
                Ok(json!({ "app": self.app.name, "choices": list }))
            }
        }
    }
}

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
    embedded: bool,
    /// The data in use, kept while the code is changed, renamed or broken for a moment.
    data: Option<PathBuf>,
    session: Result<Session, String>,
}

impl Opened {
    pub fn new(file: PathBuf) -> Result<Opened, String> {
        let source = load(&file).map_err(|e| format!("Could not read {}: {e}", file.display()))?;
        let session = Opened::start(&file, &source);
        Ok(Opened { file, source, embedded: false, data: None, session })
    }

    /// An app that travels inside the program itself.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn embedded(program: PathBuf, source: String) -> Opened {
        let session = Opened::start(&program, &source);
        Opened { file: program, source, embedded: true, data: None, session }
    }

    fn start(file: &Path, source: &str) -> Result<Session, String> {
        let app = read(file, source)?;
        let origin = Origin::new(&app.name, file, source);
        Session::start(app, origin)
    }

    /// Follows changes made to the file while the app is open.
    fn refresh(&mut self) {
        if self.embedded {
            return;
        }
        match load(&self.file) {
            Ok(source) if source != self.source => {
                if let Some(store) = self.session.as_ref().ok().and_then(|s| s.store.as_ref()) {
                    self.data = Some(store.path.clone());
                }
                self.session = match &self.data {
                    Some(data) => read(&self.file, &source).and_then(|app| {
                        let origin = Origin::new(&app.name, &self.file, &source);
                        let mut s = Session { app, origin, folder: home::folder()?, store: None, choices: vec![] };
                        s.open(data)?;
                        Ok(s)
                    }),
                    None => Opened::start(&self.file, &source),
                };
                self.source = source;
            }
            // While the file is away, the app keeps working as it was.
            _ => {}
        }
    }

    /// The code for the editor, always as it is in the file now.
    fn code(&mut self) -> Json {
        self.refresh();
        let name = if self.embedded { self.name().into() } else { self.file.file_name().unwrap_or_default().to_string_lossy() };
        json!({ "source": self.source, "revision": home::fingerprint(&self.source), "name": name })
    }

    /// Saves the code, unless the file is no longer what the person was editing.
    fn write(&mut self, source: &str, base: &str, force: bool) -> Result<Json, String> {
        if self.embedded {
            return Err("This app is inside a program and can't be changed.".into());
        }
        let now = std::fs::read_to_string(&self.file).ok();
        if !force && now.as_deref().map(clean).is_some_and(|n| n != base) {
            return Ok(json!({ "conflict": true }));
        }
        let windows_lines = now.is_some_and(|n| n.contains("\r\n"));
        let text = if windows_lines { source.replace('\n', "\r\n") } else { source.to_string() };
        std::fs::write(&self.file, text).map_err(|e| format!("Could not save {}: {e}", self.file.display()))?;
        Ok(json!({ "revision": home::fingerprint(source) }))
    }

    /// What a program to share has to carry.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn to_share(&mut self) -> Result<&str, String> {
        self.refresh();
        self.session()?;
        Ok(&self.source)
    }

    fn calculate(&mut self, text: &str) -> Result<Json, String> {
        let s = self.session().map_err(|_| "Fix the code first. The console needs a working app.")?;
        let store = s.store.as_ref().ok_or(CHOOSE)?;
        let expr = lang::expression(&s.app, text).map_err(|e| e.message)?;
        let records = store.load(&s.app).map_err(|e| format!("Could not read your data: {e}"))?;
        let mut eval = Eval::new(&s.app, &records);
        let value = show(&eval.eval(&expr, None));
        Ok(json!({ "value": value, "skipped": eval.skipped }))
    }

    pub fn problem(&self) -> Option<&str> {
        self.session.as_ref().err().map(String::as_str)
    }
    pub fn name(&self) -> &str {
        self.session.as_ref().map_or("Nyx", |s| &s.app.name)
    }
    fn session(&mut self) -> Result<&mut Session, String> {
        self.session.as_mut().map_err(|e| e.clone())
    }
    pub fn copy(&mut self) -> Result<Vec<u8>, String> {
        self.session()?.store.as_ref().ok_or(CHOOSE)?.copy()
    }
    pub fn restore(&mut self, bytes: &[u8]) -> Result<(), String> {
        let s = self.session()?;
        s.store.as_mut().ok_or(CHOOSE)?.restore(bytes, &s.app, &s.origin)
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

/// Answers the browser until the program is stopped.
pub fn run(server: Server, port: u16, opened: &mut Opened) {
    for mut req in server.incoming_requests() {
        let (code, kind, body) = answer(&mut req, port, opened);
        let headers = [
            ("Content-Type", kind),
            ("Cache-Control", "no-store"),
            ("X-Content-Type-Options", "nosniff"),
            ("X-Frame-Options", "DENY"),
        ];
        let mut res = Response::from_data(body).with_status_code(code);
        for (k, v) in headers {
            res.add_header(Header::from_bytes(k, v).expect("valid header"));
        }
        let _ = req.respond(res);
    }
}

fn header<'a>(req: &'a Request, name: &'static str) -> Option<&'a str> {
    req.headers().iter().find(|h| h.field.equiv(name)).map(|h| h.value.as_str())
}

type Reply = (u16, &'static str, Vec<u8>);
const JSON: &str = "application/json; charset=utf-8";
const CHOOSE: &str = "Choose your data first.";

fn error(code: u16, message: &str) -> Reply {
    (code, JSON, json!({ "error": message }).to_string().into_bytes())
}

fn answer(req: &mut Request, port: u16, opened: &mut Opened) -> Reply {
    // Other websites open in the same browser must not be able to read or change the data.
    let local = [format!("localhost:{port}"), format!("127.0.0.1:{port}")];
    if !header(req, "Host").is_some_and(|h| local.iter().any(|l| l == h)) {
        return error(403, "Open the app at its localhost address.");
    }
    let get = match req.method() {
        Method::Get => true,
        Method::Post if header(req, "X-Nyx").is_some() => false,
        _ => return error(403, "This request did not come from the app."),
    };
    let path = req.url().to_string();
    let mut body = Vec::new();
    let limit = if path == "/api/restore" { COPY_LIMIT } else { LIMIT };
    match req.as_reader().take(limit + 1).read_to_end(&mut body) {
        Ok(n) if n as u64 > limit => return error(413, "This is too large."),
        Ok(_) => {}
        Err(_) => return error(400, "Could not read the request."),
    }
    respond(opened, get, &path, &body)
}

/// Everything the page can ask for, from the browser or from the app's own window.
pub fn respond(opened: &mut Opened, get: bool, path: &str, body: &[u8]) -> Reply {
    match (get, path) {
        (true, "/") => return (200, "text/html; charset=utf-8", PAGE.into()),
        (true, "/icon.svg") => return (200, "image/svg+xml", ICON.into()),
        (true, "/api/state") => opened.refresh(),
        (true, _) => {
            return match FILES.iter().find(|(name, ..)| *name == path) {
                Some((_, kind, text)) => (200, kind, text.as_bytes().to_vec()),
                None => error(404, "Not found."),
            }
        }
        (false, "/api/source" | "/api/check" | "/api/write" | "/api/eval") => {
            return match editor(opened, path, body) {
                Ok(j) => (200, JSON, j.to_string().into_bytes()),
                Err(m) => error(400, &m),
            }
        }
        (false, "/api/copy") => {
            return match opened.copy() {
                Ok(bytes) => (200, "application/octet-stream", bytes),
                Err(m) => error(400, &m),
            }
        }
        (false, _) => {}
    }
    let done = match path {
        "/api/restore" => opened.restore(body).map(|_| None),
        "/api/site" => {
            crate::open_with_system(SITE);
            Ok(None)
        }
        _ => match opened.session() {
            Ok(session) => act(path, body, session),
            Err(_) => Ok(None),
        },
    };
    let state = match opened.session() {
        Ok(s) => s.state(),
        Err(problem) => Ok(json!({ "problem": problem })),
    };
    match done.and_then(|id| Ok((id, state?))) {
        Ok((id, mut s)) => {
            s["saved"] = json!(id);
            s["version"] = json!(env!("CARGO_PKG_VERSION"));
            s["program"] = json!(opened.embedded);
            s["revision"] = json!(home::fingerprint(&opened.source));
            (200, JSON, s.to_string().into_bytes())
        }
        Err(m) => error(400, &m),
    }
}

fn editor(opened: &mut Opened, path: &str, body: &[u8]) -> Result<Json, String> {
    let b: Json = serde_json::from_slice(body).map_err(|_| "Could not read the request.")?;
    let text = |name: &str| b[name].as_str().ok_or("Missing text.");
    match path {
        "/api/source" => Ok(opened.code()),
        "/api/check" => {
            let problem = lang::parse(text("source")?).err();
            Ok(json!({ "problem": problem.map(|e| json!({ "line": e.line, "message": e.message })) }))
        }
        "/api/write" => opened.write(text("source")?, text("base")?, b["force"] == true),
        _ => opened.calculate(text("text")?),
    }
}

fn act(path: &str, body: &[u8], session: &mut Session) -> Result<Option<i64>, String> {
    if path == "/api/state" {
        return Ok(None);
    }
    if path == "/api/folder" {
        crate::open_with_system(&session.folder.to_string_lossy());
        return Ok(None);
    }
    let b: Json = serde_json::from_slice(body).map_err(|_| "Could not read the request.")?;
    if path == "/api/choose" {
        return session.choose(b["choice"].as_u64().map(|i| i as usize)).map(|_| None);
    }
    let store = session.store.as_mut().ok_or(CHOOSE)?;
    let data = b["data"].as_str().ok_or("Missing data.")?;
    let id = b["id"].as_i64();
    match path {
        "/api/delete" => store.delete(&session.app, data, id.ok_or("Missing id.")?).map(|_| None),
        "/api/save" => {
            let mut values = BTreeMap::new();
            for (k, v) in b["values"].as_object().ok_or("Missing values.")? {
                values.insert(k.clone(), v.as_str().ok_or("Values must be text.")?.to_string());
            }
            let owner = match (b["owner"]["data"].as_str(), b["owner"]["id"].as_i64()) {
                (Some(d), Some(id)) => Some((d, id)),
                _ => None,
            };
            store.save(&session.app, data, id, &values, owner).map(Some)
        }
        _ => Err("Not found.".into()),
    }
}

fn show(v: &Value) -> Json {
    match v {
        Value::Empty => Json::Null,
        Value::Num(n) => json!(n),
        Value::Text(t) => json!(t),
        Value::Bool(b) => json!(b),
        Value::Date(d) => json!(d.to_string()),
        Value::Days(d) => json!(d),
    }
}

/// The options that split a chart, so that its bars keep the order written in the file.
fn options(app: &App, value: &Expr, by: &Expr) -> Json {
    match (value, by) {
        (Expr::Agg { source: Source::All(d), .. }, Expr::Field(f)) => match app.data(d).and_then(|d| d.field(f)) {
            Some(Field { kind: Kind::Choice(o), .. }) => json!(o),
            _ => Json::Null,
        },
        _ => Json::Null,
    }
}

/// Everything the page needs: what the app is, its records and its calculated values.
pub fn state(app: &App, store: &Store) -> Result<Json, String> {
    let records = store.load(app).map_err(|e| format!("Could not read your data: {e}"))?;
    let mut eval = Eval::new(app, &records);

    let mut data = Map::new();
    let mut rows = Map::new();
    for d in &app.data {
        let fields: Vec<Json> = d
            .fields
            .iter()
            .map(|f| {
                let (options, target) = match &f.kind {
                    Kind::Choice(o) => (json!(o), Json::Null),
                    Kind::Many(t) => (Json::Null, json!(t)),
                    _ => (Json::Null, Json::Null),
                };
                json!({ "name": f.name, "kind": f.kind.name(), "options": options, "target": target })
            })
            .collect();
        data.insert(d.name.clone(), json!({ "fields": fields }));

        let mut list = Vec::new();
        for r in &records[&d.name] {
            let calcs: Map<String, Json> = d
                .calcs
                .iter()
                .map(|c| (c.name.clone(), show(&eval.eval(&c.expr, Some((&d.name, r))))))
                .collect();
            let numbers: Map<String, Json> = d
                .fields
                .iter()
                .filter(|f| f.kind == Kind::Number)
                .filter_map(|f| Some((f.name.clone(), json!(number(r.values.get(&f.name)?)?))))
                .collect();
            list.push(json!({
                "id": r.id, "values": r.values, "owners": r.owners, "calcs": calcs, "numbers": numbers
            }));
        }
        rows.insert(d.name.clone(), json!(list));
    }

    let mut totals = Map::new();
    for t in &app.totals {
        eval.skipped = 0;
        let v = eval.eval(&t.expr, None);
        totals.insert(t.name.clone(), json!({ "value": show(&v), "skipped": eval.skipped }));
    }

    let screens: Vec<Json> = app
        .screens
        .iter()
        .map(|s| {
            let blocks: Vec<Json> = s
                .blocks
                .iter()
                .map(|b| match b {
                    Block::Number(n) => json!({ "type": "number", "total": n }),
                    Block::Chart { value, by, title, by_name } => {
                        let bars = eval.chart(value, by);
                        json!({ "type": "chart", "title": title, "by": by_name, "bars": bars, "options": options(app, value, by) })
                    }
                    Block::Records(v) => {
                        let (kind, by) = match &v.shape {
                            Shape::Table => ("table", None),
                            Shape::Cards => ("cards", None),
                            Shape::Board { by } => ("board", Some(by)),
                            Shape::Calendar { by } => ("calendar", Some(by)),
                        };
                        json!({
                            "type": kind, "by": by, "data": v.data, "columns": v.columns, "ids": eval.view(v),
                            "search": v.search, "highlight": v.highlight, "filtered": v.cond.is_some()
                        })
                    }
                })
                .collect();
            json!({ "name": s.name, "blocks": blocks })
        })
        .collect();

    Ok(json!({ "app": app.name, "data": data, "records": rows, "totals": totals, "screens": screens }))
}
