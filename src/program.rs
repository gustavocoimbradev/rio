//! Programs to share: a copy of rio with an app written at its end.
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
    /// A picture in PNG, when the app doesn't use the one of rio.
    pub icon: Option<Vec<u8>>,
}

impl Bundle {
    fn read(text: &[u8]) -> Option<Bundle> {
        let j: Json = serde_json::from_slice(text).ok()?;
        let assets = j["assets"].as_object()?.iter().map(|(n, v)| Some((n.clone(), STANDARD.decode(v.as_str()?).ok()?)));
        let icon = j["icon"].as_str().and_then(|i| STANDARD.decode(i).ok());
        Some(Bundle { id: j["id"].as_str()?.into(), source: j["source"].as_str()?.into(), assets: assets.collect::<Option<_>>()?, icon })
    }
    fn write(&self) -> Vec<u8> {
        let assets: BTreeMap<_, _> = self.assets.iter().map(|(n, b)| (n, STANDARD.encode(b))).collect();
        json!({ "id": self.id, "source": self.source, "assets": assets, "icon": self.icon.as_ref().map(|i| STANDARD.encode(i)) }).to_string().into_bytes()
    }
}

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

/// The systems a program can be made for: the name of rio there, and how its programs start.
pub const WINDOWS: (&str, &[u8]) = ("rio.exe", b"MZ");
pub const LINUX: (&str, &[u8]) = ("rio-linux", b"\x7fELF");
const HERE: &str = if cfg!(windows) { WINDOWS.0 } else { LINUX.0 };
const RELEASES: &str = "https://github.com/gustavocoimbradev/rio/releases/download";

/// rio for a system: this same one, or the one for the other system, which is downloaded once.
pub fn rio_for((name, start): (&str, &[u8])) -> Result<Vec<u8>, String> {
    let read = |p: &Path| std::fs::read(p).map_err(|e| format!("Could not read rio: {e}"));
    let good = |b: &[u8]| b.starts_with(start) && b.len() > 1_000_000;
    // Used to test, and by who builds rio.
    if let Some(folder) = std::env::var_os("RIO_PROGRAMS") {
        return read(&Path::new(&folder).join(name));
    }
    if name == HERE && cfg!(window) {
        return read(&std::env::current_exe().map_err(|e| format!("Could not read rio: {e}"))?);
    }
    let version = env!("CARGO_PKG_VERSION");
    let folder = crate::home::folder()?.join("programs");
    let kept = folder.join(format!("{version}-{name}"));
    if let Some(b) = std::fs::read(&kept).ok().filter(|b| good(b)) {
        return Ok(b);
    }
    let bytes = crate::ai::bring(&format!("{RELEASES}/v{version}/{name}")).ok().filter(|b| good(b));
    let bytes = bytes.ok_or("Could not download rio for this system. Check the internet and try again: it is needed only the first time.")?;
    // The ones of older versions aren't needed anymore.
    let _ = std::fs::remove_dir_all(&folder);
    let _ = std::fs::create_dir_all(&folder).and_then(|_| std::fs::write(&kept, &bytes));
    Ok(bytes)
}

/// The icon of Windows: the same picture in many sizes.
fn ico(pictures: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut out = vec![0, 0, 1, 0];
    out.extend_from_slice(&(pictures.len() as u16).to_le_bytes());
    let mut at = 6 + 16 * pictures.len() as u32;
    for (size, png) in pictures {
        // 256 is written as zero.
        out.extend_from_slice(&[*size as u8, *size as u8, 0, 0, 1, 0, 32, 0]);
        out.extend_from_slice(&(png.len() as u32).to_le_bytes());
        out.extend_from_slice(&at.to_le_bytes());
        at += png.len() as u32;
    }
    pictures.iter().for_each(|(_, png)| out.extend_from_slice(png));
    out
}

/// Changes the icon that a program of Windows shows in its folder.
pub fn with_icon(rio: Vec<u8>, pictures: &[(u32, Vec<u8>)]) -> Result<Vec<u8>, String> {
    let trouble = |e: &dyn std::fmt::Display| format!("Could not put this icon in the program: {e}");
    let mut image = editpe::Image::parse(rio).map_err(|e| trouble(&e))?;
    let mut inside = image.resource_directory().cloned().unwrap_or_default();
    inside.set_main_icon(ico(pictures)).map_err(|e| trouble(&e))?;
    image.set_resource_directory(inside).map_err(|e| trouble(&e))?;
    Ok(image.data().to_vec())
}

/// Joins rio and an app in one program. The person's data is not part of it.
pub fn build(rio: &[u8], app: &Bundle) -> Vec<u8> {
    let mut out = rio.to_vec();
    let app = app.write();
    out.extend_from_slice(&app);
    out.extend_from_slice(&(app.len() as u64).to_le_bytes());
    out.extend_from_slice(MARK);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_inside_a_program_comes_out_the_same() {
        let app = Bundle { id: "a".into(), source: "app \"A\"".into(), assets: BTreeMap::from([("x.png".into(), vec![1, 2])]), icon: Some(vec![9]) };
        let at = std::env::temp_dir().join(format!("rio-bundle-{}", std::process::id()));
        for app in [Bundle { icon: None, ..app.clone() }, app] {
            std::fs::write(&at, build(b"program", &app)).unwrap();
            assert_eq!(embedded(&at), Some(app));
        }
        std::fs::remove_file(&at).unwrap();
    }

    #[test]
    fn an_icon_lists_where_each_size_is() {
        let i = ico(&[(256, vec![1; 5]), (16, vec![2; 3])]);
        assert_eq!((i[4], i[6], i[22]), (2, 0, 16));
        assert_eq!(u32::from_le_bytes(i[34..38].try_into().unwrap()), 43);
        assert_eq!(&i[43..], [2, 2, 2]);
    }
}
