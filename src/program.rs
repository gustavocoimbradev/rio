//! Programs to share: a copy of Nyx with an app written at its end.
//!
//! Layout: the program, the app's text, its length in 8 bytes and the mark.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const MARK: &[u8; 8] = b"NYX-APP1";
const TAIL: u64 = 16;

/// The app written at the end of a program, if there is one.
pub fn embedded(program: &Path) -> Option<String> {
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
    String::from_utf8(text).ok()
}

/// Joins Nyx and an app in one program. The person's data is not part of it.
pub fn build(nyx: &[u8], source: &str) -> Vec<u8> {
    let mut out = nyx.to_vec();
    out.extend_from_slice(source.as_bytes());
    out.extend_from_slice(&(source.len() as u64).to_le_bytes());
    out.extend_from_slice(MARK);
    out
}
