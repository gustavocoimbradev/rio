//! The app's own window, on Windows and on Linux. The page talks to rio directly, without a network port.

use crate::server::{self, Opened};
use crate::session::lock;
use crate::words::{t, with};
use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
#[cfg(windows)]
use tao::platform::windows::{IconExtWindows, WindowBuilderExtWindows};
use tao::window::{ResizeDirection, Theme, WindowBuilder};
use wry::http::{Method, Response};
use wry::{NewWindowResponse, PageLoadEvent, WebContext, WebViewBuilder};
#[cfg(target_os = "linux")]
use wry::WebViewBuilderExtUnix;
#[cfg(windows)]
use wry::WebViewBuilderExtWindows;

enum News {
    Show,
    Message(String),
}

#[cfg(target_os = "linux")]
pub use crate::linux::problem;

#[cfg(windows)]
pub fn problem(text: &str) {
    rfd::MessageDialog::new().set_title("rio").set_level(rfd::MessageLevel::Error).set_description(text).show();
}

/// Asks where to save a file, when it has a name, or which one to open.
fn choose(window: &tao::window::Window, title: &str, kinds: Option<(&str, &[&str])>, name: Option<&str>) -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    return crate::linux::choose(window.gtk_window(), title, kinds, name);
    #[cfg(windows)]
    {
        let mut ask = rfd::FileDialog::new().set_parent(window).set_title(title);
        if let Some((what, kinds)) = kinds {
            ask = ask.add_filter(what, kinds);
        }
        match name {
            Some(n) => ask.set_file_name(n).save_file(),
            None => ask.pick_file(),
        }
    }
}

fn safe_name(title: &str) -> String {
    title.chars().map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { '-' } else { c }).collect()
}

const ROOMY: LogicalSize<f64> = LogicalSize::new(1180.0, 760.0);
const SMALL: LogicalSize<f64> = LogicalSize::new(480.0, 540.0);

/// Puts the window in the middle of its screen.
#[cfg(windows)]
fn center(window: &tao::window::Window) {
    let Some(screen) = window.current_monitor() else { return };
    let (all, mine, at) = (screen.size(), window.outer_size(), screen.position());
    let x = at.x + (all.width as i32 - mine.width as i32) / 2;
    let y = at.y + (all.height as i32 - mine.height as i32) / 2;
    window.set_outer_position(tao::dpi::PhysicalPosition::new(x, y.max(at.y)));
}

