//! Keeps the records of the open app in memory, with the rules of the real store.

use crate::lang::{App, Data, Kind};
use crate::run::{Kept, Record, Records};
use crate::session::lock;
use crate::vault::{Key, Tag};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Memory {
    records: Records,
    last: HashMap<String, i64>,
    notes: HashMap<String, String>,
    files: HashMap<String, (String, String, Vec<u8>)>,
    /// Who is signed in to Firebase, and whether the browser should remember it.
    person: Option<String>,
    remember: bool,
    /// An example of the site, where pretend services answer: any key does.
    pretend: bool,
}

static MEMORY: Mutex<Option<Memory>> = Mutex::new(None);

fn memory<T>(f: impl FnOnce(&mut Memory) -> T) -> T {
    f(lock(&MEMORY).get_or_insert_with(Memory::default))
}

pub fn clear() {
    *lock(&MEMORY) = None;
}

pub fn kept(remember: bool, person: Option<&str>) {
    memory(|m| (m.remember, m.person) = (remember, person.map(String::from)));
}

pub fn pretend() {
    memory(|m| m.pretend = true);
}

pub fn is_plain(_: &Path) -> bool {
    false
}
pub fn plain_tag(_: &Path) -> Option<Tag> {
    None
}
pub fn encrypt_old(_: &Path, _: &Key) -> Result<(), String> {
    Ok(())
}
pub fn mend(_: &Path) {}

pub struct Store {
    pub path: PathBuf,
    key: Key,
    cache: Option<Arc<Records>>,
}

fn columns(d: &Data) -> Vec<&str> {
    d.fields.iter().filter(|f| !matches!(f.kind, Kind::Many(_))).map(|f| f.name.as_str()).collect()
}

fn owns(app: &App, owner: &str, data: &str) -> bool {
    app.data(owner).is_some_and(|d| d.fields.iter().any(|f| matches!(&f.kind, Kind::Many(t) if t == data)))
}

impl Store {
    pub fn open(path: &Path, key: &Key, _: &App) -> Result<Store, String> {
        Ok(Store { path: path.to_path_buf(), key: key.clone(), cache: None })
    }
    pub fn key(&self) -> &Key {
        &self.key
    }
    pub fn note(&self, key: &str) -> Option<String> {
        memory(|m| m.notes.get(key).cloned())
    }
    pub fn set_note(&self, key: &str, value: &str) -> Result<(), String> {
        memory(|m| m.notes.insert(key.into(), value.into()));
        Ok(())
    }
    pub fn secret(&self, name: &str) -> Option<String> {
        memory(|m| match name == crate::cloud::KEPT {
            true => m.person.clone(),
            false => m.pretend.then(|| "demo".to_string()),
        })
    }
    pub fn set_secret(&self, name: &str, value: &str) -> Result<(), String> {
        if name == crate::cloud::KEPT && memory(|m| {
            m.person = Some(value.into());
            m.remember
        }) {
            crate::wire::tell("keep", value.as_bytes());
        }
        Ok(())
    }
    pub fn file(&self, id: &str) -> Option<Kept> {
        memory(|m| m.files.get(id).map(|(name, kind, bytes)| Kept { name: name.clone(), kind: kind.clone(), bytes: bytes.clone() }))
    }
    pub fn keep(&self, f: &Kept) -> Result<String, String> {
        let id = uuid::Uuid::new_v4().to_string();
        self.keep_as(&id, f).map(|_| id)
    }
    pub fn keep_as(&self, id: &str, f: &Kept) -> Result<(), String> {
        memory(|m| m.files.insert(id.into(), (f.name.clone(), f.kind.clone(), f.bytes.clone())));
        Ok(())
    }

    /// Fields that the code doesn't have now stay in memory, and only don't show.
    pub fn records(&mut self, app: &App) -> Result<Arc<Records>, String> {
        if let Some(c) = &self.cache {
            return Ok(c.clone());
        }
        let one = |d: &Data, r: &Record| {
            let cols = columns(d);
            let mut r = r.clone();
            r.values.retain(|k, _| cols.contains(&k.as_str()));
            r.owners.retain(|o, _| owns(app, o, &d.name));
            r
        };
        let list = |m: &Memory, d: &Data| m.records.get(&d.name).into_iter().flatten().map(|r| one(d, r)).collect();
        let all = Arc::new(memory(|m| app.data.iter().map(|d| (d.name.clone(), list(m, d))).collect()));
        self.cache = Some(all);
        self.records(app)
    }

    pub fn save(
        &mut self,
        app: &App,
        data: &str,
        id: Option<i64>,
        values: &BTreeMap<String, String>,
        owner: Option<(&str, i64)>,
    ) -> Result<i64, String> {
        let cols = columns(app.data(data).ok_or("Unknown data.")?);
        if let Some(bad) = values.keys().find(|k| !cols.contains(&k.as_str())) {
            return Err(format!("\"{data}\" has no \"{bad}\"."));
        }
        if values.is_empty() && owner.is_none() && id.is_none() {
            return Err("Nothing to save.".into());
        }
        let mut values = values.clone();
        let mut owners = BTreeMap::new();
        self.cache = None;
        memory(|m| {
            if let Some((o, owner_id)) = owner {
                if !owns(app, o, data) {
                    return Err(format!("\"{o}\" has no list of \"{data}\"."));
                }
                if !m.records.get(o).into_iter().flatten().any(|r| r.id == owner_id) {
                    return Err(format!("This {o} no longer exists."));
                }
                match app.link(o, data) {
                    Some(field) => drop(values.insert(field.to_string(), owner_id.to_string())),
                    None => drop(owners.insert(o.to_string(), owner_id)),
                }
            }
            let list = m.records.entry(data.to_string()).or_default();
            match id {
                Some(id) => {
                    let r = list.iter_mut().find(|r| r.id == id).ok_or_else(|| format!("This {data} no longer exists."))?;
                    r.values.extend(values);
                    r.owners.extend(owners);
                    Ok(id)
                }
                None => {
                    let last = m.last.entry(data.to_string()).or_default();
                    *last += 1;
                    list.push(Record { id: *last, values, owners });
                    Ok(*last)
                }
            }
        })
    }

    /// Deletes a record and the records that belong to it.
    pub fn delete(&mut self, app: &App, data: &str, id: i64) -> Result<(), String> {
        app.data(data).ok_or("Unknown data.")?;
        self.cache = None;
        memory(|m| {
            let mut todo = vec![(data.to_string(), id)];
            while let Some((d, id)) = todo.pop() {
                let Some(list) = m.records.get_mut(&d) else { continue };
                let before = list.len();
                list.retain(|r| r.id != id);
                if list.len() == before {
                    continue;
                }
                for f in &app.data(&d).expect("data exists").fields {
                    let Kind::Many(target) = &f.kind else { continue };
                    let link = app.link(&d, target);
                    let mine = |r: &&Record| match link.and_then(|l| r.values.get(l)) {
                        Some(v) => *v == id.to_string(),
                        None => r.owners.get(&d) == Some(&id),
                    };
                    todo.extend(m.records.get(target).into_iter().flatten().filter(mine).map(|r| (target.clone(), r.id)));
                }
            }
        });
        Ok(())
    }
}
