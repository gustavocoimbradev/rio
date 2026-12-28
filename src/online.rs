//! The records of an app that says `database: firebase`. The code of the app is the same as with the data on
//! this computer: the records stay in memory, what changes goes to the service, and what others changed comes back.
//!
//! Each account has its own records, in people/<account>/<data>/<record>. Fields are kept as they were typed,
//! and what rio itself writes there starts with a capital letter, which no name of an app can.

use crate::cloud::{packed_text, path_of, Cloud, REFRESH};
use crate::lang::{App, Data, Kind};
use crate::net;
use crate::run::{Host, Kept, Record, Records, Run, QUICK};
use crate::session::{lock, Session, CLOSED};
use crate::value::{stored, to_json, Pairs, Value, FILE};
use base64::Engine;
use serde_json::{json, Map, Value as Json};
use std::cell::Cell;
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

/// What lets each person reach only what is theirs.
pub const RULES: &str = "rules_version = '2';
service cloud.firestore {
  match /databases/{database}/documents {
    match /people/{person}/{document=**} {
      allow read, write: if request.auth != null && request.auth.uid == person;
    }
  }
}";

const SIGN_IN: &str = "Sign in first.";
/// Firestore takes up to 1 MB in a document, so files are cut in pieces.
const PIECE: usize = 700_000;
const PIECES: usize = 15;
const TOGETHER: usize = 400;
/// How long something sent at the same time may take to appear, in seconds.
const SETTLES: i64 = 60;

/// What is known of the records of one account.
#[derive(Clone, Default)]
pub struct Online {
    /// The project, the account and the fields this belongs to.
    of: String,
    pub loaded: bool,
    records: Arc<Records>,
    /// How far each data was read, in the clock of the service.
    until: HashMap<String, String>,
    /// The latest seen of each data, and when. Something from just before it can still arrive, sent at the same
    /// time by another computer, so it only becomes `until` after a while.
    latest: HashMap<String, (String, i64)>,
    /// What still has to be sent, and how things were before it.
    waiting: Vec<Json>,
    before: Option<Arc<Records>>,
}

/// The last one seen, so a change in the code doesn't read everything again.
static LAST: Mutex<Option<Online>> = Mutex::new(None);

thread_local! {
    /// Inside an action, changes wait to go together.
    static TOGETHER_NOW: Cell<u32> = const { Cell::new(0) };
}

fn columns(d: &Data) -> impl Iterator<Item = &str> {
    d.fields.iter().filter(|f| !matches!(f.kind, Kind::Many(_))).map(|f| f.name.as_str())
}

fn owns(app: &App, owner: &str, data: &str) -> bool {
    app.data(owner).is_some_and(|d| d.fields.iter().any(|f| matches!(&f.kind, Kind::Many(t) if t == data)))
}

/// The files a value mentions.
fn files_in(text: &str) -> impl Iterator<Item = &str> {
    text.split(FILE).skip(1).filter_map(|p| p.get(..36))
}

fn mentions(records: &Records, id: &str) -> bool {
    records.values().flatten().flat_map(|r| r.values.values()).any(|v| files_in(v).any(|f| f == id))
}

/// Whether a time of the service comes after another. They have as many decimals as they need.
fn later(a: &str, b: &str) -> bool {
    let plain = |t: &str| t.trim_end_matches('Z').to_string();
    plain(a) > plain(b)
}

/// A number no other computer gives, that grows with time: records come in the order they were created.
fn new_id(last: i64) -> i64 {
    let mut b = [0; 2];
    let _ = getrandom::fill(&mut b);
    (chrono::Utc::now().timestamp_millis() * 1000 + i64::from(u16::from_le_bytes(b)) % 1000).max(last + 1)
}

impl Session {
    /// Whether the records of this app live in the service.
    pub fn remote(&self) -> bool {
        self.app.options.database && !QUICK.load(Ordering::Relaxed)
    }

    fn cloud(&self) -> &Cloud {
        self.app.options.cloud.as_ref().expect("a database has a place")
    }

    fn person(&self) -> Option<String> {
        if self.state(REFRESH) == Value::Empty {
            return None;
        }
        self.state(self.app.who()).key("id").map(stored).filter(|id| !id.is_empty())
    }

