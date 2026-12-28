//! What rio shows when it opens without an app: the projects on this computer and how to start one.
//! It is also where rio installs itself.

use crate::home;
use crate::lang::{App, Expr, Node, Setting, Shape, Style, What};
use crate::words::t;
use serde_json::{json, Value as Json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

const KEPT: usize = 300;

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

/// The projects on this computer: the ones opened before, the newest first, and the others in the folder of projects.
fn all() -> Vec<Json> {
    let mut all = read();
    let folder = projects().ok().and_then(|d| std::fs::read_dir(d).ok());
    for f in folder.into_iter().flatten().flatten().take(1000) {
        let path = f.path();
        if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("rio")) || !path.is_file() {
            continue;
        }
        let file = plain(&path);
        if all.iter().any(|p| same(p["file"].as_str().unwrap_or(""), &file)) {
            continue;
        }
        let changed = f.metadata().and_then(|m| m.modified()).map(chrono::DateTime::<chrono::Utc>::from).unwrap_or_default();
        let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        all.push(json!({ "file": file, "name": name, "used": changed.to_rfc3339() }));
    }
    all.retain(|p| p["hidden"] != true);
    let used = |p: &Json| p["used"].as_str().and_then(|d| chrono::DateTime::parse_from_rfc3339(d).ok());
    all.sort_by_key(|p| std::cmp::Reverse(used(p)));
    all
}

/// What the first page shows of each project.
fn recent() -> Vec<Json> {
    let mut all = all();
    for (i, p) in all.iter_mut().enumerate() {
        let file = PathBuf::from(p["file"].as_str().unwrap_or(""));
        let size = std::fs::metadata(&file).ok().filter(|m| m.is_file()).map(|m| m.len());
        p["missing"] = json!(size.is_none());
        // Reading is quick, but the page can't wait for hundreds of them.
        if i >= 80 || size.is_none_or(|s| s > 1_000_000) {
            continue;
        }
        if let Some(app) = std::fs::read_to_string(&file).ok().and_then(|source| crate::lang::parse(&source).ok()) {
            p["name"] = json!(app.name);
            p["sketch"] = sketch(&app);
            p["look"] = json!(mark(&file));
        }
    }
    all
}

/// What a project is called in the addresses of its picture.
fn mark(file: &Path) -> String {
    home::fingerprint(&file.to_string_lossy())
}

/// The project with this mark: its file and its code.
fn marked(look: &str) -> Option<(PathBuf, String)> {
    let file = all().iter().filter_map(|p| p["file"].as_str()).map(PathBuf::from).find(|f| mark(f) == look)?;
    let small = std::fs::metadata(&file).is_ok_and(|m| m.is_file() && m.len() <= 1_000_000);
    let source = small.then(|| std::fs::read_to_string(&file).ok())??;
    Some((file, crate::server::clean(&source)))
}

