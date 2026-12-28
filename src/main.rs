// Opening a file on Windows must not flash a terminal.
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

#[cfg(window)]
mod desktop;
mod ai;
mod answers;
mod cloud;
mod api;
mod appimage;
mod help;
mod home;
mod hub;
mod lang;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(all(windows, target_env = "gnu"))]
mod loader;
mod net;
mod online;
mod program;
mod run;
mod screen;
mod server;
mod session;
mod store;
mod syntax;
#[cfg(test)]
mod tests;
mod value;
mod vault;
mod web;
mod wire;
mod words;

use lang::{App, Kind};
use std::path::{Path, PathBuf};
use std::process::{exit, Command, Stdio};

const HELP: &str = "rio: describe a personal app in one file and run it on your computer.

  rio                   create an app or open one
  rio crm.rio           open the app
  rio check crm.rio     find every mistake, and try the app with sample records

  --json                with check, answer as JSON
  --no-open             only serve the app, to open it in a browser
  --port 4321           where to serve it
  --allow               let it use the internet and open its API, as its file says";

fn stop(message: &str) -> ! {
    eprintln!("{message}");
    exit(1)
}

/// Lets `rio check` write to the terminal it was typed in.
#[cfg(windows)]
fn join_terminal() {
    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(process: u32) -> i32;
    }
    const PARENT: u32 = u32::MAX;
    // SAFETY: takes no pointers. It fails harmlessly when there is no terminal.
    unsafe { AttachConsole(PARENT) };
}
#[cfg(not(windows))]
fn join_terminal() {}

/// This program. Some tools for AppImages open only its first part, and say where the whole file is.
fn me() -> Option<PathBuf> {
    let whole = std::env::var_os("TARGET_APPIMAGE").filter(|_| cfg!(target_os = "linux"));
    whole.map(PathBuf::from).filter(|p| p.is_file()).or_else(|| std::env::current_exe().ok())
}

fn main() {
    lang::set_tongue(words::tag());
    if let Some((exe, app)) = me().and_then(|e| program::embedded(&e).map(|s| (e, s))) {
        #[cfg(target_os = "linux")]
        if appimage::answer(&exe, &app) {
            return;
        }
        #[cfg(target_os = "linux")]
        linux::settle(&exe, &app);
        return show(Ok(server::Opened::embedded(exe, app)), false);
    }
    join_terminal();
    let mut files = Vec::new();
    let mut port = None;
    let mut open = true;
    let mut allow = false;
    let mut json = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" | "help" => return println!("{HELP}"),
            "--no-open" => open = false,
            "--allow" => allow = true,
            "--json" => json = true,
            // What the command in the README says. A copy that isn't installed is an installer anyway.
            // On Linux it is a command of the terminal, so it ends there.
            #[cfg(target_os = "linux")]
            "--install" => return hub::install::run(false).unwrap_or_else(|e| stop(&e)),
            #[cfg(not(target_os = "linux"))]
            "--install" => {}
            // For winget and other installers of programs, which can't answer a window.
            #[cfg(windows)]
            "--quiet" => return hub::install::run(false).unwrap_or_else(|e| stop(&e)),
            "--uninstall" => return hub::install::remove(),
            "--port" => match args.next().and_then(|p| p.parse::<u16>().ok()) {
                Some(p) => port = Some(p),
                None => stop("--port needs a number, like: --port 4321"),
            },
            other if other.starts_with('-') => stop(&format!("Unknown option {other}\n\n{HELP}")),
            _ => files.push(a),
        }
    }
    let check = files.first().is_some_and(|f| f == "check");
    if check || (files.len() > 1 && files[0] == "run") {
        files.remove(0);
    }
    if files.len() > 1 || (check && files.is_empty()) {
        stop(HELP);
    }
    let file = files.first().cloned().unwrap_or_default();
    let path = Path::new(&file);
    if check {
        let source = std::fs::read_to_string(path).unwrap_or_else(|e| stop(&format!("Could not read {file}: {e}")));
        return look_over(path, &server::clean(&source), json);
    }
    // With no file, rio opens on its own: a place to create an app or open one.
    let loose = hub::install::needed();
    if loose && !open {
        stop(if cfg!(windows) { "Install rio to use it: open rio.exe." } else { "Install rio to use it: run it with --install." });
    }
    let opened = if files.is_empty() || loose { Ok(server::Opened::hub()) } else { server::Opened::new(path.to_path_buf()) };

    if open && cfg!(window) {
        return show(opened, loose);
    }

    let opened = opened.unwrap_or_else(|e| stop(&e));
    let (http, port) = match opened.is_hub() {
        true => server::listen(port).unwrap_or_else(|e| stop(&e)),
        false => {
            let session = opened.session().unwrap_or_else(|p| stop(&p));
            if allow {
                if let Err(e) = session.permit(true) {
                    eprintln!("{e}");
                }
                api::start(&session);
            }
            if let Some(p) = session::lock(&session.services).as_ref().and_then(|s| s.problem.clone()) {
                stop(&p);
            }
            let listening = server::listen(port).unwrap_or_else(|e| stop(&e));
            if let Some(p) = session.app.options.api {
                match session.permitted() {
                    true => println!("Its API is at http://localhost:{p}. The key is in the app, in File, API key."),
                    false => println!("Its API is off. To turn it on, use --allow or answer in the app."),
                }
            }
            listening
        }
    };
    let url = format!("http://localhost:{port}");
    println!("{} is running at {url}\nPress Ctrl+C to stop.", opened.name());
    if open {
        open_with_system(&url);
    }
    server::run(http, port, std::sync::Arc::new(std::sync::Mutex::new(opened)), false);
}