    /// Whether the app can work: with rio's own sign in, only after someone came in. Otherwise it only waits for
    /// the records of who is already in.
    pub fn ready(&self) -> bool {
        !self.remote() || lock(&self.online).loaded || (!self.app.options.asks && self.person().is_none())
    }

    fn name(&self) -> Result<String, String> {
        let person = self.person().ok_or(SIGN_IN)?;
        let fields: Vec<String> = self.app.data.iter().map(|d| format!("{}:{}", d.name, columns(d).collect::<Vec<_>>().join(","))).collect();
        Ok(format!("{}|{person}|{}", self.cloud().project, fields.join(";")))
    }

    /// The account changed, so nothing of the other one may stay.
    pub fn forget_records(&self) {
        *lock(&self.online) = Online::default();
        *lock(&LAST) = None;
    }

    pub fn online_records(&self) -> Arc<Records> {
        lock(&self.online).records.clone()
    }

    /// Sends one request to Firestore, as the person who is signed in.
    fn firestore(&self, method: &str, end: &str, body: Option<&Json>) -> Result<Option<Json>, String> {
        let mut run = Run::new(&self.app, Arc::default(), Some(self));
        let out = run.firestore(self.cloud(), method, end, body);
        match run.halt.take() {
            Some(h) => Err(h.message),
            None => Ok(out),
        }
    }

    // ------------------------------------------------------------ reading

    /// Brings what changed in the service. Says whether something did.
    pub fn pull(&self) -> Result<bool, String> {
        let of = self.name()?;
        let person = self.person().ok_or(SIGN_IN)?;
        let mut mine = lock(&self.online).clone();
        if mine.of != of || !mine.loaded {
            mine = lock(&LAST).clone().filter(|l| l.of == of && l.loaded).unwrap_or_else(|| Online { of: of.clone(), ..Online::default() });
        }
        let first = !lock(&self.online).loaded;
        let now = chrono::Utc::now().timestamp();
        let settled: Vec<(String, String)> = mine.latest.iter().filter(|(_, (_, seen))| now - seen > SETTLES).map(|(d, (at, _))| (d.clone(), at.clone())).collect();
        mine.until.extend(settled.iter().cloned());
        let mut news: Vec<(&Data, Vec<Json>)> = vec![];
        for d in &self.app.data {
            let mut q = json!({ "from": [{ "collectionId": d.name }], "orderBy": [{ "field": { "fieldPath": "At" }, "direction": "ASCENDING" }] });
            if let Some(at) = mine.until.get(&d.name) {
                q["where"] = json!({ "fieldFilter": { "field": { "fieldPath": "At" }, "op": "GREATER_THAN", "value": { "timestampValue": at } } });
            }
            let got = self.firestore("post", &format!("/people/{}:runQuery", net::encode(&person)), Some(&json!({ "structuredQuery": q })))?;
            let list = got.unwrap_or_default();
            news.push((d, list.as_array().into_iter().flatten().map(|x| x["document"].clone()).filter(Json::is_object).collect()));
        }
        // Someone else may have come in, or something may have changed here, while waiting.
        let mut o = lock(&self.online);
        if self.name().as_ref() != Ok(&of) {
            return Ok(false);
        }
        if o.of != of || !o.loaded {
            *o = mine;
        }
        // Nothing seen means that everything has to be read again.
        if !o.latest.is_empty() {
            o.until.extend(settled);
        }
        let mut changed = false;
        for (d, docs) in news {
            for doc in docs {
                let f = &doc["fields"];
                if let Some(at) = f["At"]["timestampValue"].as_str() {
                    if o.latest.get(&d.name).is_none_or(|(old, _)| later(at, old)) {
                        o.latest.insert(d.name.clone(), (at.into(), now));
                    }
                }
                let Some(id) = doc["name"].as_str().and_then(|n| n.rsplit('/').next()?.parse::<i64>().ok()) else { continue };
                let text = |n: &str| f[n]["stringValue"].as_str().map(String::from);
                let record = (f["Gone"].is_null()).then(|| Record {
                    id,
                    values: columns(d).filter_map(|c| Some((c.to_string(), text(c)?))).collect(),
                    owners: self.app.data.iter().filter(|w| owns(&self.app, &w.name, &d.name)).filter_map(|w| Some((w.name.clone(), text(&format!("_{}", w.name))?.parse().ok()?))).collect(),
                });
                let place = o.records.get(&d.name).map_or(Err(0), |l| l.binary_search_by_key(&id, |r| r.id));
                let same = match (&record, place) {
                    (Some(r), Ok(i)) => o.records[&d.name][i] == *r,
                    (None, Err(_)) => true,
                    _ => false,
                };
                if same {
                    continue;
                }
                changed = true;
                let list = Arc::make_mut(&mut o.records).entry(d.name.clone()).or_default();
                match (record, place) {
                    (Some(r), Ok(i)) => list[i] = r,
                    (Some(r), Err(i)) => list.insert(i, r),
                    (None, Ok(i)) => drop(list.remove(i)),
                    (None, Err(_)) => {}
                }
            }
        }
        o.loaded = true;
        if o.waiting.is_empty() {
            *lock(&LAST) = Some(o.clone());
        }
        Ok(changed || first)
    }

