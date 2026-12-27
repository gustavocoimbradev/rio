//! Finds which data file belongs to an app.
//!
//! Data files have random unique names and live in the user's data folder. Each one remembers
//! the app it belongs to, so it can be copied to another computer and still be recognized.

use crate::store::{self, Known};
use std::path::{Path, PathBuf};

pub struct Origin {
    pub name: String,
    pub file: String,
    pub hash: String,
}

impl Origin {
    pub fn new(name: &str, file: &Path, source: &str) -> Origin {
        let full = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
        let file = full.to_string_lossy().trim_start_matches(r"\\?\").to_string();
        Origin { name: name.to_string(), file, hash: fingerprint(source) }
    }
}

#[derive(Debug, PartialEq)]
pub enum Match {
    New,
    Found(PathBuf),
    /// It may be one of these. Only the person knows.
    Ask(Vec<Known>),
}

/// FNV-1a: stable between versions, which the standard hasher doesn't promise.
pub fn fingerprint(source: &str) -> String {
    let hash = source.replace("\r\n", "\n").bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    });
    format!("{hash:016x}")
}

pub fn folder() -> Result<PathBuf, String> {
    let var = |n: &str| std::env::var_os(n).filter(|v| !v.is_empty()).map(PathBuf::from);
    let dir = var("NYX_HOME").or_else(|| {
        if cfg!(windows) {
            var("LOCALAPPDATA").map(|p| p.join("Nyx"))
        } else if cfg!(target_os = "macos") {
            var("HOME").map(|p| p.join("Library/Application Support/Nyx"))
        } else {
            var("XDG_DATA_HOME").or_else(|| var("HOME").map(|p| p.join(".local/share"))).map(|p| p.join("nyx"))
        }
    });
    let dir = dir.ok_or("Could not find your data folder.")?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
    }
    Ok(dir)
}

pub fn new_file(dir: &Path) -> PathBuf {
    dir.join(format!("{}.db", uuid::Uuid::new_v4()))
}

pub fn find(dir: &Path, origin: &Origin) -> Match {
    let mut known: Vec<Known> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "db"))
        .filter_map(|p| store::identify(&p))
        .collect();
    known.sort_by(|a, b| b.used.cmp(&a.used));

    let only = |test: &dyn Fn(&Known) -> bool| {
        let hits: Vec<&Known> = known.iter().filter(|k| test(k)).collect();
        match hits.as_slice() {
            [one] => Some(one.path.clone()),
            _ => None,
        }
    };
    // The usual case: same file, same app.
    if let Some(p) = only(&|k| k.file == origin.file && k.name == origin.name) {
        return Match::Found(p);
    }
    // The same program, and its old place is empty: the file or the data was moved.
    if let Some(p) = only(&|k| k.hash == origin.hash && k.name == origin.name && !Path::new(&k.file).exists()) {
        return Match::Found(p);
    }
    let maybe: Vec<Known> = known.into_iter().filter(|k| k.file == origin.file || k.name == origin.name).collect();
    if maybe.is_empty() { Match::New } else { Match::Ask(maybe) }
}