pub fn run(opened: Opened, folder: PathBuf) -> Result<(), String> {
    let events = EventLoopBuilder::<News>::with_user_event().build();
    #[cfg(target_os = "linux")]
    crate::linux::name_windows();
    // The installer is a small window of its own.
    let small = opened.installing();
    let builder = WindowBuilder::new()
        .with_title(opened.name())
        .with_inner_size(if small { SMALL } else { ROOMY })
        .with_min_inner_size(if small { SMALL } else { LogicalSize::new(420.0, 320.0) })
        .with_decorations(false)
        .with_visible(false);
    #[cfg(windows)]
    let builder = {
        let icon = |size: u32| tao::window::Icon::from_resource(1, Some(tao::dpi::PhysicalSize::new(size, size))).ok();
        builder.with_undecorated_shadow(true).with_window_icon(icon(32)).with_taskbar_icon(icon(256))
    };
    let window = builder.build(&events).map_err(|e| format!("Could not open a window: {e}"))?;
    #[cfg(target_os = "linux")]
    crate::linux::dress(window.gtk_window(), opened.icon());

    let back = if window.theme() == Theme::Dark { (18, 18, 17, 255) } else { (244, 243, 240, 255) };
    window.set_background_color(Some(back));
    if small {
        // Windows paints a white frame around a window that can't be resized, so this one has a single size instead.
        window.set_max_inner_size(Some(SMALL));
        window.set_maximizable(false);
        #[cfg(windows)]
        center(&window);
    }
    let opened = Arc::new(Mutex::new(opened));
    let (for_page, to_loop, on_load) = (opened.clone(), events.create_proxy(), events.create_proxy());
    let mut context = WebContext::new(Some(folder.join("webview")));
    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_background_color(back)
        // Each request has its own thread, so waiting for the internet doesn't stop the window.
        .with_asynchronous_custom_protocol("rio".into(), move |_, req, answer| {
            let opened = for_page.clone();
            std::thread::spawn(move || {
                let (head, body) = req.into_parts();
                let text = |v: &wry::http::HeaderValue| v.to_str().unwrap_or("").to_string();
                let ask = server::Ask {
                    get: head.method == Method::GET,
                    path: head.uri.path_and_query().map_or("/", |p| p.as_str()).to_string(),
                    headers: head.headers.iter().map(|(k, v)| (k.to_string(), text(v))).collect(),
                    body,
                };
                let done = server::respond(&opened, &ask);
                let mut out = Response::builder().status(done.status);
                for (k, v) in done.headers {
                    out = out.header(k, v);
                }
                answer.respond(out.body(Cow::<[u8]>::Owned(done.body)).expect("valid response"));
            });
        })
        .with_ipc_handler(move |req| {
            let _ = to_loop.send_event(News::Message(req.into_body()));
        })
        .with_on_page_load_handler(move |event, _| {
            if let PageLoadEvent::Finished = event {
                let _ = on_load.send_event(News::Show);
            }
        })
        // The window only ever shows the app.
        .with_navigation_handler(|url| url.starts_with("http://rio.localhost") || url.starts_with("rio://"))
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_devtools(false)
        .with_hotkeys_zoom(true)
        .with_url("rio://localhost/");
    #[cfg(windows)]
    let page = builder
        .with_browser_accelerator_keys(false)
        // The browser inside must not offer to remember what is typed, like passwords.
        .with_general_autofill_enabled(false)
        .build(&window)
        .map_err(|e| format!("{}\n\n{e}", t("Could not draw the window. rio needs Microsoft Edge WebView2.")))?;
    #[cfg(target_os = "linux")]
    let page = builder
        .build_gtk(window.default_vbox().ok_or("Could not open a window.")?)
        .map_err(|e| format!("{}\n\n{e}", t("Could not draw the window. rio needs WebKitGTK.")))?;

    let mut zoom = 1.0_f64;
    let mut maximized = false;
    let mut unsaved = false;
    events.run(move |event, _, flow| {
        // The page keeps using it for as long as the window lives.
        let _ = &context;
        *flow = ControlFlow::Wait;
        match event {
            // The model the assistant loaded must not stay in memory after the window is gone.
            Event::LoopDestroyed => crate::ai::shutdown(),
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                if unsaved {
                    let _ = page.evaluate_script("closing()");
                } else {
                    *flow = ControlFlow::Exit;
                }
            }
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } if window.is_maximized() != maximized => {
                maximized = !maximized;
                let _ = page.evaluate_script(&format!("document.body.classList.toggle('maximized', {maximized})"));
            }
            Event::WindowEvent { event: WindowEvent::Focused(true), .. } => {
                let _ = page.focus();
            }
            Event::UserEvent(News::Show) => {
                window.set_visible(true);
                window.set_focus();
            }
            Event::UserEvent(News::Message(m)) => {
                let say = |text: &str, bad: bool| {
                    let text = serde_json::Value::from(text);
                    let _ = page.evaluate_script(&format!("say(told({text}), {bad})"));
                };
                match m.as_str() {
                    "close" if unsaved => {
                        let _ = page.evaluate_script("closing()");
                    }
                    "close" | "quit" => *flow = ControlFlow::Exit,
                    "unsaved" => unsaved = true,
                    "saved" => unsaved = false,
                    size if small && size.starts_with("resize") => {}
                    "minimize" => window.set_minimized(true),
                    "maximize" => window.set_maximized(!window.is_maximized()),
                    "drag" => {
                        let _ = window.drag_window();
                    }
                    "zoom:in" | "zoom:out" | "zoom:reset" => {
                        zoom = match m.as_str() {
                            "zoom:in" => (zoom + 0.1).min(2.0),
                            "zoom:out" => (zoom - 0.1).max(0.5),
                            _ => 1.0,
                        };
                        let _ = page.zoom(zoom);
                    }
                    "open" => {
                        // The app chosen takes the place of what is open, in this same window.
                        if let Some(file) = choose(&window, t("Open an app"), Some((t("rio app"), &["rio", "nyx"])), None) {
                            match server::switch(&opened, file) {
                                Ok(()) => {
                                    unsaved = false;
                                    let _ = page.evaluate_script("location.reload()");
                                }
                                Err(e) => say(&e, true),
                            }
                        }
                    }
                    "export" => {
                        // Already encrypted with the password the person chose.
                        let Some(copy) = lock(&opened).parcel.take() else { return };
                        let name = safe_name(&window.title());
                        let day = chrono::Local::now().format("%Y-%m-%d");
                        let name = format!("{name} {day}.riodata");
                        let file = choose(&window, t("Save a copy of your data"), Some((t("rio data"), &["riodata"])), Some(&name));
                        if let Some(file) = file {
                            match std::fs::write(&file, copy) {
                                Ok(()) => say(&with("Copy saved in {}", file.display()), false),
                                Err(e) => say(&with("Could not save the copy: {}", e), true),
                            }
                        }
                    }
                    // What was exported, or a file the app gives.
                    "made" => {
                        let Some((name, bytes)) = lock(&opened).made.take() else { return };
                        let kind = std::path::Path::new(&name).extension().map(|e| e.to_string_lossy().into_owned());
                        let what = kind.as_deref().map(str::to_uppercase);
                        let kinds = kind.as_deref().map(|k| [k]);
                        let kinds = what.as_deref().zip(kinds.as_ref().map(|k| k.as_slice()));
                        let Some(file) = choose(&window, t("Save"), kinds, Some(&safe_name(&name))) else { return };
                        let program = bytes.starts_with(crate::program::LINUX.1);
                        match std::fs::write(&file, bytes).and_then(|_| if program { crate::may_run(&file) } else { Ok(()) }) {
                            Ok(()) => say(&with("Saved in {}", file.display()), false),
                            Err(e) => say(&with("Could not save: {}", e), true),
                        }
                    }
                    "restore" => {
                        let file = choose(&window, t("Restore a copy of your data"), Some((t("rio data"), &["riodata", "nyxdata"])), None);
                        if let Some(file) = file {
                            match std::fs::read(&file) {
                                Ok(bytes) => {
                                    lock(&opened).parcel = Some(bytes);
                                    let _ = page.evaluate_script("openCopy()");
                                }
                                Err(e) => say(&with("Could not read the copy: {}", e), true),
                            }
                        }
                    }
                    other => {
                        let (what, value) = other.split_once(':').unwrap_or((other, ""));
                        if what == "title" {
                            window.set_title(value);
                        }
                        let side = match (what, value) {
                            ("resize", "n") => ResizeDirection::North,
                            ("resize", "s") => ResizeDirection::South,
                            ("resize", "e") => ResizeDirection::East,
                            ("resize", "w") => ResizeDirection::West,
                            ("resize", "ne") => ResizeDirection::NorthEast,
                            ("resize", "nw") => ResizeDirection::NorthWest,
                            ("resize", "se") => ResizeDirection::SouthEast,
                            ("resize", "sw") => ResizeDirection::SouthWest,
                            _ => return,
                        };
                        let _ = window.drag_resize_window(side);
                    }
                }
            }
            _ => {}
        }
    })
}