    /// Looks for what others changed. The app calls this from time to time.
    pub fn look(&self) {
        if self.remote() && lock(&self.online).loaded && self.permitted() {
            // Without internet it just tries again later.
            if self.pull() == Ok(true) {
                self.touch();
            }
        }
    }

    /// What the page shows while the records can't be used.
    pub fn account(&self) -> Option<Json> {
        if !self.remote() {
            return None;
        }
        let page = |what: Json| Some(json!({ "app": self.app.name, "account": what, "permission": self.permission() }));
        if !self.permitted() {
            return page(json!({ "needs": "permission" }));
        }
        if self.person().is_none() {
            return if self.app.options.asks { page(json!({ "needs": "sign in" })) } else { None };
        }
        if !lock(&self.online).loaded {
            if let Err(why) = self.pull() {
                // The sign in expired: the next screen asks for it.
                if self.person().is_none() {
                    return self.account();
                }
                let rules = why == crate::cloud::RULE;
                return page(json!({ "needs": "again", "problem": why, "rules": if rules { json!(RULES) } else { Json::Null } }));
            }
        }
        match self.left_here() {
            0 => None,
            n => page(json!({ "needs": "move", "count": n })),
        }
    }

    // ------------------------------------------------------------ writing

    /// Does something whose changes go to the service together.
    pub fn together<T>(&self, f: impl FnOnce() -> T) -> (T, Result<(), String>) {
        TOGETHER_NOW.set(TOGETHER_NOW.get() + 1);
        let out = f();
        TOGETHER_NOW.set(TOGETHER_NOW.get() - 1);
        (out, self.send())
    }

    /// Sends what is waiting, unless an action is still running. If it can't, everything goes back to how it was.
    fn send(&self) -> Result<(), String> {
        if TOGETHER_NOW.get() > 0 || !self.remote() {
            return Ok(());
        }
        let list = std::mem::take(&mut lock(&self.online).waiting);
        for part in list.chunks(TOGETHER) {
            if let Err(e) = self.firestore("post", ":commit", Some(&json!({ "writes": part }))) {
                let mut o = lock(&self.online);
                if let Some(b) = o.before.take() {
                    o.records = b;
                }
                o.waiting.clear();
                // Part of it may have arrived, so everything is read again.
                o.until.clear();
                o.latest.clear();
                *lock(&LAST) = None;
                return Err(e);
            }
        }
        let mut o = lock(&self.online);
        if o.waiting.is_empty() {
            o.before = None;
            *lock(&LAST) = Some(o.clone()).filter(|o| o.loaded);
        }
        Ok(())
    }

    fn place(&self, person: &str, data: &str, id: &str) -> String {
        format!("{}/people/{person}/{data}/{id}", self.cloud().root())
    }

