//! Keeps the records of an app in one encrypted SQLite file.
//!
//! Columns have no type, so everything stays exactly as it was typed. Names come from the
//! language, which only allows lowercase letters, digits and "_", and are always quoted.
//! Tables that start with "_" belong to rio.

use crate::lang::{App, Data, Kind};
use crate::run::{Kept, Record, Records};
use crate::value::FILE;
use crate::vault::{Key, Tag};
use rusqlite::{params_from_iter, types::Value as Sql, Connection, OptionalExtension};
use std::collections::{BTreeMap, HashSet};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use zeroize::Zeroizing;

const PLAIN: &[u8] = b"SQLite format 3\0";
const OWN: &str = "
    CREATE TABLE IF NOT EXISTS _nyx (key TEXT PRIMARY KEY, value TEXT);
    CREATE TABLE IF NOT EXISTS _secrets (key TEXT PRIMARY KEY, value TEXT);
    CREATE TABLE IF NOT EXISTS _files (id TEXT PRIMARY KEY, name TEXT, kind TEXT, bytes BLOB);";

fn stamp() -> String {
    chrono::Local::now().format("%Y%m%d-%H%M%S%3f").to_string()
}

fn beside(path: &Path, end: &str) -> PathBuf {
    PathBuf::from(format!("{}.{end}", path.display()))
}

/// The key as SQLCipher reads it. It is made of digits only, so quoting is safe.
fn quoted(key: &Key) -> Zeroizing<String> {
    let mut s = Zeroizing::new(String::with_capacity(72));
    s.push_str("\"x'");
    for b in key.iter() {
        for half in [b >> 4, b & 15] {
            s.push(char::from_digit(half as u32, 16).expect("a half byte"));
        }
    }
    s.push_str("'\"");
    s
}

fn connect(path: &Path, key: Option<&Key>) -> rusqlite::Result<Connection> {
    let db = Connection::open(path)?;
    db.busy_timeout(std::time::Duration::from_secs(5))?;
    if let Some(k) = key {
        db.execute_batch(&Zeroizing::new(format!("PRAGMA key = {};", &**quoted(k))))?;
    }
    // Nothing may spill to the disk outside the encrypted file, and what is deleted is erased.
    db.execute_batch("PRAGMA temp_store = MEMORY; PRAGMA secure_delete = ON; PRAGMA trusted_schema = OFF; PRAGMA cipher_memory_security = ON;")?;
    db.query_row("SELECT COUNT(*) FROM sqlite_master", [], |_| Ok(()))?;
    Ok(db)
}

fn tables(db: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut q = db.prepare("SELECT name FROM main.sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")?;
    let names = q.query_map([], |r| r.get(0))?.collect();
    names
}

fn name(n: &str) -> String {
    format!("\"{}\"", n.replace('"', "\"\""))
}

// ---------------------------------------------------------------- data from versions without encryption

pub fn is_plain(path: &Path) -> bool {
    let mut head = [0; 16];
    std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)).is_ok() && head == PLAIN
}

/// Which app a file without encryption says it belongs to.
pub fn plain_tag(path: &Path) -> Option<Tag> {
    let db = connect(path, None).ok()?;
    let get = |key: &str| db.query_row("SELECT value FROM _nyx WHERE key = ?1", [key], |r| r.get::<_, String>(0)).ok();
    Some(Tag { name: get("name")?, file: get("file")?, hash: get("hash")?, used: get("used")? })
}

/// Erases a file, so its contents don't stay behind on the disk.
fn wipe(path: &Path) -> std::io::Result<()> {
    let mut f = std::fs::OpenOptions::new().write(true).open(path)?;
    let mut left = f.metadata()?.len();
    f.seek(SeekFrom::Start(0))?;
    let zeros = [0; 65536];
    while left > 0 {
        let n = left.min(zeros.len() as u64) as usize;
        f.write_all(&zeros[..n])?;
        left -= n as u64;
    }
    f.sync_all()?;
    drop(f);
    std::fs::remove_file(path)
}

