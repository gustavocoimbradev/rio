//! Finds which data file belongs to an app.
//!
//! Data files have random unique names and live in the user's data folder. The key next to
//! each one says which app it belongs to, and no other app gets it without asking the person.

use crate::store;
use crate::vault::{self, Tag};
use std::path::{Path, PathBuf};

/// A data file found on this computer and the app it belongs to.
#[derive(Debug, Clone, PartialEq)]
pub struct Known {
    pub path: PathBuf,
    pub tag: Tag,
}

/// Where an app came from, to recognize its data later.
pub fn origin(name: &str, file: &Path, source: &str) -> Tag {
    let full = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
    let file = full.to_string_lossy().trim_start_matches(r"\\?\").to_string();
    Tag { name: name.to_string(), file, hash: fingerprint(source), used: chrono::Utc::now().to_rfc3339() }
}

/// An app inside a program is known by its own id, wherever the program is.
pub fn program_origin(name: &str, id: &str, source: &str) -> Tag {
    let used = chrono::Utc::now().to_rfc3339();
    Tag { name: name.to_string(), file: format!("program {id}"), hash: fingerprint(source), used }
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

/// rio was called Nyx. Who used it then keeps the same folder, because programs shared at that time
/// still look for their data there.
fn named(at: &Path, now: &str, before: &str) -> PathBuf {
    let (now, before) = (at.join(now), at.join(before));
    if !now.exists() && before.exists() { before } else { now }
}

pub fn folder() -> Result<PathBuf, String> {
    let var = |n: &str| std::env::var_os(n).filter(|v| !v.is_empty()).map(PathBuf::from);
    let dir = var("RIO_HOME").or_else(|| {
        if cfg!(windows) {
            var("LOCALAPPDATA").map(|p| named(&p, "rio", "Nyx"))
        } else if cfg!(target_os = "macos") {
            var("HOME").map(|p| named(&p.join("Library/Application Support"), "rio", "Nyx"))
        } else {
            var("XDG_DATA_HOME").or_else(|| var("HOME").map(|p| p.join(".local/share"))).map(|p| named(&p, "rio", "nyx"))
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

pub fn find(dir: &Path, origin: &Tag) -> Match {
    store::mend(dir);
    let mut known: Vec<Known> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "db"))
        .filter_map(|path| {
            // Files from versions without encryption carry the same information inside.
            let tag = if store::is_plain(&path) { store::plain_tag(&path) } else { vault::tag(&path) };
            Some(Known { tag: tag?, path })
        })
        .collect();
    known.sort_by(|a, b| b.tag.used.cmp(&a.tag.used));

    let only = |test: &dyn Fn(&Tag) -> bool| {
        let hits: Vec<&Known> = known.iter().filter(|k| test(&k.tag)).collect();
        match hits.as_slice() {
            [one] => Some(one.path.clone()),
            _ => None,
        }
    };
    if origin.file.starts_with("program ") {
        // A new version of the same program may have another name.
        if let Some(p) = only(&|t| t.file == origin.file) {
            return Match::Found(p);
        }
    }
    // The usual case: same file, same app.
    if let Some(p) = only(&|t| t.file == origin.file && t.name == origin.name) {
        return Match::Found(p);
    }
    // The same code, and its old place is empty: the file was moved.
    let gone = |t: &Tag| !t.file.starts_with("program ") && !Path::new(&t.file).exists();
    if let Some(p) = only(&|t| t.hash == origin.hash && t.name == origin.name && gone(t)) {
        return Match::Found(p);
    }
    let maybe: Vec<Known> =
        known.into_iter().filter(|k| k.tag.file == origin.file || k.tag.name == origin.name).collect();
    if maybe.is_empty() { Match::New } else { Match::Ask(maybe) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_used_the_first_name_keeps_the_data() {
        let at = std::env::temp_dir().join(format!("rio-folder-{}", std::process::id()));
        assert_eq!(named(&at, "rio", "Nyx"), at.join("rio"));
        std::fs::create_dir_all(at.join("Nyx")).unwrap();
        assert_eq!(named(&at, "rio", "Nyx"), at.join("Nyx"));
        // A program from that time creating its own folder doesn't hide data that is already in the new one.
        std::fs::create_dir_all(at.join("rio")).unwrap();
        assert_eq!(named(&at, "rio", "Nyx"), at.join("rio"));
        std::fs::remove_dir_all(&at).unwrap();
    }
}
