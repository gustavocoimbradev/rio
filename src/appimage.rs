//! An app for Linux as an AppImage: one file that any system of today opens, and that the tools for
//! AppImages understand.
//!
//! rio already is a program that runs alone, so it does the part that is usually of the runtime, and nothing
//! has to be mounted to open the app. After it comes a small disk image, in the format SquashFS, with what the
//! tools look for: the name, the icon and the entry for the menu.

use crate::program::Bundle;

pub const ICON: &str = include_str!("../assets/rio.svg");
const MARK: &[u8] = b"AI\x02";
/// Runs the file this came from, for the tools that open what is inside.
const RUN: &str = "#!/bin/sh\n[ -x \"$APPIMAGE\" ] && exec \"$APPIMAGE\" \"$@\"\necho \"Open the .AppImage file itself.\" >&2\nexit 1\n";

/// The name that joins a window to its entry in the menu.
pub fn entry_of(app: &Bundle) -> String {
    format!("rio-app-{}", app.id.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>())
}

/// A text for one line of an entry of the menu.
pub fn plain(text: &str) -> String {
    text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().replace('\\', "\\\\")
}

pub struct Inside {
    pub name: String,
    pub bytes: Vec<u8>,
    pub runs: bool,
}

/// What is in the disk image, in the order of the names.
pub fn inside(app: &Bundle) -> Vec<Inside> {
    let entry = entry_of(app);
    let title = crate::lang::parse(&app.source).map_or_else(|_| "rio".into(), |a| a.name);
    let menu = format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec=AppRun\nIcon={entry}\nStartupWMClass={entry}\nTerminal=false\nCategories=Utility;\n",
        plain(&title)
    );
    let (kind, icon) = app.icon.clone().map_or(("svg", ICON.as_bytes().to_vec()), |i| ("png", i));
    let file = |name: String, bytes: Vec<u8>, runs| Inside { name, bytes, runs };
    let mut all = vec![
        file(".DirIcon".into(), icon.clone(), false),
        file("AppRun".into(), RUN.into(), true),
        file(format!("{entry}.desktop"), menu.into_bytes(), false),
        file(format!("{entry}.{kind}"), icon, false),
    ];
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

/// Where the program ends and the disk image starts: after the table of sections, which is the last part.
pub fn end_of(program: &[u8]) -> Option<usize> {
    let number = |at: usize, size: usize| Some(program.get(at..at + size)?.iter().rev().fold(0usize, |n, b| n << 8 | *b as usize));
    let long = program.starts_with(b"\x7fELF\x02\x01");
    long.then_some(())?;
    number(40, 8)?.checked_add(number(58, 2)? * number(60, 2)?).filter(|e| *e <= program.len())
}

/// Turns rio for Linux into the start of an AppImage. The app itself goes after it, as in any other program.
pub fn build(mut rio: Vec<u8>, app: &Bundle) -> Result<Vec<u8>, String> {
    let end = end_of(&rio).ok_or("This isn't a program for Linux.")?;
    rio.truncate(end);
    rio[8..11].copy_from_slice(MARK);
    rio.extend(disk(&inside(app)));
    Ok(rio)
}

const BLOCK: usize = 128 << 10;
const NONE: u64 = u64::MAX;

/// A part of the tables, kept as it is instead of compressed.
fn table(bytes: &[u8]) -> Vec<u8> {
    assert!(bytes.len() <= 8192, "a few files fit in one part");
    let mut out = (bytes.len() as u16 | 0x8000).to_le_bytes().to_vec();
    out.extend_from_slice(bytes);
    out
}