/// Writes an encrypted twin and only trusts it after comparing every value.
fn encrypted_twin(path: &Path, key: &Key) -> Result<PathBuf, String> {
    let twin = beside(path, "new");
    let _ = std::fs::remove_file(&twin);
    let made = (|| -> rusqlite::Result<bool> {
        let db = connect(path, None)?;
        db.execute_batch(&Zeroizing::new(format!(
            "ATTACH '{}' AS safe KEY {};",
            twin.to_string_lossy().replace('\'', "''"),
            &**quoted(key)
        )))?;
        db.query_row("SELECT sqlcipher_export('safe')", [], |_| Ok(()))?;
        for t in tables(&db)? {
            let t = name(&t);
            let sql = format!(
                "SELECT (SELECT COUNT(*) FROM main.{t}) = (SELECT COUNT(*) FROM safe.{t})
                 AND NOT EXISTS (SELECT * FROM main.{t} EXCEPT SELECT * FROM safe.{t})
                 AND NOT EXISTS (SELECT * FROM safe.{t} EXCEPT SELECT * FROM main.{t})"
            );
            if !db.query_row(&sql, [], |r| r.get::<_, bool>(0))? {
                return Ok(false);
            }
        }
        db.execute_batch("DETACH safe")?;
        drop(db);
        let health: String = connect(&twin, Some(key))?.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
        Ok(health == "ok" && !is_plain(&twin))
    })();
    match made {
        Ok(true) => Ok(twin),
        bad => {
            let _ = std::fs::remove_file(&twin);
            Err(match bad {
                Err(e) => format!("Could not encrypt your data, so nothing was changed: {e}"),
                _ => "Could not encrypt your data, so nothing was changed.".into(),
            })
        }
    }
}

fn encrypt_file(path: &Path, key: &Key) -> Result<(), String> {
    let twin = encrypted_twin(path, key)?;
    let old = beside(path, "plain");
    let swap = std::fs::rename(path, &old).and_then(|_| {
        std::fs::rename(&twin, path).inspect_err(|_| {
            let _ = std::fs::rename(&old, path);
        })
    });
    swap.map_err(|e| format!("Could not encrypt your data, so nothing was changed: {e}"))?;
    wipe(&old).map_err(|e| format!("Your data was encrypted, but {} could not be erased: {e}", old.display()))
}

/// Encrypts data kept by an older version, and the backups of it.
pub fn encrypt_old(path: &Path, key: &Key) -> Result<(), String> {
    let start = format!("{}.backup-", path.file_name().unwrap_or_default().to_string_lossy());
    let around = path.parent().and_then(|d| std::fs::read_dir(d).ok());
    let backups = around.into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().starts_with(&start));
    for b in backups.map(|e| e.path()).filter(|p| is_plain(p)) {
        encrypt_file(&b, key)?;
    }
    encrypt_file(path, key)
}

/// Finishes what a power cut may have stopped in the middle of `encrypt_file`.
pub fn mend(folder: &Path) {
    for e in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let old = e.path();
        if old.extension().is_some_and(|e| e == "plain") {
            let path = old.with_extension("");
            if !path.exists() {
                let _ = std::fs::rename(&old, &path);
            } else if !is_plain(&path) {
                let _ = wipe(&old);
            }
        }
    }
}

// ---------------------------------------------------------------- the store