    /// The fields of a record as the service keeps them. The clock is the one of the service.
    fn write(&self, place: String, values: &BTreeMap<String, String>, owners: &BTreeMap<String, i64>, new: bool) -> Json {
        let mut fields: Map<String, Json> = values.iter().map(|(k, v)| (k.clone(), packed_text(v))).collect();
        fields.extend(owners.iter().map(|(k, v)| (format!("_{k}"), packed_text(&v.to_string()))));
        let paths: Vec<String> = fields.keys().map(|k| path_of(k)).collect();
        let mut w = json!({ "update": { "name": place, "fields": fields }, "updateTransforms": [{ "fieldPath": "At", "setToServerValue": "REQUEST_TIME" }] });
        if !new {
            w["updateMask"] = json!({ "fieldPaths": paths });
            w["currentDocument"] = json!({ "exists": true });
        }
        w
    }

    pub fn save_online(&self, data: &str, id: Option<i64>, values: &BTreeMap<String, String>, owner: Option<(&str, i64)>) -> Result<i64, String> {
        let app = &self.app;
        let d = app.data(data).ok_or("Unknown data.")?;
        let person = self.person().ok_or(SIGN_IN)?;
        if let Some(bad) = values.keys().find(|k| !columns(d).any(|c| c == *k)) {
            return Err(format!("\"{data}\" has no \"{bad}\"."));
        }
        if !lock(&self.online).loaded {
            self.pull()?;
        }
        let known = self.online_records();
        for file in values.values().flat_map(|v| files_in(v)) {
            if !mentions(&known, file) {
                self.send_file(&person, file)?;
            }
        }
        let mut values = values.clone();
        let mut owners = BTreeMap::new();
        {
            let mut o = lock(&self.online);
            if let Some((name, owner_id)) = owner {
                if !owns(app, name, data) {
                    return Err(format!("\"{name}\" has no list of \"{data}\"."));
                }
                if crate::run::row(&o.records, name, owner_id).is_none() {
                    return Err(format!("This {name} no longer exists."));
                }
                match app.link(name, data) {
                    Some(field) => drop(values.insert(field.to_string(), owner_id.to_string())),
                    None => drop(owners.insert(name.to_string(), owner_id)),
                }
            }
            if values.is_empty() && owners.is_empty() {
                return id.ok_or("Nothing to save.".into());
            }
            if id.is_some_and(|id| crate::run::row(&o.records, data, id).is_none()) {
                return Err(format!("This {data} no longer exists."));
            }
            if o.before.is_none() {
                o.before = Some(o.records.clone());
            }
            let list = Arc::make_mut(&mut o.records).entry(data.to_string()).or_default();
            let (at, new) = match id {
                Some(id) => (id, false),
                None => (new_id(list.last().map_or(0, |r| r.id)), true),
            };
            let mut dropped = vec![];
            match list.iter_mut().rfind(|r| r.id == at) {
                Some(r) => {
                    for (k, v) in &values {
                        let old = r.values.insert(k.clone(), v.clone()).unwrap_or_default();
                        dropped.extend(files_in(&old).map(String::from));
                    }
                    r.owners.extend(owners.clone());
                }
                None => list.push(Record { id: at, values: values.clone(), owners: owners.clone() }),
            }
            let w = self.write(self.place(&person, data, &at.to_string()), &values, &owners, new);
            o.waiting.push(w);
            self.drop_files(&mut o, &person, dropped);
            drop(o);
            self.send()?;
            Ok(at)
        }
    }