/// Opens the window. A Linux without what draws it uses the browser, which shows the same page.
#[cfg(not(windows))]
fn show(opened: Result<server::Opened, String>, _: bool) {
    #[cfg(window)]
    if linux::draws() {
        if let Err(e) = opened.and_then(|o| desktop::run(o, home::folder()?)) {
            desktop::problem(&e);
        }
        return;
    }
    let opened = opened.unwrap_or_else(|e| stop(&e));
    let (http, port) = server::listen(None).unwrap_or_else(|e| stop(&e));
    let url = format!("http://localhost:{port}");
    println!("{} is running at {url}", opened.name());
    open_with_system(&url);
    server::run(http, port, std::sync::Arc::new(std::sync::Mutex::new(opened)), true);
}

/// Lets a file be opened as a program, on the systems that ask for it.
#[cfg_attr(not(window), allow(dead_code))]
fn may_run(_file: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    std::fs::set_permissions(_file, std::os::unix::fs::PermissionsExt::from_mode(0o755))?;
    Ok(())
}

#[cfg(windows)]
fn show(opened: Result<server::Opened, String>, loose: bool) {
    let Err(e) = opened.and_then(|o| desktop::run(o, home::folder()?)) else { return };
    if !loose {
        return desktop::problem(&e);
    }
    // Almost always what is missing is what draws the windows, which Microsoft gives for free.
    desktop::problem(&format!("{e}\n\n{}", words::t("The page to download WebView2 opens now. Install it and open this file again.")));
    open_with_system("https://go.microsoft.com/fwlink/p/?LinkId=2124703");
}

/// Reads a file, tries the app in a folder that is thrown away, and says everything that is wrong.
fn look_over(path: &Path, source: &str, json: bool) {
    run::QUICK.store(true, std::sync::atomic::Ordering::Relaxed);
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let folder = std::env::temp_dir().join(format!("rio-check-{}", std::process::id()));
    let said = session::deep(|| {
        help::report(source, &name, |app| {
            std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
            let tag = home::origin(&app.name, path, source);
            session::Session::start(folder.clone(), app, tag).map(|s| help::attempt(&s))
        })
    });
    let _ = std::fs::remove_dir_all(&folder);
    if json {
        println!("{said:#}");
    } else {
        if let Ok(app) = lang::parse(source) {
            describe(&app);
            println!();
        }
        println!("{}", said["text"].as_str().unwrap_or(""));
    }
    if said["ok"] != true {
        std::process::exit(1);
    }
}

fn describe(app: &App) {
    println!("{}", app.name);
    for d in &app.data {
        println!("\n{}", d.name);
        for f in &d.fields {
            let what = match &f.kind {
                Kind::Choice(o) => format!("one of {}", o.join(", ")),
                Kind::Many(t) => format!("many {t}"),
                Kind::One(t) => format!("one {t}"),
                Kind::Check => "yes or no".into(),
                Kind::Long => "long text".into(),
                k => k.name().into(),
            };
            println!("  {:<12} {what}", f.name);
        }
        for c in &d.calcs {
            println!("  {:<12} calculated", c.name);
        }
    }
    for t in &app.totals {
        println!("\n{:<14} calculated", t.name);
    }
    for f in &app.funcs {
        println!("\n{:<14} {}", f.name, if f.action { "action" } else { "function" });
    }
    for r in &app.routes {
        println!("\n{} /{}{}", r.method, r.path.join("/"), if r.public { " (public)" } else { "" });
    }
    println!("\nScreens: {}", app.screens.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(", "));
}

fn in_wsl() -> bool {
    std::env::var_os("WSL_DISTRO_NAME").is_some() || Path::new("/proc/sys/fs/binfmt_misc/WSLInterop").exists()
}

/// The path as Windows programs know it, when running inside Linux on Windows.
fn windows_path(target: &str) -> String {
    if !cfg!(windows) && target.starts_with('/') {
        if let Ok(out) = Command::new("wslpath").args(["-w", target]).output() {
            return String::from_utf8_lossy(&out.stdout).trim().to_string();
        }
    }
    target.to_string()
}

fn launch(program: &str, target: &str) {
    if Command::new(program).arg(target).stdout(Stdio::null()).stderr(Stdio::null()).spawn().is_err() {
        println!("Open {target}");
    }
}

/// Opens a page in the browser or a folder in the file manager.
fn open_with_system(target: &str) {
    if cfg!(windows) || in_wsl() {
        launch("explorer.exe", &windows_path(target))
    } else if cfg!(target_os = "macos") {
        launch("open", target)
    } else {
        launch("xdg-open", target)
    }
}
