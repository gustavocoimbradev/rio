//! What Linux needs: a place in the menu, an icon for the window, and to know whether it can draw one.

use crate::program::Bundle;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// What draws the window comes with most systems, but not all. packaging/linux/build.sh makes rio look
/// for it when it starts, and say here when it isn't there.
#[cfg(window)]
pub fn draws() -> bool {
    std::env::var_os("RIO_NO_WINDOW").is_none() && ["DISPLAY", "WAYLAND_DISPLAY"].iter().any(|n| std::env::var_os(n).is_some())
}

/// The name that joins a window to its entry in the menu.
fn entry_of(app: Option<&Bundle>) -> String {
    match app {
        Some(app) => format!("rio-app-{}", app.id.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>()),
        None => "rio".into(),
    }
}

/// Gives the same name to the windows, once there is something to draw them.
#[cfg(window)]
pub fn name_windows() {
    gtk::gdk::set_program_class(&gtk::glib::prgname().unwrap_or_else(|| "rio".into()));
}

#[cfg(window)]
pub fn dress(window: &gtk::ApplicationWindow, icon: Option<Vec<u8>>) {
    use gtk::prelude::GtkWindowExt;
    // Its size isn't known before it shows, so the system does the calculation.
    window.set_position(gtk::WindowPosition::Center);
    let bytes = icon.unwrap_or_else(|| ICON.as_bytes().to_vec());
    let loader = gtk::gdk_pixbuf::PixbufLoader::new();
    use gtk::gdk_pixbuf::prelude::PixbufLoaderExt;
    let read = loader.write(&bytes).and_then(|_| loader.close());
    if let (Ok(()), Some(picture)) = (read, loader.pixbuf()) {
        window.set_icon(Some(&picture));
    }
}

#[cfg(window)]
pub fn problem(text: &str) {
    use gtk::prelude::*;
    eprintln!("{text}");
    if gtk::init().is_ok() {
        let none = None::<&gtk::Window>;
        let ask = gtk::MessageDialog::new(none, gtk::DialogFlags::empty(), gtk::MessageType::Error, gtk::ButtonsType::Close, text);
        ask.set_title("rio");
        ask.run();
    }
}

/// Asks where to save a file, when it has a name, or which one to open.
#[cfg(window)]
pub fn choose(window: &gtk::ApplicationWindow, title: &str, kinds: Option<(&str, &[&str])>, name: Option<&str>) -> Option<PathBuf> {
    use gtk::prelude::*;
    let what = if name.is_some() { gtk::FileChooserAction::Save } else { gtk::FileChooserAction::Open };
    let ask = gtk::FileChooserNative::new(Some(title), Some(window), what, None, None);
    if let Some((what, kinds)) = kinds {
        let filter = gtk::FileFilter::new();
        filter.set_name(Some(what));
        kinds.iter().for_each(|k| filter.add_pattern(&format!("*.{k}")));
        ask.add_filter(filter);
    }
    if let Some(name) = name {
        ask.set_current_name(name);
        ask.set_do_overwrite_confirmation(true);
    }
    let yes = ask.run() == gtk::ResponseType::Accept;
    let file = ask.filename().filter(|_| yes);
    ask.destroy();
    file
}

/// Names the program before its window exists, so the system knows which entry it belongs to.
fn name(entry: &str) {
    #[cfg(window)]
    if draws() {
        gtk::glib::set_prgname(Some(entry));
    }
    let _ = entry;
}

const ICON: &str = include_str!("../assets/rio.svg");
const KIND: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-rio">
    <comment>rio app</comment>
    <icon name="rio"/>
    <glob pattern="*.rio"/>
  </mime-type>
</mime-info>
"#;

fn shares() -> Option<PathBuf> {
    let var = |n: &str| std::env::var_os(n).map(PathBuf::from).filter(|p| p.is_absolute());
    var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share")))
}