    /// Deletes a record and the records that belong to it. A mark stays, so other computers learn about it.
    pub fn delete_online(&self, data: &str, id: i64) -> Result<(), String> {
        let app = &self.app;
        app.data(data).ok_or("Unknown data.")?;
        let person = self.person().ok_or(SIGN_IN)?;
        {
            let mut o = lock(&self.online);
            if o.before.is_none() {
                o.before = Some(o.records.clone());
            }
            let mut dropped = vec![];
            let mut todo = vec![(data.to_string(), id)];
            while let Some((d, id)) = todo.pop() {
                let all = Arc::make_mut(&mut o.records);
                let Some(list) = all.get_mut(&d) else { continue };
                let Some(i) = list.iter().position(|r| r.id == id) else { continue };
                let gone = list.remove(i);
                dropped.extend(gone.values.values().flat_map(|v| files_in(v)).map(String::from));
                for f in &app.data(&d).expect("data exists").fields {
                    let Kind::Many(target) = &f.kind else { continue };
                    let link = app.link(&d, target);
                    let mine = |r: &&Record| match link.and_then(|l| r.values.get(l)) {
                        Some(v) => *v == id.to_string(),
                        None => r.owners.get(&d) == Some(&id),
                    };
                    todo.extend(all.get(target).into_iter().flatten().filter(mine).map(|r| (target.clone(), r.id)));
                }
                let place = self.place(&person, &d, &id.to_string());
                o.waiting.push(json!({ "update": { "name": place, "fields": { "Gone": { "booleanValue": true } } }, "updateTransforms": [{ "fieldPath": "At", "setToServerValue": "REQUEST_TIME" }] }));
            }
            self.drop_files(&mut o, &person, dropped);
        }
        self.send()
    }

    // ------------------------------------------------------------ files

    fn send_file(&self, person: &str, id: &str) -> Result<(), String> {
        let Some(f) = self.store(|s| Ok(s.file(id)))? else { return Ok(()) };
        if f.bytes.len() > PIECE * PIECES {
            return Err("This file is too large to keep in Firebase. Use one of up to 10 MB.".into());
        }
        let pieces: Vec<&[u8]> = if f.bytes.is_empty() { vec![&[]] } else { f.bytes.chunks(PIECE).collect() };
        // The first piece says how many there are, so it goes last.
        for (i, p) in pieces.iter().enumerate().rev() {
            let mut fields = json!({ "Bytes": { "bytesValue": base64::engine::general_purpose::STANDARD.encode(p) } });
            if i == 0 {
                fields["Name"] = packed_text(&f.name);
                fields["Kind"] = packed_text(&f.kind);
                fields["Pieces"] = packed_text(&pieces.len().to_string());
            }
            let place = self.place(person, "_files", &format!("{id}-{i}"));
            self.firestore("post", ":commit", Some(&json!({ "writes": [{ "update": { "name": place, "fields": fields } }] })))?;
        }
        Ok(())
    }

    /// A file that was put there by another computer. It stays here too, encrypted, until the app opens again.
    pub fn bring_file(&self, id: &str) -> Option<Kept> {
        let person = self.person()?;
        let fine = id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-');
        if !fine || !mentions(&self.online_records(), id) {
            return None;
        }
        let piece = |i: usize| self.firestore("get", &format!("/people/{}/_files/{id}-{i}", net::encode(&person)), None).ok().flatten();
        let bytes = |d: &Json| base64::engine::general_purpose::STANDARD.decode(d["fields"]["Bytes"]["bytesValue"].as_str().unwrap_or("")).ok();
        let first = piece(0)?;
        let text = |n: &str| first["fields"][n]["stringValue"].as_str().unwrap_or("").to_string();
        let mut f = Kept { name: text("Name"), kind: text("Kind"), bytes: bytes(&first)? };
        for i in 1..text("Pieces").parse::<usize>().ok()?.min(PIECES) {
            f.bytes.extend(bytes(&piece(i)?)?);
        }
        let _ = self.store(|s| s.keep_as(id, &f));
        Some(f)
    }

    /// Takes away the files no record mentions anymore.
    fn drop_files(&self, o: &mut Online, person: &str, ids: Vec<String>) {
        for id in ids.iter().filter(|id| !mentions(&o.records, id)) {
            let size = self.store(|s| Ok(s.file(id))).ok().flatten().map(|f| f.bytes.len());
            let pieces = size.map_or(PIECES, |n| n.div_ceil(PIECE).max(1));
            let places = (0..pieces).map(|i| json!({ "delete": self.place(person, "_files", &format!("{id}-{i}")) }));
            o.waiting.extend(places);
        }
    }

    // ------------------------------------------------------------ what was on this computer

    fn note_of(&self, name: &str) -> String {
        format!("{name} {}", self.cloud().project)
    }