/// The first screen of a project, drawn by rio itself with made up records. What the person keeps in the app
/// isn't opened, nothing in the app runs, and nothing goes to the internet.
pub fn look(look: &str) -> Result<Json, String> {
    static DRAWN: LazyLock<Mutex<HashMap<String, (String, Json)>>> = LazyLock::new(Mutex::default);
    let (file, source) = marked(look).ok_or("rio doesn't know this project. Use Open to find it.")?;
    let version = format!("{} {} {}", home::fingerprint(&source), t("Example"), chrono::Local::now().date_naive());
    if let Some((v, j)) = crate::session::lock(&DRAWN).get(look) {
        if *v == version {
            return Ok(j.clone());
        }
    }
    let app = crate::lang::parse(&source).map_err(|e| e.message)?;
    let folder = std::env::temp_dir().join(format!("rio-look-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let tag = home::origin(&app.name, &file, &source);
    let drawn = crate::session::Session::start(folder.clone(), app, tag).and_then(|s| {
        crate::help::fill(&s);
        crate::answers::state(&s, "0", "")
    });
    let _ = std::fs::remove_dir_all(&folder);
    let mut j = drawn?;
    own_files(&mut j, look);
    for (k, v) in [("program", json!(true)), ("live", json!(false)), ("permission", Json::Null), ("effects", json!([]))] {
        j[k] = v;
    }
    crate::session::lock(&DRAWN).insert(look.into(), (version, j.clone()));
    Ok(j)
}

/// Pictures and fonts of a project that isn't open have an address with its mark.
fn own_files(j: &mut Json, look: &str) {
    match j {
        Json::Array(all) => all.iter_mut().for_each(|x| own_files(x, look)),
        Json::Object(all) => {
            for (k, v) in all {
                match v.as_str() {
                    Some(name) if k == "asset" => *v = json!(format!("../look/{look}/{name}")),
                    Some(at) if k == "src" && at.starts_with("/asset/") => *v = json!(format!("/look/{look}/{}", &at[7..])),
                    _ => own_files(v, look),
                }
            }
        }
        _ => {}
    }
}

/// A file next to a project of the list, only if its code mentions it.
pub fn asset(look: &str, name: &str) -> Option<Vec<u8>> {
    let (file, source) = marked(look)?;
    crate::lang::parse(&source).ok()?.assets.contains(name).then(|| crate::server::beside(&file, name))?
}

/// Enough of an app to draw it small: its colors and what its first screen has.
fn sketch(app: &App) -> Json {
    fn walk(nodes: &[Node], styles: &[(String, Vec<Setting>)], out: &mut Vec<&'static str>) {
        for n in nodes {
            match &n.what {
                What::Text(kind, _) => {
                    let large = |s: &Setting| matches!(s, Setting::Is(n, Expr::Num(x)) if n == "size" && *x >= 26.0);
                    let large = n.look.0.iter().any(|(style, _)| match style {
                        Style::Named(n) => styles.iter().find(|s| s.0 == *n).is_some_and(|s| s.1.iter().any(large)),
                        Style::Made(inside) => inside.iter().any(large),
                    });
                    out.push(if large || matches!(*kind, "title" | "subtitle") { "title" } else { "text" });
                }
                What::Media(..) => out.push("image"),
                What::Button(_) => out.push("button"),
                What::Input { .. } | What::FormNew(_) | What::FormOf(_) => out.push("field"),
                What::Number(..) => out.push("number"),
                What::Chart { .. } => out.push("chart"),
                What::Records(v) => out.push(match v.shape {
                    Shape::Table => "table",
                    Shape::Cards => "cards",
                    Shape::Board { .. } => "board",
                    Shape::Calendar { .. } => "calendar",
                }),
                What::Rows { cards, .. } => out.push(if *cards { "cards" } else { "table" }),
                What::If(branches, _) => branches.iter().take(1).for_each(|b| walk(&b.1, styles, out)),
                What::Dialog(..) => {}
                _ => walk(&n.under, styles, out),
            }
        }
    }
    let mut parts = Vec::new();
    let shown = || app.screens.iter().filter(|s| !s.hidden);
    if let Some(first) = shown().next() {
        walk(&first.nodes, &app.styles, &mut parts);
    }
    parts.truncate(12);
    let color = |name: &str| app.theme.iter().find(|(n, _)| n == name).and_then(|(_, e)| match e {
        Expr::Text(t) if t.starts_with('#') => Some(t.clone()),
        _ => None,
    });
    json!({ "screens": shown().count(), "parts": parts, "accent": color("accent"), "background": color("background") })
}

pub fn remember(file: &Path, name: &str) {
    let path = plain(file);
    let mut all: Vec<Json> = read().into_iter().filter(|p| !same(p["file"].as_str().unwrap_or(""), &path)).collect();
    all.insert(0, json!({ "file": path, "name": name, "used": chrono::Utc::now().to_rfc3339() }));
    all.truncate(KEPT);
    write(&all);
}

pub fn forget(file: &str) {
    let mut all: Vec<Json> = read().into_iter().filter(|p| !same(p["file"].as_str().unwrap_or(""), file)).collect();
    // One in the folder of projects would come back by itself.
    let inside = projects().is_ok_and(|d| Path::new(file).parent().is_some_and(|p| same(&plain(p), &plain(&d))));
    if inside && Path::new(file).is_file() {
        all.push(json!({ "file": file, "name": "", "hidden": true }));
    }
    write(&all);
}

/// Only what rio itself listed can be opened by its name: the page never chooses a file freely.
pub fn known(file: &str) -> Option<PathBuf> {
    all().iter().find(|p| same(p["file"].as_str().unwrap_or(""), file)).map(|_| PathBuf::from(file))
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
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let said = std::process::Command::new("xdg-user-dir").arg("DOCUMENTS").output().ok();
    let said = said.map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim())).filter(|p| p.is_absolute() && p.is_dir());
    Some(said.unwrap_or(home))
}

/// Where new projects are created.
pub fn projects() -> Result<PathBuf, String> {
    let given = std::env::var_os("RIO_PROJECTS").filter(|v| !v.is_empty()).map(PathBuf::from);
    let dir = given.or_else(|| documents().map(|d| d.join("rio"))).ok_or("Could not find your documents folder.")?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    Ok(dir)
}