/// A path inside the line of a menu entry that says what to run.
fn quoted(path: &Path) -> String {
    let text = path.to_string_lossy();
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            // Read twice: as a text of the file, and then as a command.
            '\\' => out.push_str("\\\\\\\\"),
            '"' | '`' | '$' => out.extend(["\\\\", &c.to_string()]),
            '%' => out.push_str("%%"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out + "\""
}

fn plain(text: &str) -> String {
    text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().replace('\\', "\\\\")
}

/// Runs a program of the system that may not be there.
fn tell(program: &str, args: &[&str]) {
    let _ = Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

/// Puts a program made with rio in the menu, with its own icon, the first time it opens or when it changes place.
/// The menu stops showing it by itself when the file is deleted.
pub fn settle(exe: &Path, app: &Bundle) {
    let entry = entry_of(Some(app));
    name(&entry);
    let Some(shares) = shares() else { return };
    let title = crate::lang::parse(&app.source).map_or_else(|_| "rio".into(), |a| a.name);
    let icon = shares.join("rio-icons").join(format!("{entry}.{}", if app.icon.is_some() { "png" } else { "svg" }));
    let text = format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec={}\nTryExec={}\nIcon={}\nStartupWMClass={entry}\nTerminal=false\nCategories=Utility;\n",
        plain(&title), quoted(exe), plain(&exe.to_string_lossy()), plain(&icon.to_string_lossy()),
    );
    let at = shares.join("applications").join(format!("{entry}.desktop"));
    let picture = app.icon.clone().unwrap_or_else(|| ICON.as_bytes().to_vec());
    if std::fs::read_to_string(&at).is_ok_and(|t| t == text) && std::fs::read(&icon).is_ok_and(|b| b == picture) {
        return;
    }
    let done = std::fs::create_dir_all(icon.parent().expect("it has a folder"))
        .and_then(|_| std::fs::write(&icon, picture))
        .and_then(|_| std::fs::create_dir_all(shares.join("applications")))
        .and_then(|_| std::fs::write(&at, text));
    if done.is_ok() {
        // The file itself shows the icon too, in the folders that support it.
        tell("gio", &["set", &exe.to_string_lossy(), "metadata::custom-icon", &format!("file://{}", icon.display())]);
    }
}

pub mod install {
    use super::*;
    use serde_json::{json, Value as Json};

    /// Everything installing touches. All of it belongs to the person, so no administrator is needed.
    struct Places {
        exe: PathBuf,
        shares: PathBuf,
        desktop: Option<PathBuf>,
    }

    fn places() -> Option<Places> {
        let home = PathBuf::from(std::env::var_os("HOME")?);
        let desktop = Command::new("xdg-user-dir").arg("DESKTOP").output().ok();
        let desktop = desktop.map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim())).filter(|p| p.is_absolute() && *p != home && p.is_dir());
        Some(Places { exe: home.join(".local/bin/rio"), shares: shares()?, desktop })
    }

    /// rio is used only from its place: any other copy of it is an installer. One built without a window
    /// is for who works on rio, and runs from anywhere.
    pub fn needed() -> bool {
        if !cfg!(window) {
            return false;
        }
        name("rio");
        let full = |p: PathBuf| std::fs::canonicalize(&p).unwrap_or(p);
        match (std::env::current_exe(), places()) {
            (Ok(a), Some(p)) => full(a) != full(p.exe),
            _ => true,
        }
    }

    pub fn state() -> Json {
        if !needed() {
            return Json::Null;
        }
        let now = places().and_then(|p| std::fs::read_to_string(p.shares.join("applications/rio.desktop")).ok());
        let now = now.and_then(|t| t.lines().find_map(|l| l.strip_prefix("X-Rio-Version=").map(String::from)));
        json!({ "installed": now, "version": env!("CARGO_PKG_VERSION") })
    }

    fn put_in_place(p: &Places, from: &Path, desktop: bool) -> Result<(), String> {
        let trouble = |e: std::io::Error| format!("Could not install rio: {e}");
        let write = |at: PathBuf, text: &str| {
            std::fs::create_dir_all(at.parent().expect("it has a folder")).and_then(|_| std::fs::write(at, text)).map_err(trouble)
        };
        std::fs::create_dir_all(p.exe.parent().expect("it has a folder")).map_err(trouble)?;
        // A program that is open can't be written over, but another can take its place.
        let new = p.exe.with_extension("new");
        std::fs::copy(from, &new).map_err(trouble)?;
        crate::may_run(&new).and_then(|_| std::fs::rename(&new, &p.exe)).map_err(trouble)?;
        let entry = format!(
            "[Desktop Entry]\nType=Application\nName=rio\nComment=Made for vibe coders\nExec={} %f\nTryExec={}\nIcon=rio\nMimeType=application/x-rio;\nStartupWMClass=rio\nTerminal=false\nCategories=Development;\nX-Rio-Version={}\n",
            quoted(&p.exe), plain(&p.exe.to_string_lossy()), env!("CARGO_PKG_VERSION"),
        );
        write(p.shares.join("applications/rio.desktop"), &entry)?;
        write(p.shares.join("icons/hicolor/scalable/apps/rio.svg"), ICON)?;
        write(p.shares.join("mime/packages/rio.xml"), KIND)?;
        if let Some(d) = p.desktop.as_ref().filter(|_| desktop) {
            let at = d.join("rio.desktop");
            write(at.clone(), &entry)?;
            crate::may_run(&at).map_err(trouble)?;
            tell("gio", &["set", &at.to_string_lossy(), "metadata::trusted", "true"]);
        }
        Ok(())
    }

    /// The apps' data is kept.
    fn take_away(p: &Places) {
        let more = p.desktop.iter().map(|d| d.join("rio.desktop"));
        for f in ["applications/rio.desktop", "icons/hicolor/scalable/apps/rio.svg", "mime/packages/rio.xml"].map(|f| p.shares.join(f)).into_iter().chain(more).chain([p.exe.clone()]) {
            let _ = std::fs::remove_file(f);
        }
    }

    fn files_changed(p: &Places) {
        tell("update-mime-database", &[&p.shares.join("mime").to_string_lossy()]);
        tell("update-desktop-database", &[&p.shares.join("applications").to_string_lossy()]);
        tell("gtk-update-icon-cache", &["-q", "-t", "-f", &p.shares.join("icons/hicolor").to_string_lossy()]);
    }

    pub fn run(desktop: bool) -> Result<(), String> {
        let from = std::env::current_exe().map_err(|_| "Could not find rio itself.")?;
        let to = places().ok_or("Could not find where to install rio.")?;
        if from != to.exe {
            put_in_place(&to, &from, desktop)?;
            files_changed(&to);
            tell("xdg-mime", &["default", "rio.desktop", "application/x-rio"]);
        }
        Ok(())
    }

    pub fn remove() {
        if let Some(p) = places() {
            take_away(&p);
            files_changed(&p);
        }
    }

    /// Opens the rio that was just installed.
    pub fn open() -> Result<(), String> {
        let exe = places().map(|p| p.exe).filter(|t| t.is_file()).ok_or("rio isn't installed yet.")?;
        Command::new(exe).spawn().map(|_| ()).map_err(|e| format!("Could not open rio: {e}"))
    }

    #[test]
    fn installs_and_leaves_nothing_behind() {
        let dir = std::env::temp_dir().join(format!("rio-install-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Desktop")).unwrap();
        let from = dir.join("downloaded");
        std::fs::write(&from, b"program").unwrap();
        let p = Places { exe: dir.join("bin/rio"), shares: dir.join("share"), desktop: Some(dir.join("Desktop")) };
        put_in_place(&p, &from, false).unwrap();
        assert!(p.shares.join("applications/rio.desktop").is_file() && !dir.join("Desktop/rio.desktop").exists());
        std::fs::write(&from, b"newer").unwrap();
        put_in_place(&p, &from, true).unwrap();
        assert_eq!(std::fs::read(&p.exe).unwrap(), b"newer");
        assert_eq!(std::fs::read_dir(dir.join("bin")).unwrap().count(), 1);
        assert!(dir.join("Desktop/rio.desktop").is_file());
        take_away(&p);
        assert!(!p.exe.exists() && !dir.join("Desktop/rio.desktop").exists() && !p.shares.join("applications/rio.desktop").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn a_path_in_the_menu_runs_as_it_is() {
    assert_eq!(quoted(Path::new("/home/a/My App")), "\"/home/a/My App\"");
    assert_eq!(quoted(Path::new("/a/50% $x\"")), "\"/a/50%% \\\\$x\\\\\"\"");
}