pub struct Store {
    db: Connection,
    pub path: PathBuf,
    key: Key,
    /// The copy made before the last change of structure, if there was one.
    pub backup: Option<PathBuf>,
    seen: i64,
    cache: Option<Arc<Records>>,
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
    pub fn open(path: &Path, key: &Key, app: &App) -> Result<Store, String> {
        let text = |e: rusqlite::Error| match e.sqlite_error_code() {
            Some(rusqlite::ErrorCode::NotADatabase) => "This data is encrypted with another key, or damaged.".to_string(),
            _ => format!("Could not open {}: {e}", path.display()),
        };
        let db = connect(path, Some(key)).map_err(text)?;
        db.execute_batch(OWN).map_err(text)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
        }
        let mut store = Store { db, path: path.to_path_buf(), key: key.clone(), backup: None, seen: -1, cache: None };
        store.prepare(app)?;
        store.drop_unused_files().map_err(text)?;
        Ok(store)
    }

    pub fn key(&self) -> &Key {
        &self.key
    }

    /// Creates what is missing. Nothing is ever removed, so taking a field out of the
    /// file only hides its values.
    fn prepare(&mut self, app: &App) -> Result<(), String> {
        let text = |e: rusqlite::Error| format!("Could not prepare your data: {e}");
        let mut changes = Vec::new();
        let mut has_tables = false;
        for d in &app.data {
            let have = existing(&self.db, &d.name).map_err(text)?;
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
            self.back_up()?;
        }
        let tx = self.db.transaction().map_err(text)?;
        for c in changes {
            tx.execute(&c, []).map_err(text)?;
        }
        tx.commit().map_err(text)
    }

    /// Keeps the file as it is now, still encrypted, next to it.
    fn back_up(&mut self) -> Result<(), String> {
        let to = beside(&self.path, &format!("backup-{}", stamp()));
        // Nobody can write while the file is copied.
        self.db.execute_batch("BEGIN IMMEDIATE").map_err(|e| format!("Could not back up: {e}"))?;
        let done = std::fs::copy(&self.path, &to);
        let _ = self.db.execute_batch("ROLLBACK");
        done.map_err(|e| format!("Could not back up: {e}"))?;
        self.backup = Some(to);
        Ok(())
    }

    // ------------------------------------------------------------ notes, secrets and files

    pub fn note(&self, key: &str) -> Option<String> {
        self.db.query_row("SELECT value FROM _nyx WHERE key = ?1", [key], |r| r.get(0)).optional().ok().flatten()
    }
    pub fn set_note(&self, key: &str, value: &str) -> Result<(), String> {
        let done = self.db.execute("INSERT OR REPLACE INTO _nyx VALUES (?1, ?2)", [key, value]);
        done.map(|_| ()).map_err(|e| format!("Could not save: {e}"))
    }
    pub fn secret(&self, key: &str) -> Option<String> {
        self.db.query_row("SELECT value FROM _secrets WHERE key = ?1", [key], |r| r.get(0)).optional().ok().flatten()
    }
    pub fn set_secret(&self, key: &str, value: &str) -> Result<(), String> {
        let done = match value {
            "" => self.db.execute("DELETE FROM _secrets WHERE key = ?1", [key]),
            v => self.db.execute("INSERT OR REPLACE INTO _secrets VALUES (?1, ?2)", [key, v]),
        };
        done.map(|_| ()).map_err(|e| format!("Could not save: {e}"))
    }
    pub fn file(&self, id: &str) -> Option<Kept> {
        let sql = "SELECT name, kind, bytes FROM _files WHERE id = ?1";
        let row = self.db.query_row(sql, [id], |r| Ok(Kept { name: r.get(0)?, kind: r.get(1)?, bytes: r.get(2)? }));
        row.optional().ok().flatten()
    }
    pub fn keep(&self, file: &Kept) -> Result<String, String> {
        let id = uuid::Uuid::new_v4().to_string();
        self.keep_as(&id, file).map(|_| id)
    }
    /// The same, for a file that already has an id.
    pub fn keep_as(&self, id: &str, file: &Kept) -> Result<(), String> {
        let done = self.db.execute("INSERT OR REPLACE INTO _files VALUES (?1, ?2, ?3, ?4)", (id, &file.name, &file.kind, &file.bytes));
        done.map(|_| ()).map_err(|e| format!("Could not save the file: {e}"))
    }

    /// Files that no record mentions anymore, even in fields the app no longer shows.
    fn drop_unused_files(&self) -> rusqlite::Result<()> {
        let mut q = self.db.prepare("SELECT id FROM _files")?;
        let mut unused: HashSet<String> = q.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        if unused.is_empty() {
            return Ok(());
        }
        for t in tables(&self.db)?.iter().filter(|t| !matches!(t.as_str(), "_files" | "_secrets")) {
            for c in existing(&self.db, t)? {
                let sql = format!("SELECT {0} FROM {1} WHERE {0} LIKE '%{FILE}%'", name(&c), name(t));
                let mut q = self.db.prepare(&sql)?;
                let mut rows = q.query([])?;
                while let Some(r) = rows.next()? {
                    let text: String = r.get(0)?;
                    for part in text.split(FILE).skip(1) {
                        unused.remove(part.get(..36).unwrap_or(""));
                    }
                }
            }
        }
        for id in unused {
            self.db.execute("DELETE FROM _files WHERE id = ?1", [id])?;
        }
        Ok(())
    }

    // ------------------------------------------------------------ copies

    /// Everything except the keys of services, as a database in memory.
    pub fn copy(&mut self, app: &str) -> Result<Zeroizing<Vec<u8>>, String> {
        let mut make = || {
            self.db.execute_batch("ATTACH ':memory:' AS copy KEY '';")?;
            self.db.query_row("SELECT sqlcipher_export('copy')", [], |_| Ok(()))?;
            self.db.execute_batch("PRAGMA copy.secure_delete = ON; DROP TABLE copy._secrets; DELETE FROM copy._nyx;")?;
            self.db.execute("INSERT INTO copy._nyx VALUES ('app', ?1)", [app])?;
            self.db.execute_batch("VACUUM copy")?;
            Ok(Zeroizing::new(self.db.serialize("copy")?.to_vec()))
        };
        let made = make();
        let _ = self.db.execute_batch("DETACH copy");
        made.map_err(|e: rusqlite::Error| format!("Could not make the copy: {e}"))
    }

    /// Replaces the data with a copy. The current data is kept as a backup first.
    pub fn restore(&mut self, bytes: &[u8], app: &App) -> Result<(), String> {
        let temp = beside(&self.path, "restore");
        let _ = std::fs::remove_file(&temp);
        let result = self.swap(&temp, bytes, app);
        let _ = std::fs::remove_file(&temp);
        result
    }

    fn swap(&mut self, temp: &Path, bytes: &[u8], app: &App) -> Result<(), String> {
        let text = |e: rusqlite::Error| format!("Could not read this copy: {e}");
        let mut copy = Connection::open_in_memory().map_err(text)?;
        copy.deserialize_read_exact("main", bytes, bytes.len(), true).map_err(text)?;
        copy.execute_batch("PRAGMA trusted_schema = OFF").map_err(text)?;
        let odd = "SELECT COUNT(*) FROM sqlite_master WHERE type NOT IN ('table', 'index') OR (sql IS NOT NULL AND sql NOT LIKE 'CREATE TABLE %')";
        if copy.query_row(odd, [], |r| r.get::<_, i64>(0)).map_err(text)? > 0 {
            return Err("This file is not a copy of rio data.".into());
        }
        if copy.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0)).map_err(text)? != "ok" {
            return Err("This copy is damaged.".into());
        }
        let of: String = copy
            .query_row("SELECT value FROM _nyx WHERE key = 'app'", [], |r| r.get(0))
            .map_err(|_| "This file is not a copy of rio data.")?;
        if of != app.name {
            return Err(format!("This copy belongs to another app: {of}."));
        }
        let to = temp.to_string_lossy().replace('\'', "''");
        copy.execute_batch(&Zeroizing::new(format!("ATTACH '{to}' AS safe KEY {};", &**quoted(&self.key)))).map_err(text)?;
        copy.query_row("SELECT sqlcipher_export('safe')", [], |_| Ok(())).map_err(text)?;
        copy.execute_batch("DETACH safe").map_err(text)?;
        drop(copy);
        // Opening it as this app proves it works before anything is replaced.
        let mut next = Store::open(temp, &self.key, app)?;
        next.records(app)?;
        for (table, get) in [("_secrets", "SELECT key, value FROM _secrets"), ("_nyx", "SELECT key, value FROM _nyx")] {
            let mut q = self.db.prepare(get).map_err(text)?;
            let rows = q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).map_err(text)?;
            for row in rows {
                let (k, v) = row.map_err(text)?;
                next.db.execute(&format!("INSERT OR REPLACE INTO {table} VALUES (?1, ?2)"), [k, v]).map_err(text)?;
            }
        }
        if let Some(b) = next.backup.take() {
            let _ = std::fs::remove_file(b);
        }
        drop(next);
        self.back_up()?;
        // The file can only be replaced while nothing holds it.
        self.db = Connection::open_in_memory().map_err(text)?;
        let moved = std::fs::rename(temp, &self.path);
        self.db = connect(&self.path, Some(&self.key)).map_err(text)?;
        self.cache = None;
        self.seen = -1;
        moved.map_err(|e| format!("Could not replace the data. Close other windows of this app and try again. ({e})"))
    }

    // ------------------------------------------------------------ records

    /// Every record. They stay in memory until something changes them, here or in another window.
    pub fn records(&mut self, app: &App) -> Result<Arc<Records>, String> {
        let now = self.db.query_row("PRAGMA data_version", [], |r| r.get::<_, i64>(0)).unwrap_or(-2);
        if let Some(c) = self.cache.as_ref().filter(|_| now == self.seen) {
            return Ok(c.clone());
        }
        let all = Arc::new(self.load(app).map_err(|e| format!("Could not read your data: {e}"))?);
        self.seen = now;
        self.cache = Some(all.clone());
        Ok(all)
    }

    fn load(&self, app: &App) -> rusqlite::Result<Records> {
        let mut out = Records::new();
        for d in &app.data {
            out.insert(d.name.clone(), self.load_some(app, d, None)?);
        }
        Ok(out)
    }

    fn load_some(&self, app: &App, d: &Data, only: Option<i64>) -> rusqlite::Result<Vec<Record>> {
        let cols = columns(d);
        let own = owners(app, &d.name);
        let list: String = cols
            .iter()
            .map(|c| format!(", CAST(\"{c}\" AS TEXT)"))
            .chain(own.iter().map(|o| format!(", \"_{o}\"")))
            .collect();
        let filter = if only.is_some() { "WHERE id = ?1" } else { "" };
        let mut q = self.db.prepare(&format!("SELECT id{list} FROM \"{}\" {filter} ORDER BY id", d.name))?;
        let rows = q.query_map(params_from_iter(only), |r| {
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
        rows.collect()
    }

    /// Creates a record, or changes only the given values of an existing one.
    pub fn save(
        &mut self,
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
            let sql = format!("SELECT COUNT(*) FROM \"{o}\" WHERE id = ?1");
            let found: i64 = self.db.query_row(&sql, [owner_id], |r| r.get(0)).map_err(|e| e.to_string())?;
            if found == 0 {
                return Err(format!("This {o} no longer exists."));
            }
            match app.link(o, data) {
                Some(field) => {
                    if let Some(i) = names.iter().position(|n| n == field) {
                        names.remove(i);
                        args.remove(i);
                    }
                    names.push(field.to_string());
                    args.push(Sql::Text(owner_id.to_string()));
                }
                None => {
                    names.push(format!("_{o}"));
                    args.push(Sql::Integer(owner_id));
                }
            }
        }
        let quoted: Vec<String> = names.iter().map(|n| format!("\"{n}\"")).collect();
        let id = match id {
            None if names.is_empty() => return Err("Nothing to save.".into()),
            None => {
                let marks = vec!["?"; names.len()].join(", ");
                let sql = format!("INSERT INTO \"{data}\" ({}) VALUES ({marks})", quoted.join(", "));
                self.db.execute(&sql, params_from_iter(args)).map_err(|e| e.to_string())?;
                self.db.last_insert_rowid()
            }
            Some(id) if names.is_empty() => id,
            Some(id) => {
                let sets: Vec<String> = quoted.iter().map(|q| format!("{q} = ?")).collect();
                args.push(Sql::Integer(id));
                let sql = format!("UPDATE \"{data}\" SET {} WHERE id = ?", sets.join(", "));
                if self.db.execute(&sql, params_from_iter(args)).map_err(|e| e.to_string())? == 0 {
                    return Err(format!("This {data} no longer exists."));
                }
                id
            }
        };
        let row = self.load_some(app, d, Some(id)).map_err(|e| e.to_string())?.pop();
        if let (Some(all), Some(row)) = (&mut self.cache, row) {
            let list = Arc::make_mut(all).entry(data.to_string()).or_default();
            match list.binary_search_by_key(&id, |r| r.id) {
                Ok(i) => list[i] = row,
                Err(i) => list.insert(i, row),
            }
        }
        Ok(id)
    }

    /// Deletes a record and the records that belong to it.
    pub fn delete(&mut self, app: &App, data: &str, id: i64) -> Result<(), String> {
        app.data(data).ok_or("Unknown data.")?;
        let mut gone = Vec::new();
        let tx = self.db.transaction().map_err(|e| e.to_string())?;
        let mut todo = vec![(data.to_string(), id)];
        while let Some((d, id)) = todo.pop() {
            if gone.contains(&(d.clone(), id)) {
                continue;
            }
            for f in &app.data(&d).expect("data exists").fields {
                if let Kind::Many(target) = &f.kind {
                    let mut mine = format!("\"_{d}\" = ?1");
                    if let Some(link) = app.link(&d, target) {
                        mine = format!("\"{link}\" = CAST(?1 AS TEXT) OR ({mine} AND \"{link}\" IS NULL)");
                    }
                    let mut q = tx.prepare(&format!("SELECT id FROM \"{target}\" WHERE {mine}")).map_err(|e| e.to_string())?;
                    let ids = q
                        .query_map([id], |r| r.get::<_, i64>(0))
                        .and_then(|rows| rows.collect::<rusqlite::Result<Vec<_>>>())
                        .map_err(|e| e.to_string())?;
                    todo.extend(ids.into_iter().map(|i| (target.clone(), i)));
                }
            }
            tx.execute(&format!("DELETE FROM \"{d}\" WHERE id = ?1"), [id]).map_err(|e| e.to_string())?;
            gone.push((d, id));
        }
        tx.commit().map_err(|e| e.to_string())?;
        if let Some(all) = &mut self.cache {
            let all = Arc::make_mut(all);
            for (d, id) in gone {
                if let Some(list) = all.get_mut(&d) {
                    list.retain(|r| r.id != id);
                }
            }
        }
        Ok(())
    }
}