/// A SquashFS 4.0 with one folder and these files.
fn disk(files: &[Inside]) -> Vec<u8> {
    let mut out = vec![0; 96];
    let (mut nodes, mut list) = (Vec::new(), Vec::new());
    let count = files.len() as u32;
    let put = |to: &mut Vec<u8>, short: &[u16], long: &[u32]| {
        short.iter().for_each(|n| to.extend_from_slice(&n.to_le_bytes()));
        long.iter().for_each(|n| to.extend_from_slice(&n.to_le_bytes()));
    };
    put(&mut list, &[], &[count - 1, 0, 1]);
    for (i, f) in files.iter().enumerate() {
        put(&mut list, &[nodes.len() as u16, i as u16, 2, f.name.len() as u16 - 1], &[]);
        list.extend_from_slice(f.name.as_bytes());
        put(&mut nodes, &[2, if f.runs { 0o755 } else { 0o644 }, 0, 0], &[0, i as u32 + 1, out.len() as u32, u32::MAX, 0, f.bytes.len() as u32]);
        for part in f.bytes.chunks(BLOCK) {
            // This bit says that the part isn't compressed.
            put(&mut nodes, &[], &[part.len() as u32 | 1 << 24]);
            out.extend_from_slice(part);
        }
    }
    let root = nodes.len() as u64;
    put(&mut nodes, &[1, 0o755, 0, 0], &[0, count + 1, 0, 2]);
    put(&mut nodes, &[list.len() as u16 + 3, 0], &[count + 2]);
    let nodes_at = out.len() as u64;
    out.extend(table(&nodes));
    let list_at = out.len() as u64;
    out.extend(table(&list));
    let owner = out.len() as u64;
    out.extend(table(&[0; 4]));
    let owners_at = out.len() as u64;
    out.extend_from_slice(&owner.to_le_bytes());

    let mut head = Vec::new();
    put(&mut head, &[], &[0x7371_7368, count + 1, 0, BLOCK as u32, 0]);
    put(&mut head, &[1, 17, 0x0a1b, 1, 4, 0], &[]);
    for n in [root, out.len() as u64, owners_at, NONE, nodes_at, list_at, NONE, NONE] {
        head.extend_from_slice(&n.to_le_bytes());
    }
    out[..96].copy_from_slice(&head);
    out.resize(out.len().next_multiple_of(4096), 0);
    out
}

/// Answers the questions every AppImage does. Gives false when it is only being opened.
#[cfg(target_os = "linux")]
pub fn answer(exe: &std::path::Path, app: &Bundle) -> bool {
    match std::env::args().nth(1).as_deref() {
        Some("--appimage-offset") => match std::fs::read(exe).ok().and_then(|b| end_of(&b)) {
            Some(end) => println!("{end}"),
            None => crate::stop("This isn't an AppImage."),
        },
        Some("--appimage-extract") => match take_out(exe, app, std::path::Path::new("squashfs-root")) {
            Ok(()) => println!("squashfs-root"),
            Err(e) => crate::stop(&format!("Could not take out the files: {e}")),
        },
        Some("--appimage-version") => println!("rio {}", env!("CARGO_PKG_VERSION")),
        Some(other) if other.starts_with("--appimage-") => crate::stop("This AppImage answers to --appimage-offset, --appimage-extract and --appimage-version."),
        _ => return false,
    }
    true
}

/// Writes in a folder what is inside, with the program in the place of AppRun, so it works from there too.
#[cfg(target_os = "linux")]
fn take_out(exe: &std::path::Path, app: &Bundle, to: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for f in inside(app) {
        let at = to.join(&f.name);
        match f.runs {
            true => std::fs::copy(exe, &at).and_then(|_| crate::may_run(&at))?,
            false => std::fs::write(&at, f.bytes)?,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program() -> Vec<u8> {
        let mut p = vec![0; 64 + 2 * 64];
        p[..6].copy_from_slice(b"\x7fELF\x02\x01");
        (p[40], p[58], p[60]) = (64, 64, 2);
        p
    }

    #[test]
    fn the_app_and_the_disk_image_are_after_the_program() {
        let app = Bundle { id: "a-1".into(), source: "app \"My \\ App\"\n\ndisplay\n  screen \"A\"\n    text: \"a\"\n".into(), assets: Default::default(), icon: Some(vec![7; 300_000]) };
        let made = build(program(), &app).unwrap();
        assert_eq!((&made[8..11], &made[192..196]), (MARK, &b"hsqs"[..]));
        assert_eq!(end_of(&made), Some(192));
        assert_eq!((made.len() - 192) % 4096, 0);
        assert!(inside(&app).iter().any(|f| f.name == "rio-app-a1.desktop"));
        assert!(build(b"MZ".to_vec(), &app).is_err());
        // The tools of the system read it, when they are here.
        let at = std::env::temp_dir().join(format!("rio-disk-{}", std::process::id()));
        std::fs::write(&at, &made).unwrap();
        let run = |more: &[&str]| std::process::Command::new("unsquashfs").args(["-o", "192"]).args(more).output();
        if let Ok(o) = run(&["-cat", at.to_str().unwrap(), "rio-app-a1.png"]) {
            assert!(o.status.success() && o.stdout == vec![7; 300_000], "{}", String::from_utf8_lossy(&o.stderr));
        }
        std::fs::remove_file(&at).unwrap();
    }
}
