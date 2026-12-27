//! What Nyx shows when it opens without an app: the projects on this computer and how to start one.
//! On Windows it is also where Nyx installs itself.

use crate::home;
use serde_json::{json, Value as Json};
use std::path::{Path, PathBuf};

const KEPT: usize = 12;

fn list() -> Result<PathBuf, String> {
    Ok(home::folder()?.join("recent.json"))
}

/// The path as it is shown and compared.
fn plain(file: &Path) -> String {
    let full = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
    full.to_string_lossy().trim_start_matches(r"\\?\").to_string()
}

fn same(a: &str, b: &str) -> bool {
    if cfg!(windows) { a.eq_ignore_ascii_case(b) } else { a == b }
}

fn read() -> Vec<Json> {
    let text = list().ok().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
    let all: Vec<Json> = serde_json::from_str(&text).unwrap_or_default();
    all.into_iter().filter(|p| p["file"].is_string() && p["name"].is_string()).collect()
}

fn write(all: &[Json]) {
    let Ok(file) = list() else { return };
    let new = file.with_extension("new");
    if std::fs::write(&new, serde_json::to_string_pretty(all).unwrap_or_default()).is_ok() {
        let _ = std::fs::rename(new, file);
    }
}

/// The apps opened lately, the newest first.
pub fn recent() -> Vec<Json> {
    read()
        .into_iter()
        .map(|mut p| {
            p["missing"] = json!(!Path::new(p["file"].as_str().unwrap_or("")).is_file());
            p
        })
        .collect()
}

pub fn remember(file: &Path, name: &str) {
    let path = plain(file);
    let mut all: Vec<Json> = read().into_iter().filter(|p| !same(p["file"].as_str().unwrap_or(""), &path)).collect();
    all.insert(0, json!({ "file": path, "name": name, "used": chrono::Utc::now().to_rfc3339() }));
    all.truncate(KEPT);
    write(&all);
}

pub fn forget(file: &str) {
    let all: Vec<Json> = read().into_iter().filter(|p| !same(p["file"].as_str().unwrap_or(""), file)).collect();
    write(&all);
}

/// Only what Nyx itself listed can be opened by its name: the page never chooses a file freely.
pub fn known(file: &str) -> Option<PathBuf> {
    read().iter().find(|p| same(p["file"].as_str().unwrap_or(""), file)).map(|_| PathBuf::from(file))
}

#[cfg(windows)]
fn documents() -> Option<PathBuf> {
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::UI::Shell::{FOLDERID_Documents, SHGetKnownFolderPath};
    let mut out: *mut u16 = std::ptr::null_mut();
    // SAFETY: `out` receives a text that ends in zero, ours to free with CoTaskMemFree.
    unsafe {
        let failed = SHGetKnownFolderPath(&FOLDERID_Documents, 0, std::ptr::null_mut(), &mut out) != 0;
        if failed || out.is_null() {
            CoTaskMemFree(out as _);
            return None;
        }
        let len = (0..).take_while(|&i| *out.add(i) != 0).count();
        let path = String::from_utf16_lossy(std::slice::from_raw_parts(out, len));
        CoTaskMemFree(out as _);
        Some(PathBuf::from(path))
    }
}
#[cfg(not(windows))]
fn documents() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// Where new projects are created.
pub fn projects() -> Result<PathBuf, String> {
    let given = std::env::var_os("NYX_PROJECTS").filter(|v| !v.is_empty()).map(PathBuf::from);
    let dir = given.or_else(|| documents().map(|d| d.join("Nyx"))).ok_or("Could not find your documents folder.")?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    Ok(dir)
}

/// A name that works as a file on any system.
fn file_name(name: &str) -> String {
    let clean: String = name.chars().map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { ' ' } else { c }).collect();
    let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    let clean: String = clean.trim_matches(|c| c == '.' || c == ' ').chars().take(60).collect();
    let reserved = ["con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "lpt1", "lpt2", "lpt3"];
    if clean.is_empty() || reserved.contains(&clean.to_lowercase().as_str()) { "My app".into() } else { clean }
}

/// The code a new project starts with.
pub fn template(name: &str) -> String {
    let name = name.replace(['"', '\\'], "'");
    format!("app \"{name}\"\n\nscreen \"Home\"\n  title: \"{name}\"\n  text: \"This is your new app. Change it in Code, or ask the assistant.\"\n")
}

/// Creates the file of a new project, never over one that exists.
pub fn create(name: &str) -> Result<PathBuf, String> {
    let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err("Give the app a name.".into());
    }
    if name.chars().count() > 60 {
        return Err("This name is too long.".into());
    }
    let dir = projects()?;
    let base = file_name(&name);
    for n in 1..1000 {
        let file = dir.join(if n == 1 { format!("{base}.nyx") } else { format!("{base} {n}.nyx") });
        let made = std::fs::OpenOptions::new().write(true).create_new(true).open(&file);
        match made {
            Ok(mut f) => {
                use std::io::Write;
                f.write_all(template(&name).as_bytes()).map_err(|e| format!("Could not create {}: {e}", file.display()))?;
                return Ok(file);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("Could not create {}: {e}", file.display())),
        }
    }
    Err("There are too many projects with this name.".into())
}

