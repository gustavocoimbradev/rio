//! A running app: its data, its states, what the person allowed and what runs behind.

use crate::api::Services;
use crate::cloud;
use crate::home::{self, Known, Match};
use crate::lang::{App, Expr};
use crate::run::{Halt, Host, Kept, Records, Run};
use crate::store::{self, Store};
use crate::value::{Pairs, Value};
use crate::vault::{self, Key, Tag};
use serde_json::{json, Value as Json};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

pub const API_KEY: &str = " api";

pub enum Gate {
    /// The person still has to say which data is theirs.
    Choose(Vec<Known>),
    Locked(PathBuf),
    Open(Store),
}

/// Something on the screen that can be used.
#[derive(Clone)]
pub enum Handle {
    Act(usize, Pairs),
    Place(Expr, Pairs),
    Visit(String),
}

#[derive(Default)]
pub struct Handles {
    pub next: u64,
    pub all: BTreeMap<u64, Handle>,
    starts: VecDeque<u64>,
    /// Pictures from other places, by the address the page knows them.
    pub remote: HashMap<String, String>,
}

impl Handles {
    pub fn add(&mut self, h: Handle) -> u64 {
        self.next += 1;
        self.all.insert(self.next, h);
        self.next
    }
    /// A click may come right after the screen changed, so the last few screens still count.
    pub fn new_screen(&mut self) {
        self.starts.push_back(self.next + 1);
        if self.starts.len() > 6 {
            let old = self.starts.pop_front();
            self.all = self.all.split_off(&old.unwrap_or(0));
        }
    }
}

pub struct Session {
    pub app: Arc<App>,
    tag: Tag,
    pub folder: PathBuf,
    gate: Mutex<Gate>,
    states: Mutex<HashMap<String, Value>>,
    pub logs: Mutex<VecDeque<(u64, String)>>,
    /// Grows with every change, so the page knows when to look again.
    pub changes: AtomicU64,
    pub handles: Mutex<Handles>,
    pub services: Mutex<Option<Services>>,
    pub online: Mutex<crate::online::Online>,
    started: AtomicBool,
}

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub const CLOSED: &str = "Open your data first.";

/// Each session counts its changes from a number of its own, so a page that saw another one always gets the data again.
static FIRST: AtomicU64 = AtomicU64::new(1);

impl Session {
    pub fn start(folder: PathBuf, app: App, tag: Tag) -> Result<Arc<Session>, String> {
        let found = home::find(&folder, &tag);
        let s = Session::new(folder, app, tag);
        match found {
            Match::New => s.open(&home::new_file(&s.folder), None)?,
            Match::Found(path) => s.open(&path, None)?,
            Match::Ask(choices) => *lock(&s.gate) = Gate::Choose(choices),
        }
        Ok(s)
    }

    /// The same data, after the code changed.
    pub fn again(folder: PathBuf, app: App, tag: Tag, data: &Path, key: Option<Key>) -> Result<Arc<Session>, String> {
        let s = Session::new(folder, app, tag);
        match key {
            Some(k) => s.open_with(data, &k)?,
            None => s.open(data, None)?,
        }
        Ok(s)
    }

    fn new(folder: PathBuf, app: App, tag: Tag) -> Arc<Session> {
        let s = Arc::new(Session {
            app: Arc::new(app),
            tag,
            folder,
            gate: Mutex::new(Gate::Choose(vec![])),
            states: Mutex::default(),
            logs: Mutex::default(),
            changes: AtomicU64::new(FIRST.fetch_add(1_000_000, Ordering::Relaxed)),
            handles: Mutex::default(),
            services: Mutex::default(),
            online: Mutex::default(),
            started: AtomicBool::new(false),
        });
        let states = {
            let mut run = Run::new(&s.app, Arc::default(), None);
            s.app.states.iter().map(|c| (c.name.clone(), run.eval(&c.expr))).collect()
        };
        *lock(&s.states) = states;
        s
    }

    fn open(&self, path: &Path, password: Option<&str>) -> Result<(), String> {
        let key = if store::is_plain(path) {
            // From a version without encryption. A key may be there if this was interrupted.
            let key = match vault::open(path, None) {
                Ok(vault::Opened::Key(k)) => k,
                _ => vault::new_key()?,
            };
            vault::write(path, &self.tag, &key, None)?;
            store::encrypt_old(path, &key)?;
            key
        } else if !path.exists() {
            let key = vault::new_key()?;
            vault::write(path, &self.tag, &key, None)?;
            key
        } else {
            match vault::open(path, password)? {
                vault::Opened::Key(k) => k,
                vault::Opened::NeedsPassword => {
                    *lock(&self.gate) = Gate::Locked(path.to_path_buf());
                    return Ok(());
                }
            }
        };
        self.open_with(path, &key)
    }