/// A name that works as a file on any system.
fn file_name(name: &str) -> String {
    let clean: String = name.chars().map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { ' ' } else { c }).collect();
    let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    let clean: String = clean.trim_matches(|c| c == '.' || c == ' ').chars().take(60).collect();
    let reserved = ["con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "lpt1", "lpt2", "lpt3"];
    if clean.is_empty() || reserved.contains(&clean.to_lowercase().as_str()) { t("My app").into() } else { clean }
}

/// The code a new project starts with.
pub fn template(name: &str) -> String {
    let name = name.replace(['"', '\\'], "'");
    format!("app \"{name}\"\n\ndisplay\n  screen \"{}\"\n    title: \"{}\"\n", t("Home"), t("rio, lovely as ever"))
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
        let file = dir.join(if n == 1 { format!("{base}.rio") } else { format!("{base} {n}.rio") });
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

pub fn state() -> Json {
    json!({
        "hub": true,
        "version": env!("CARGO_PKG_VERSION"),
        "recent": recent(),
        "folder": projects().map(|p| p.to_string_lossy().into_owned()).ok(),
        "install": install::state(),
    })
}

// ---------------------------------------------------------------- installing

#[cfg(windows)]
pub mod install {
    use serde_json::{json, Value as Json};
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use windows_sys::Win32::System::Registry::*;
    use windows_sys::Win32::UI::Shell::{
        FOLDERID_Desktop, FOLDERID_Programs, SHChangeNotify, SHGetKnownFolderPath, SHCNE_ASSOCCHANGED, SHCNF_IDLIST,
    };

    /// Everything installing touches. All of it belongs to the person, so no administrator is needed.
    struct Places {
        name: &'static str,
        folder: PathBuf,
        menu: PathBuf,
        desktop: PathBuf,
        classes: String,
        entry: String,
    }

    fn known(id: &windows_sys::core::GUID) -> Option<PathBuf> {
        let mut out: *mut u16 = std::ptr::null_mut();
        // SAFETY: `out` receives a text that ends in zero, ours to free with CoTaskMemFree.
        unsafe {
            let failed = SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &mut out) != 0;
            let path = (!failed && !out.is_null()).then(|| {
                let len = (0..).take_while(|&i| *out.add(i) != 0).count();
                PathBuf::from(String::from_utf16_lossy(std::slice::from_raw_parts(out, len)))
            });
            windows_sys::Win32::System::Com::CoTaskMemFree(out as _);
            path
        }
    }

    fn places() -> Option<Places> {
        places_of("rio")
    }

    fn places_of(name: &'static str) -> Option<Places> {
        Some(Places {
            name,
            folder: PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Programs").join(name),
            menu: known(&FOLDERID_Programs)?.join(format!("{name}.lnk")),
            desktop: known(&FOLDERID_Desktop)?.join(format!("{name}.lnk")),
            classes: r"Software\Classes".into(),
            entry: format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{name}"),
        })
    }

    /// The program from when rio was called Nyx. The new one takes its place, and the apps' data is kept.
    fn before() -> Option<Places> {
        places_of("Nyx").filter(|p| p.folder.join("nyx.exe").is_file())
    }

    fn here() -> Option<PathBuf> {
        std::env::current_exe().ok()
    }

    /// rio is used only from its place: any other copy of it is an installer.
    pub fn needed() -> bool {
        let full = |p: PathBuf| std::fs::canonicalize(&p).unwrap_or(p).to_string_lossy().to_lowercase();
        match (here(), places()) {
            (Some(a), Some(p)) => full(a) != full(p.folder.join("rio.exe")),
            _ => true,
        }
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    fn get(key: &str, name: &str) -> Option<String> {
        let mut text = [0u16; 1024];
        let mut size = std::mem::size_of_val(&text) as u32;
        // SAFETY: `size` is the size of `text` in bytes, and the names end in zero.
        let failed = unsafe {
            RegGetValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), text.as_mut_ptr() as _, &mut size)
        };
        (failed == 0).then(|| String::from_utf16_lossy(&text[..size as usize / 2]).trim_end_matches('\0').to_string())
    }

    fn put(key: &str, name: &str, kind: u32, bytes: &[u8]) -> Result<(), String> {
        // SAFETY: the names end in zero and `bytes` has the size given.
        let failed = unsafe {
            RegSetKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(), kind, bytes.as_ptr() as _, bytes.len() as u32)
        };
        match failed {
            0 => Ok(()),
            e => Err(format!("Could not tell Windows about rio: {}", std::io::Error::from_raw_os_error(e as i32))),
        }
    }
    fn put_text(key: &str, name: &str, text: &str) -> Result<(), String> {
        let bytes: Vec<u8> = wide(text).iter().flat_map(|u| u.to_le_bytes()).collect();
        put(key, name, REG_SZ, &bytes)
    }

    fn drop_key(key: &str) {
        // SAFETY: the name ends in zero. A key that isn't there is fine.
        unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, wide(key).as_ptr()) };
    }

    fn files_changed() {
        // SAFETY: this notice takes no data.
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as _, SHCNF_IDLIST, std::ptr::null(), std::ptr::null()) };
    }

    fn shortcut(at: &Path, exe: &Path) -> windows::core::Result<()> {
        use windows::core::{Interface, HSTRING};
        use windows::Win32::System::Com::*;
        use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
        // SAFETY: COM is started on this thread before it is used.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.SetPath(&HSTRING::from(exe))?;
            link.SetDescription(&HSTRING::from("Made for vibe coders"))?;
            link.cast::<IPersistFile>()?.Save(&HSTRING::from(at), true)
        }
    }

    /// The files rio opens. The second kind is from when it was called Nyx.
    const KINDS: [&str; 2] = [".rio", ".nyx"];
    fn put_kinds(p: &Places) -> Result<(), String> {
        KINDS.iter().try_for_each(|kind| put_text(&format!(r"{}\{kind}", p.classes), "", "rio.App"))
    }

    fn put_in_place(p: &Places, from: &Path, desktop: bool) -> Result<(), String> {
        let trouble = |e: std::io::Error| format!("Could not install rio: {e}");
        let (exe, new) = (p.folder.join("rio.exe"), p.folder.join("rio-new.exe"));
        std::fs::create_dir_all(&p.folder).map_err(trouble)?;
        std::fs::copy(from, &new).map_err(trouble)?;
        // A program that is open can't be replaced, but it can be renamed.
        if exe.exists() {
            std::fs::rename(&exe, p.folder.join(format!("rio-old-{}.exe", std::process::id()))).map_err(trouble)?;
        }
        std::fs::rename(&new, &exe).map_err(trouble)?;
        for f in std::fs::read_dir(&p.folder).into_iter().flatten().flatten() {
            if f.file_name().to_string_lossy().starts_with("rio-old") {
                let _ = std::fs::remove_file(f.path());
            }
        }

        // Double-clicking a .rio file opens it.
        let shown = exe.to_string_lossy();
        let (c, e) = (&p.classes, &p.entry);
        put_kinds(p)?;
        put_text(&format!(r"{c}\rio.App"), "", "rio app")?;
        put_text(&format!(r"{c}\rio.App\DefaultIcon"), "", &format!("{shown},0"))?;
        put_text(&format!(r"{c}\rio.App\shell\open\command"), "", &format!("\"{shown}\" \"%1\""))?;

        // Lets Windows remove it from Settings > Apps.
        put_text(e, "DisplayName", "rio")?;
        put_text(e, "DisplayVersion", env!("CARGO_PKG_VERSION"))?;
        put_text(e, "DisplayIcon", &shown)?;
        put_text(e, "Publisher", "Gustavo Coimbra")?;
        put_text(e, "InstallLocation", &p.folder.to_string_lossy())?;
        put_text(e, "UninstallString", &format!("\"{shown}\" --uninstall"))?;
        put(e, "NoModify", REG_DWORD, &1u32.to_le_bytes())?;
        put(e, "NoRepair", REG_DWORD, &1u32.to_le_bytes())?;

        let link = |at: &Path| {
            // Windows keeps the capitals of a file that is already there.
            let _ = std::fs::remove_file(at);
            shortcut(at, &exe).map_err(|e| format!("Could not create the shortcut: {e}"))
        };
        link(&p.menu)?;
        if desktop {
            link(&p.desktop)?;
        }
        Ok(())
    }

    /// The apps' data is kept.
    fn take_away(p: &Places) {
        for kind in KINDS {
            drop_key(&format!(r"{}\{kind}", p.classes));
        }
        drop_key(&format!(r"{}\{}.App", p.classes, p.name));
        drop_key(&p.entry);
        for link in [&p.menu, &p.desktop] {
            let _ = std::fs::remove_file(link);
        }
        // The program that is running can't be deleted, but it can leave for the temporary folder.
        let gone = std::env::temp_dir().join(format!("rio-removed-{}.exe", std::process::id()));
        let _ = std::fs::rename(p.folder.join(format!("{}.exe", p.name.to_lowercase())), gone);
        let _ = std::fs::remove_dir_all(&p.folder);
    }

    pub fn state() -> Json {
        if !needed() {
            return Json::Null;
        }
        let now = places().filter(|p| p.folder.join("rio.exe").is_file()).or_else(before).and_then(|p| get(&p.entry, "DisplayVersion"));
        json!({ "installed": now, "version": env!("CARGO_PKG_VERSION") })
    }

    pub fn run(desktop: bool) -> Result<(), String> {
        let from = here().ok_or("Could not find rio itself.")?;
        let to = places().ok_or("Could not find where to install rio.")?;
        let old = before();
        put_in_place(&to, &from, desktop)?;
        if let Some(old) = old {
            take_away(&old);
            // Both share the kinds of file, which left with the old one.
            put_kinds(&to)?;
        }
        files_changed();
        Ok(())
    }

    pub fn remove() {
        if let Some(p) = places() {
            take_away(&p);
            files_changed();
        }
    }

    /// Opens the rio that was just installed.
    pub fn open() -> Result<(), String> {
        let exe = places().map(|p| p.folder.join("rio.exe")).filter(|t| t.is_file()).ok_or("rio isn't installed yet.")?;
        Command::new(exe).spawn().map(|_| ()).map_err(|e| format!("Could not open rio: {e}"))
    }

    #[test]
    fn installs_and_leaves_nothing_behind() {
        let dir = std::env::temp_dir().join(format!("rio-install-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let from = dir.join("downloaded.exe");
        std::fs::write(&from, b"program").unwrap();
        let root = format!(r"Software\RioTest{}", std::process::id());
        let p = Places {
            name: "rio",
            folder: dir.join("place"),
            menu: dir.join("menu.lnk"),
            desktop: dir.join("desktop.lnk"),
            classes: format!(r"{root}\Classes"),
            entry: format!(r"{root}\Entry"),
        };
        put_in_place(&p, &from, false).unwrap();
        assert!(p.menu.is_file() && !p.desktop.exists());
        // Again, over the one that is there.
        std::fs::write(&from, b"newer").unwrap();
        put_in_place(&p, &from, true).unwrap();
        let exe = p.folder.join("rio.exe");
        assert_eq!(std::fs::read(&exe).unwrap(), b"newer");
        assert_eq!(std::fs::read_dir(&p.folder).unwrap().count(), 1);
        assert!(p.desktop.is_file());
        assert!(KINDS.iter().all(|k| get(&format!(r"{root}\Classes\{k}"), "").as_deref() == Some("rio.App")));
        assert_eq!(get(&format!(r"{root}\Classes\rio.App\shell\open\command"), "").unwrap(), format!("\"{}\" \"%1\"", exe.display()));
        assert_eq!(get(&p.entry, "DisplayVersion").as_deref(), Some(env!("CARGO_PKG_VERSION")));
        take_away(&p);
        assert!(!p.folder.exists() && !p.menu.exists() && !p.desktop.exists());
        assert!(get(&p.entry, "DisplayName").is_none());
        drop_key(&root);
        let _ = std::fs::remove_file(std::env::temp_dir().join(format!("rio-removed-{}.exe", std::process::id())));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[cfg(target_os = "linux")]
pub use crate::linux::install;

#[cfg(not(any(windows, target_os = "linux")))]
pub mod install {
    use serde_json::Value as Json;
    pub fn needed() -> bool {
        false
    }
    pub fn state() -> Json {
        Json::Null
    }
    pub fn run(_: bool) -> Result<(), String> {
        Err("rio installs itself only on Windows and Linux.".into())
    }
    pub fn remove() {}
    pub fn open() -> Result<(), String> {
        Err("rio installs itself only on Windows and Linux.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_name_becomes_a_file_name_that_works_anywhere() {
        assert_eq!(file_name("My shop"), "My shop");
        assert_eq!(file_name("  a/b\\c: d*?  "), "a b c d");
        assert_eq!(file_name("..."), t("My app"));
        assert_eq!(file_name("CON"), t("My app"));
        assert_eq!(file_name("Loja \"Top\" <1>|"), "Loja Top 1");
        assert_eq!(file_name(&"x".repeat(200)).chars().count(), 60);
    }

    #[test]
    fn a_new_project_starts_with_code_rio_accepts() {
        for name in ["My app", "Loja \"da\" Ana\\", "Café: contas"] {
            let app = crate::lang::parse(&template(name)).unwrap_or_else(|e| panic!("{name}: {}", e.message));
            assert_eq!(app.name, name.replace(['"', '\\'], "'"));
        }
    }
}
