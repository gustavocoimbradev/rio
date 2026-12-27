//! Keeps the records in one SQLite file next to the app.
//!
//! Columns have no type, so everything stays exactly as it was typed. Names come from the
//! language, which only allows lowercase letters, digits and "_", and are always quoted.

use crate::eval::{Record, Records};
use crate::lang::{App, Data, Kind};
use crate::home::Origin;
use rusqlite::{params_from_iter, types::Value as Sql, Connection, OpenFlags};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A data file found on this computer and the app it says it belongs to.
#[derive(Debug, Clone, PartialEq)]
pub struct Known {
    pub path: PathBuf,
    pub name: String,
    pub file: String,
    pub hash: String,
    pub used: String,
    pub records: i64,
}

/// Reads what a data file says about itself. Other files give `None`.
pub fn identify(path: &Path) -> Option<Known> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    let get = |key: &str| db.query_row("SELECT value FROM _nyx WHERE key = ?1", [key], |r| r.get::<_, String>(0)).ok();
    let (name, file, hash, used) = (get("name")?, get("file")?, get("hash")?, get("used")?);
    let mut q = db
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name != '_nyx' AND name NOT LIKE 'sqlite_%'")
        .ok()?;
    let tables: Vec<String> = q.query_map([], |r| r.get(0)).ok()?.collect::<rusqlite::Result<_>>().ok()?;
    let count = |t: &String| {
        db.query_row(&format!("SELECT COUNT(*) FROM \"{}\"", t.replace('"', "\"\"")), [], |r| r.get::<_, i64>(0)).ok()
    };
    let records = tables.iter().filter_map(count).sum();
    Some(Known { path: path.to_path_buf(), name, file, hash, used, records })
}

/// Makes sure a file someone chose to restore is Nyx data and nothing else.
fn check_copy(path: &Path) -> Result<(), String> {
    let bad = || "This file is not a copy of Nyx data.".to_string();
    identify(path).ok_or_else(bad)?;
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|_| bad())?;
    let extras: i64 = db
        .query_row("SELECT COUNT(*) FROM sqlite_master WHERE type IN ('trigger', 'view')", [], |r| r.get(0))
        .map_err(|_| bad())?;
    let health: String = db.query_row("PRAGMA quick_check", [], |r| r.get(0)).map_err(|_| bad())?;
    if extras > 0 {
        return Err(bad());
    }
    if health != "ok" {
        return Err("This copy is damaged.".into());
    }
    Ok(())
}

fn stamp() -> String {
    chrono::Local::now().format("%Y%m%d-%H%M%S%3f").to_string()
}

pub struct Store {
    db: Connection,
    pub path: PathBuf,
    /// The copy made before the last change of structure, if there was one.
    pub backup: Option<PathBuf>,
}

fn columns(data: &Data) -> Vec<String> {
    data.fields.iter().filter(|f| !matches!(f.kind, Kind::Many(_))).map(|f| f.name.clone()).collect()
}

/// The data that own records of `name`.
fn owners(app: &App, name: &str) -> Vec<String> {
    app.data
        .iter()
        .filter(|d| d.fields.iter().any(|f| matches!(&f.kind, Kind::Many(t) if t == name)))
        .map(|d| d.name.clone())
        .collect()
}

fn existing(db: &Connection, table: &str) -> rusqlite::Result<Vec<String>> {
    let mut q = db.prepare("SELECT name FROM pragma_table_info(?1)")?;
    let names = q.query_map([table], |r| r.get(0))?.collect();
    names
}

impl Store {
    pub fn open(path: &Path, app: &App) -> Result<Store, String> {
        let text = |e: rusqlite::Error| format!("Could not open {}: {e}", path.display());
        let db = Connection::open(path).map_err(text)?;
        db.busy_timeout(std::time::Duration::from_secs(3)).map_err(text)?;
        let mut store = Store { db, path: path.to_path_buf(), backup: None };
        store.prepare(path, app).map_err(text)?;
        Ok(store)
    }