    fn open_with(&self, path: &Path, key: &Key) -> Result<(), String> {
        let store = Store::open(path, key, &self.app)?;
        vault::retag(path, &self.tag)?;
        // Who was signed in to the same service goes on signed in.
        let kept: Json = store.secret(cloud::KEPT).and_then(|k| serde_json::from_str(&k).ok()).unwrap_or_default();
        *lock(&self.gate) = Gate::Open(store);
        if self.app.options.cloud.as_ref().is_some_and(|c| kept["place"] == c.project.as_str()) {
            self.set_state(self.app.who(), crate::value::from_json(&kept["me"]));
            self.set_state(cloud::REFRESH, crate::value::from_json(&kept["refresh"]));
        }
        self.touch();
        Ok(())
    }

    /// Answers "which data is yours?". Nothing chosen means starting empty.
    pub fn choose(&self, choice: Option<usize>) -> Result<(), String> {
        let path = match (&*lock(&self.gate), choice) {
            (Gate::Choose(list), Some(i)) => list.get(i).ok_or("Unknown choice.")?.path.clone(),
            (Gate::Choose(_), None) => home::new_file(&self.folder),
            _ => return Ok(()),
        };
        self.open(&path, None)
    }

    pub fn unlock(&self, password: &str) -> Result<(), String> {
        let path = match &*lock(&self.gate) {
            Gate::Locked(p) => p.clone(),
            _ => return Ok(()),
        };
        self.open(&path, Some(password))
    }

    /// Creates, changes or takes away the password that opens the app.
    pub fn set_password(&self, now: &str, new: Option<&str>) -> Result<(), String> {
        let gate = lock(&self.gate);
        let Gate::Open(store) = &*gate else { return Err(CLOSED.into()) };
        if vault::is_locked(&store.path) {
            vault::open(&store.path, Some(now))?;
        }
        if let Some(p) = new {
            vault::check_new(p)?;
        }
        vault::write(&store.path, &self.tag, store.key(), new)
    }

    pub fn has_password(&self) -> bool {
        self.store(|s| Ok(vault::is_locked(&s.path))).unwrap_or(false)
    }

    pub fn data(&self) -> Option<(PathBuf, Option<Key>)> {
        match &*lock(&self.gate) {
            Gate::Open(s) => Some((s.path.clone(), Some(s.key().clone()))),
            Gate::Locked(p) => Some((p.clone(), None)),
            Gate::Choose(_) => None,
        }
    }

    pub fn store<T>(&self, f: impl FnOnce(&mut Store) -> Result<T, String>) -> Result<T, String> {
        match &mut *lock(&self.gate) {
            Gate::Open(s) => f(s),
            _ => Err(CLOSED.into()),
        }
    }

    pub fn is_open(&self) -> bool {
        matches!(&*lock(&self.gate), Gate::Open(_))
    }

    /// What the page shows while the data isn't open.
    pub fn waiting(&self) -> Option<Json> {
        if self.is_open() {
            return self.account();
        }
        match &*lock(&self.gate) {
            Gate::Open(_) => None,
            Gate::Locked(_) => Some(json!({ "app": self.app.name, "locked": true })),
            Gate::Choose(list) => {
                let list = list.iter().map(|k| json!({ "name": k.tag.name, "file": k.tag.file, "used": k.tag.used }));
                Some(json!({ "app": self.app.name, "choices": list.collect::<Vec<_>>() }))
            }
        }
    }

    pub fn touch(&self) {
        self.changes.fetch_add(1, Ordering::Relaxed);
    }

    // ------------------------------------------------------------ permission

    /// What the app wants to reach, written so that any change asks again.
    fn wants(&self) -> Option<String> {
        let o = &self.app.options;
        if o.connects.is_empty() && o.api.is_none() {
            return None;
        }
        Some(format!("{} | {} | {}", o.connects.join(","), o.api.unwrap_or(0), o.network))
    }

    pub fn permission(&self) -> Json {
        let Some(wants) = self.wants() else { return Json::Null };
        let said = self.store(|s| Ok(s.note("permission"))).ok().flatten().unwrap_or_default();
        let answer = match said.split_once(' ') {
            Some((a, w)) if w == wants => json!(a == "yes"),
            _ => Json::Null,
        };
        let o = &self.app.options;
        json!({ "answer": answer, "connects": o.connects, "api": o.api, "network": o.network })
    }

    pub fn permit(&self, yes: bool) -> Result<(), String> {
        let wants = self.wants().ok_or("This app doesn't ask for anything.")?;
        self.store(|s| s.set_note("permission", &format!("{} {wants}", if yes { "yes" } else { "no" })))
    }

    pub fn permitted(&self) -> bool {
        self.permission()["answer"] == true
    }