    /// How many records from before the app was online still wait for an answer.
    pub fn left_here(&self) -> usize {
        if !self.remote() {
            return 0;
        }
        let count = self.store(|s| match s.note(&self.note_of("moved")) {
            Some(_) => Ok(0),
            None => Ok(s.records(&self.app)?.values().map(Vec::len).sum()),
        });
        count.unwrap_or(0)
    }

    /// Sends the records of this computer to the account. They stay here too. Without this, they only stay here.
    pub fn settle(&self, send: bool) -> Result<(), String> {
        if send {
            self.copy_up()?;
        }
        self.store(|s| s.set_note(&self.note_of("moved"), if send { "yes" } else { "no" }))?;
        self.touch();
        Ok(())
    }

    fn copy_up(&self) -> Result<(), String> {
        let person = self.person().ok_or(SIGN_IN)?;
        let all = self.store(|s| s.records(&self.app))?;
        // If this stops halfway, the next try writes over the same places.
        let started = self.note_of("moving");
        let base = match self.store(|s| Ok(s.note(&started)))?.and_then(|b| b.parse::<i64>().ok()) {
            Some(b) => b,
            None => {
                let b = new_id(0);
                self.store(|s| s.set_note(&started, &b.to_string()))?;
                b
            }
        };
        let ids: HashMap<(&str, i64), i64> = all.iter().flat_map(|(d, l)| l.iter().enumerate().map(move |(i, r)| ((d.as_str(), r.id), base + i as i64))).collect();
        for file in all.values().flatten().flat_map(|r| r.values.values()).flat_map(|v| files_in(v)) {
            self.send_file(&person, file)?;
        }
        let mut writes = vec![];
        for d in &self.app.data {
            for r in all.get(&d.name).into_iter().flatten() {
                let mut values = r.values.clone();
                for f in &d.fields {
                    let Kind::One(of) = &f.kind else { continue };
                    if let Some(v) = values.get_mut(&f.name) {
                        if let Some(new) = v.parse().ok().and_then(|old| ids.get(&(of.as_str(), old))) {
                            *v = new.to_string();
                        }
                    }
                }
                let owners = r.owners.iter().filter_map(|(o, id)| Some((o.clone(), *ids.get(&(o.as_str(), *id))?))).collect();
                writes.push(self.write(self.place(&person, &d.name, &ids[&(d.name.as_str(), r.id)].to_string()), &values, &owners, true));
            }
        }
        for part in writes.chunks(TOGETHER) {
            self.firestore("post", ":commit", Some(&json!({ "writes": part })))?;
        }
        self.pull().map(|_| ())
    }

    /// What the person does in rio's own sign in.
    pub fn use_account(&self, what: &str, email: &str, password: &str) -> Result<(), String> {
        if !self.remote() {
            return Err("This app doesn't use an account.".into());
        }
        if !self.is_open() {
            return Err(CLOSED.into());
        }
        match what {
            "again" => return Ok(()),
            "move" => return self.settle(true),
            "stay" => return self.settle(false),
            _ => {}
        }
        let mut run = Run::new(&self.app, Arc::default(), Some(self));
        run.account(what, email, password);
        self.touch();
        run.halt.take().map_or(Ok(()), |h| Err(h.message))
    }
}

impl Run<'_> {
    /// Sends one request to Firestore. What isn't there is nothing, and any other refusal stops.
    fn firestore(&mut self, c: &Cloud, method: &str, end: &str, body: Option<&Json>) -> Option<Json> {
        let token = self.token(c);
        if self.halt.is_some() {
            return None;
        }
        let mut headers: Pairs = token.into_iter().map(|t| ("Authorization".into(), Value::Text(format!("Bearer {t}")))).collect();
        let mut send = Pairs::new();
        if let Some(b) = body {
            headers.push(("Content-Type".into(), Value::text("application/json")));
            send.push(("body".into(), Value::Text(b.to_string())));
        }
        send.push(("headers".into(), Value::map(headers)));
        let (status, body) = self.talk(method, &c.documents(end), &send)?;
        match status {
            404 if method == "get" => None,
            400.. => {
                self.no(status, &body);
                None
            }
            _ => Some(to_json(&body, false)),
        }
    }
}