    /// Creates what is missing. Nothing is ever removed, so taking a field out of the
    /// file only hides its values.
    fn prepare(&mut self, path: &Path, app: &App) -> rusqlite::Result<()> {
        let mut changes = Vec::new();
        let mut has_tables = false;
        for d in &app.data {
            let have = existing(&self.db, &d.name)?;
            let links = owners(app, &d.name).into_iter().map(|o| format!("_{o}"));
            let wanted: Vec<String> = columns(d).into_iter().chain(links).collect();
            if have.is_empty() {
                let cols: String = wanted.iter().map(|c| format!(", \"{c}\"")).collect();
                changes.push(format!("CREATE TABLE \"{}\" (id INTEGER PRIMARY KEY AUTOINCREMENT{cols})", d.name));
            } else {
                has_tables = true;
                for c in wanted.iter().filter(|c| !have.contains(c)) {
                    changes.push(format!("ALTER TABLE \"{}\" ADD COLUMN \"{c}\"", d.name));
                }
            }
        }
        if changes.is_empty() {
            return Ok(());
        }
        if has_tables {
            let backup = PathBuf::from(format!("{}.backup-{}", path.display(), stamp()));
            self.db.execute("VACUUM INTO ?1", [backup.to_string_lossy()])?;
            self.backup = Some(backup);
        }
        let tx = self.db.transaction()?;
        for c in changes {
            tx.execute(&c, [])?;
        }
        tx.commit()
    }

    /// Writes inside the data file which app it belongs to.
    pub fn remember(&mut self, origin: &Origin) -> Result<(), String> {
        let mut write = || -> rusqlite::Result<()> {
            let tx = self.db.transaction()?;
            tx.execute("CREATE TABLE IF NOT EXISTS _nyx (key TEXT PRIMARY KEY, value TEXT)", [])?;
            let used = chrono::Utc::now().to_rfc3339();
            for (k, v) in [("name", &origin.name), ("file", &origin.file), ("hash", &origin.hash), ("used", &used)] {
                tx.execute("INSERT OR REPLACE INTO _nyx VALUES (?1, ?2)", [k, v])?;
            }
            tx.commit()
        };
        write().map_err(|e| format!("Could not write to {}: {e}", self.path.display()))
    }

    /// The whole data file, ready to be kept somewhere else.
    pub fn copy(&self) -> Result<Vec<u8>, String> {
        let temp = PathBuf::from(format!("{}.copy-{}", self.path.display(), stamp()));
        let made = self
            .db
            .execute("VACUUM INTO ?1", [temp.to_string_lossy()])
            .map_err(|e| e.to_string())
            .and_then(|_| std::fs::read(&temp).map_err(|e| e.to_string()));
        let _ = std::fs::remove_file(&temp);
        made.map_err(|e| format!("Could not make the copy: {e}"))
    }

    /// Replaces the data with a copy. The current data is kept as a backup first.
    pub fn restore(&mut self, bytes: &[u8], app: &App, origin: &Origin) -> Result<(), String> {
        let temp = PathBuf::from(format!("{}.restore-{}", self.path.display(), stamp()));
        let result = self.swap(&temp, bytes, app, origin);
        let _ = std::fs::remove_file(&temp);
        result
    }

    fn swap(&mut self, temp: &Path, bytes: &[u8], app: &App, origin: &Origin) -> Result<(), String> {
        std::fs::write(temp, bytes).map_err(|e| format!("Could not save the file: {e}"))?;
        check_copy(temp)?;
        // Opening it as this app proves it works before anything is replaced.
        let mut next = Store::open(temp, app)?;
        next.load(app).map_err(|e| format!("Could not read this copy: {e}"))?;
        next.remember(origin)?;
        if let Some(b) = next.backup.take() {
            let _ = std::fs::remove_file(b);
        }
        let backup = PathBuf::from(format!("{}.backup-{}", self.path.display(), stamp()));
        self.db.execute("VACUUM INTO ?1", [backup.to_string_lossy()]).map_err(|e| format!("Could not back up: {e}"))?;
        let source = std::mem::replace(&mut next.db, Connection::open_in_memory().map_err(|e| e.to_string())?);
        rusqlite::backup::Backup::new(&source, &mut self.db)
            .and_then(|b| b.run_to_completion(1000, std::time::Duration::ZERO, None))
            .map_err(|e| format!("Could not restore: {e}"))?;
        self.backup = Some(backup);
        Ok(())
    }

