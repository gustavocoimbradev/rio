//! Programs to share: a copy of Rio with an app written at its end.
//!
//! Layout: the program, the app, its length in 8 bytes and the mark. The app is JSON with
//! its id, its code and its pictures.

use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value as Json};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const MARK: &[u8; 8] = b"RIO-APP2";
const TAIL: u64 = 16;

#[derive(Debug, Clone, PartialEq)]
pub struct Bundle {
    /// Stays the same between versions, so a new one finds the data of the one before.
    pub id: String,
    pub source: String,
    pub assets: BTreeMap<String, Vec<u8>>,
}

impl Bundle {
    fn read(text: &[u8]) -> Option<Bundle> {
        let j: Json = serde_json::from_slice(text).ok()?;
        let assets = j["assets"].as_object()?.iter().map(|(n, v)| Some((n.clone(), STANDARD.decode(v.as_str()?).ok()?)));
        Some(Bundle { id: j["id"].as_str()?.into(), source: j["source"].as_str()?.into(), assets: assets.collect::<Option<_>>()? })
    }
    fn write(&self) -> Vec<u8> {
        let assets: BTreeMap<_, _> = self.assets.iter().map(|(n, b)| (n, STANDARD.encode(b))).collect();
        json!({ "id": self.id, "source": self.source, "assets": assets }).to_string().into_bytes()
    }
}

#[cfg_attr(not(any(windows, test)), allow(dead_code))]
/// The app written at the end of a program, if there is one.
pub fn embedded(program: &Path) -> Option<Bundle> {
    let mut f = File::open(program).ok()?;
    let size = f.metadata().ok()?.len();
    let mut tail = [0; TAIL as usize];
    f.seek(SeekFrom::Start(size.checked_sub(TAIL)?)).ok()?;
    f.read_exact(&mut tail).ok()?;
    let (length, mark) = tail.split_at(8);
    if mark != MARK {
        return None;
    }
    let length = u64::from_le_bytes(length.try_into().ok()?);
    f.seek(SeekFrom::Start(size.checked_sub(TAIL)?.checked_sub(length)?)).ok()?;
    let mut text = Vec::new();
    f.take(length).read_to_end(&mut text).ok()?;
    Bundle::read(&text)
}

#[cfg_attr(not(any(windows, test)), allow(dead_code))]
/// Joins Rio and an app in one program. The person's data is not part of it.
pub fn build(rio: &[u8], app: &Bundle) -> Vec<u8> {
    let mut out = rio.to_vec();
    let app = app.write();
    out.extend_from_slice(&app);
    out.extend_from_slice(&(app.len() as u64).to_le_bytes());
    out.extend_from_slice(MARK);
    out
}