pub fn state(setup: bool) -> Json {
    json!({
        "hub": true,
        "version": env!("CARGO_PKG_VERSION"),
        "recent": recent(),
        "folder": projects().map(|p| p.to_string_lossy().into_owned()).ok(),
        "install": install::state(setup),
    })
}

// ---------------------------------------------------------------- installing

#[cfg(windows)]
pub mod install {
    use serde_json::{json, Value as Json};
    use std::os::windows::process::CommandExt;
    use std::path::PathBuf;
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicBool, Ordering};

    const SCRIPT: &str = include_str!("../install.ps1");
    const NO_WINDOW: u32 = 0x0800_0000;

    fn target() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Programs").join("Nyx").join("nyx.exe"))
    }

    fn here() -> Option<PathBuf> {
        std::env::current_exe().ok().map(|p| std::fs::canonicalize(&p).unwrap_or(p))
    }

    fn is_installed_copy() -> bool {
        let there = target().map(|t| std::fs::canonicalize(&t).unwrap_or(t));
        match (here(), there) {
            (Some(a), Some(b)) => a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy()),
            _ => false,
        }
    }

    /// The version Windows has in its list of programs, if Nyx is there.
    fn installed() -> Option<String> {
        use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (key, name) = (wide(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Nyx"), wide("DisplayVersion"));
        let mut text = [0u16; 64];
        let mut size = std::mem::size_of_val(&text) as u32;
        // SAFETY: `size` is the size of `text` in bytes, and the names end in zero.
        let failed = unsafe {
            RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), text.as_mut_ptr() as _, &mut size)
        };
        if failed != 0 || !target().is_some_and(|t| t.is_file()) {
            return None;
        }
        Some(String::from_utf16_lossy(&text).trim_end_matches('\0').to_string())
    }

    /// The person said "not now": the offer doesn't come back while this Nyx is open.
    static LATER: AtomicBool = AtomicBool::new(false);

    pub fn skip() {
        LATER.store(true, Ordering::Relaxed);
    }

    /// What the page needs to offer installing: nothing when this is the installed Nyx itself.
    pub fn state(asked: bool) -> Json {
        if is_installed_copy() || LATER.load(Ordering::Relaxed) {
            return Json::Null;
        }
        let now = installed();
        let current = env!("CARGO_PKG_VERSION");
        // Someone who opened a loose copy of a version they already have, or an older one, just wants to use it.
        let number = |v: &str| v.split('.').map(|n| n.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>();
        if !asked && now.as_deref().is_some_and(|n| number(n) >= number(current)) {
            return Json::Null;
        }
        json!({ "installed": now, "version": current, "asked": asked })
    }

    /// Copies this program to its place and tells Windows about it. No administrator rights needed.
    pub fn run(desktop: bool) -> Result<(), String> {
        let from = here().ok_or("Could not find Nyx itself.")?;
        let from = from.to_string_lossy().trim_start_matches(r"\\?\").replace('\'', "''");
        let more = if desktop { " -Desktop" } else { "" };
        // Only the functions: what the command in the README runs isn't needed, and a command line has a limit.
        let functions = SCRIPT.split("# What the command above does").next().unwrap_or(SCRIPT);
        let script = format!("$NyxSetup = $true\n{functions}\nInstall-Nyx -From '{from}'{more}\n");
        let wide: Vec<u8> = script.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        use base64::Engine;
        let coded = base64::engine::general_purpose::STANDARD.encode(wide);
        let out = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand", &coded])
            .stdin(Stdio::null())
            .creation_flags(NO_WINDOW)
            .output()
            .map_err(|e| format!("Could not install Nyx: {e}"))?;
        if !out.status.success() || !target().is_some_and(|t| t.is_file()) {
            let said = String::from_utf8_lossy(&out.stderr);
            let line = said.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("something went wrong");
            return Err(format!("Could not install Nyx: {line}"));
        }
        Ok(())
    }

    /// Opens the Nyx that was just installed.
    pub fn open() -> Result<(), String> {
        let exe = target().filter(|t| t.is_file()).ok_or("Nyx isn't installed yet.")?;
        Command::new(exe).spawn().map(|_| ()).map_err(|e| format!("Could not open Nyx: {e}"))
    }
}

#[cfg(not(windows))]
pub mod install {
    use serde_json::Value as Json;
    pub fn state(_: bool) -> Json {
        Json::Null
    }
    pub fn skip() {}
    pub fn run(_: bool) -> Result<(), String> {
        Err("Nyx installs itself only on Windows.".into())
    }
    pub fn open() -> Result<(), String> {
        Err("Nyx installs itself only on Windows.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_name_becomes_a_file_name_that_works_anywhere() {
        assert_eq!(file_name("My shop"), "My shop");
        assert_eq!(file_name("  a/b\\c: d*?  "), "a b c d");
        assert_eq!(file_name("..."), "My app");
        assert_eq!(file_name("CON"), "My app");
        assert_eq!(file_name("Loja \"Top\" <1>|"), "Loja Top 1");
        assert_eq!(file_name(&"x".repeat(200)).chars().count(), 60);
    }

    #[test]
    fn a_new_project_starts_with_code_nyx_accepts() {
        for name in ["My app", "Loja \"da\" Ana\\", "Café: contas"] {
            let app = crate::lang::parse(&template(name)).unwrap_or_else(|e| panic!("{name}: {}", e.message));
            assert_eq!(app.name, name.replace(['"', '\\'], "'"));
        }
    }
}