    pub fn load(&self, app: &App) -> rusqlite::Result<Records> {
        let mut out = Records::new();
        for d in &app.data {
            let cols = columns(d);
            let own = owners(app, &d.name);
            let list: String = cols
                .iter()
                .map(|c| format!(", CAST(\"{c}\" AS TEXT)"))
                .chain(own.iter().map(|o| format!(", \"_{o}\"")))
                .collect();
            let mut q = self.db.prepare(&format!("SELECT id{list} FROM \"{}\" ORDER BY id", d.name))?;
            let rows = q.query_map([], |r| {
                let mut rec = Record { id: r.get(0)?, ..Record::default() };
                for (i, c) in cols.iter().enumerate() {
                    if let Some(v) = r.get::<_, Option<String>>(i + 1)? {
                        rec.values.insert(c.clone(), v);
                    }
                }
                for (i, o) in own.iter().enumerate() {
                    if let Some(v) = r.get::<_, Option<i64>>(i + 1 + cols.len())? {
                        rec.owners.insert(o.clone(), v);
                    }
                }
                Ok(rec)
            })?;
            out.insert(d.name.clone(), rows.collect::<rusqlite::Result<_>>()?);
        }
        Ok(out)
    }

    /// Creates a record, or changes only the given values of an existing one.
    pub fn save(
        &self,
        app: &App,
        data: &str,
        id: Option<i64>,
        values: &BTreeMap<String, String>,
        owner: Option<(&str, i64)>,
    ) -> Result<i64, String> {
        let d = app.data(data).ok_or("Unknown data.")?;
        let cols = columns(d);
        if let Some(bad) = values.keys().find(|k| !cols.contains(k)) {
            return Err(format!("\"{data}\" has no \"{bad}\"."));
        }
        let mut names: Vec<String> = values.keys().cloned().collect();
        let mut args: Vec<Sql> = values.values().map(|v| Sql::Text(v.clone())).collect();
        if let Some((o, owner_id)) = owner {
            if !owners(app, data).iter().any(|x| x == o) {
                return Err(format!("\"{o}\" has no list of \"{data}\"."));
            }
            let found: i64 = self
                .db
                .query_row(&format!("SELECT COUNT(*) FROM \"{o}\" WHERE id = ?1"), [owner_id], |r| r.get(0))
                .map_err(|e| e.to_string())?;
            if found == 0 {
                return Err(format!("This {o} no longer exists."));
            }
            names.push(format!("_{o}"));
            args.push(Sql::Integer(owner_id));
        }
        if names.is_empty() {
            return Err("Nothing to save.".into());
        }
        let quoted: Vec<String> = names.iter().map(|n| format!("\"{n}\"")).collect();
        match id {
            None => {
                let marks = vec!["?"; names.len()].join(", ");
                let sql = format!("INSERT INTO \"{data}\" ({}) VALUES ({marks})", quoted.join(", "));
                self.db.execute(&sql, params_from_iter(args)).map_err(|e| e.to_string())?;
                Ok(self.db.last_insert_rowid())
            }
            Some(id) => {
                let sets: Vec<String> = quoted.iter().map(|q| format!("{q} = ?")).collect();
                args.push(Sql::Integer(id));
                let sql = format!("UPDATE \"{data}\" SET {} WHERE id = ?", sets.join(", "));
                match self.db.execute(&sql, params_from_iter(args)).map_err(|e| e.to_string())? {
                    0 => Err(format!("This {data} no longer exists.")),
                    _ => Ok(id),
                }
            }
        }
    }

    /// Deletes a record and the records that belong to it.
    pub fn delete(&mut self, app: &App, data: &str, id: i64) -> Result<(), String> {
        app.data(data).ok_or("Unknown data.")?;
        let tx = self.db.transaction().map_err(|e| e.to_string())?;
        let mut todo = vec![(data.to_string(), id)];
        while let Some((d, id)) = todo.pop() {
            for f in &app.data(&d).expect("data exists").fields {
                if let Kind::Many(target) = &f.kind {
                    let mut q = tx
                        .prepare(&format!("SELECT id FROM \"{target}\" WHERE \"_{d}\" = ?1"))
                        .map_err(|e| e.to_string())?;
                    let ids = q
                        .query_map([id], |r| r.get::<_, i64>(0))
                        .and_then(|rows| rows.collect::<rusqlite::Result<Vec<_>>>())
                        .map_err(|e| e.to_string())?;
                    todo.extend(ids.into_iter().map(|i| (target.clone(), i)));
                }
            }
            tx.execute(&format!("DELETE FROM \"{d}\" WHERE id = ?1"), [id]).map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())
    }
}