    /// The key other programs use to talk to the API of this app.
    pub fn api_key(&self, renew: bool) -> Result<String, String> {
        self.store(|s| match s.secret(API_KEY).filter(|_| !renew) {
            Some(k) => Ok(k),
            None => {
                let k = vault::new_token()?;
                s.set_secret(API_KEY, &k)?;
                Ok(k)
            }
        })
    }

    // ------------------------------------------------------------ running

    /// Does what `start` says, once, as soon as the app can do it.
    pub fn begin(&self) {
        if self.app.start.is_empty() || self.started.load(Ordering::Relaxed) || !self.is_open() || !self.ready() || self.left_here() > 0 {
            return;
        }
        let ready = self.app.options.connects.is_empty() || self.permitted();
        if ready && !self.started.swap(true, Ordering::Relaxed) {
            self.act(|run| drop(run.act(&run.app.start)));
        }
    }

    /// Runs something that may change the data. Gives what the page has to do next.
    pub fn act(&self, f: impl FnOnce(&mut Run)) -> Vec<Json> {
        let mut run = Run::new(&self.app, self.records(), Some(self));
        if let ((), Err(message)) = self.together(|| f(&mut run)) {
            run.halt = Some(Halt { message, meant: false });
        }
        let mut effects = std::mem::take(&mut run.effects);
        if let Some(Halt { message, meant }) = run.halt.take() {
            if !meant {
                self.log(format!("Problem: {message}"));
            }
            if !message.is_empty() {
                effects.push(json!({ "do": "say", "text": message, "bad": true }));
            }
        }
        self.touch();
        effects
    }
}

impl Host for Session {
    fn records(&self) -> Arc<Records> {
        if self.remote() {
            return self.online_records();
        }
        self.store(|s| s.records(&self.app)).unwrap_or_else(|e| {
            if e != CLOSED {
                self.log(e);
            }
            Arc::default()
        })
    }
    fn save(&self, data: &str, id: Option<i64>, values: &BTreeMap<String, String>, owner: Option<(&str, i64)>) -> Result<i64, String> {
        let mut values = values.clone();
        if let Some(d) = self.app.data(data) {
            cloud::hide_passwords(d, &mut values)?;
        }
        if let (true, Some(id)) = (values.is_empty(), id) {
            return Ok(id);
        }
        if self.remote() {
            return self.save_online(data, id, &values, owner);
        }
        self.store(|s| s.save(&self.app, data, id, &values, owner))
    }
    fn delete(&self, data: &str, id: i64) -> Result<(), String> {
        if self.remote() {
            return self.delete_online(data, id);
        }
        self.store(|s| s.delete(&self.app, data, id))
    }
    fn state(&self, name: &str) -> Value {
        lock(&self.states).get(name).cloned().unwrap_or(Value::Empty)
    }
    fn set_state(&self, name: &str, value: Value) {
        let id = |v: Option<&Value>| v.and_then(|v| v.key("id")).cloned();
        let new = id(Some(&value));
        let old = lock(&self.states).insert(name.into(), value);
        if self.app.options.database && name == self.app.who() && id(old.as_ref()) != new {
            self.forget_records();
            // With its own sign in, the code decides what to do after it.
            if self.app.options.asks {
                self.started.store(false, Ordering::Relaxed);
            }
        }
        if name == cloud::ME || name == cloud::ACCOUNT {
            // What another person had on the screen can't be used any more.
            lock(&self.handles).all.clear();
        }
    }
    fn secret(&self, name: &str) -> Option<String> {
        self.store(|s| Ok(s.secret(name))).ok().flatten()
    }
    fn remember(&self, name: &str, value: &str) -> Result<(), String> {
        self.store(|s| s.set_secret(name, value))
    }
    fn file(&self, id: &str) -> Option<Kept> {
        let here = self.store(|s| Ok(s.file(id))).ok().flatten();
        here.or_else(|| self.remote().then(|| self.bring_file(id)).flatten())
    }
    fn keep(&self, file: Kept) -> Result<String, String> {
        self.store(|s| s.keep(&file))
    }
    fn online(&self) -> Result<(), String> {
        if self.permitted() {
            return Ok(());
        }
        Err("This app isn't allowed to use the internet. Change it in File, Permissions.".into())
    }
    fn log(&self, text: String) {
        let mut logs = lock(&self.logs);
        let n = logs.back().map_or(1, |l| l.0 + 1);
        logs.push_back((n, text));
        while logs.len() > 500 {
            logs.pop_front();
        }
        drop(logs);
        self.touch();
    }
    fn refresh(&self) -> Result<(), String> {
        if self.remote() { self.pull().map(|_| ()) } else { Ok(()) }
    }
}

/// Runs with room for functions that call themselves many times.
pub fn deep<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        let big = std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(s, f).expect("a thread can start");
        big.join().unwrap_or_else(|e| std::panic::resume_unwind(e))
    })
}
