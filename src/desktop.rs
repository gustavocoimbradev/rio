//! The app's own window on Windows. The page talks to Nyx directly, without a network port.

use crate::program;
use crate::server::{respond, Opened};
use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::{IconExtWindows, WindowBuilderExtWindows};
use tao::window::{Icon, ResizeDirection, Theme, WindowBuilder};
use wry::http::{Method, Response};
use wry::{NewWindowResponse, PageLoadEvent, WebContext, WebViewBuilder, WebViewBuilderExtWindows};

enum Ask {
    Show,
    Message(String),
}

fn lock(opened: &Mutex<Opened>) -> MutexGuard<'_, Opened> {
    opened.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn problem(text: &str) {
    rfd::MessageDialog::new().set_title("Nyx").set_level(rfd::MessageLevel::Error).set_description(text).show();
}

pub fn pick_app() -> Option<PathBuf> {
    rfd::FileDialog::new().set_title("Open an app").add_filter("Nyx app", &["nyx"]).pick_file()
}

fn safe_name(title: &str) -> String {
    title.chars().map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { '-' } else { c }).collect()
}

/// Everything about this program, ready to be written with an app inside.
fn build_program(opened: &Mutex<Opened>) -> Result<Vec<u8>, String> {
    let nyx = std::env::current_exe().and_then(std::fs::read).map_err(|e| format!("Could not read Nyx: {e}"))?;
    Ok(program::build(&nyx, lock(opened).to_share()?))
}

pub fn run(opened: Opened, folder: PathBuf) -> Result<(), String> {
    let events = EventLoopBuilder::<Ask>::with_user_event().build();
    let icon = |size: u32| Icon::from_resource(1, Some(tao::dpi::PhysicalSize::new(size, size))).ok();
    let window = WindowBuilder::new()
        .with_title(opened.name())
        .with_inner_size(LogicalSize::new(1180.0, 760.0))
        .with_min_inner_size(LogicalSize::new(420.0, 320.0))
        .with_decorations(false)
        .with_undecorated_shadow(true)
        .with_window_icon(icon(32))
        .with_taskbar_icon(icon(256))
        .with_visible(false)
        .build(&events)
        .map_err(|e| format!("Could not open a window: {e}"))?;

    let opened = Arc::new(Mutex::new(opened));
    let (for_page, to_loop, on_load) = (opened.clone(), events.create_proxy(), events.create_proxy());
    let mut context = WebContext::new(Some(folder.join("webview")));
    let back = if window.theme() == Theme::Dark { (18, 18, 17, 255) } else { (244, 243, 240, 255) };
    let page = WebViewBuilder::new_with_web_context(&mut context)
        .with_background_color(back)
        .with_custom_protocol("nyx".into(), move |_, req| {
            let get = req.method() == Method::GET;
            let (code, kind, body) = respond(&mut lock(&for_page), get, req.uri().path(), req.body());
            Response::builder()
                .status(code)
                .header("Content-Type", kind)
                .header("Cache-Control", "no-store")
                .body(Cow::Owned(body))
                .expect("valid response")
        })
        .with_ipc_handler(move |req| {
            let _ = to_loop.send_event(Ask::Message(req.into_body()));
        })
        .with_on_page_load_handler(move |event, _| {
            if let PageLoadEvent::Finished = event {
                let _ = on_load.send_event(Ask::Show);
            }
        })
        // The window only ever shows the app.
        .with_navigation_handler(|url| url.starts_with("http://nyx.localhost") || url.starts_with("nyx://"))
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_browser_accelerator_keys(false)
        .with_devtools(false)
        .with_hotkeys_zoom(true)
        .with_url("nyx://localhost/")
        .build(&window)
        .map_err(|e| format!("Could not draw the window. Nyx needs Microsoft Edge WebView2.\n\n{e}"))?;

    let mut zoom = 1.0_f64;
    let mut maximized = false;
    let mut unsaved = false;
    events.run(move |event, _, flow| {
        // The page keeps using it for as long as the window lives.
        let _ = &context;
        *flow = ControlFlow::Wait;
        match event {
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
            Event::UserEvent(Ask::Show) => {
                window.set_visible(true);
                window.set_focus();
            }
            Event::UserEvent(Ask::Message(m)) => {
                let say = |text: &str, bad: bool| {
                    let text = serde_json::Value::from(text);
                    let _ = page.evaluate_script(&format!("say({text}, {bad})"));
                };
                match m.as_str() {
                    "close" if unsaved => {
                        let _ = page.evaluate_script("closing()");
                    }
                    "close" | "quit" => *flow = ControlFlow::Exit,
                    "unsaved" => unsaved = true,
                    "saved" => unsaved = false,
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
                        if let Some(file) = pick_app() {
                            let started = std::env::current_exe()
                                .and_then(|exe| std::process::Command::new(exe).arg(&file).spawn());
                            if let Err(e) = started {
                                say(&format!("Could not open it: {e}"), true);
                            }
                        }
                    }
                    "export" => {
                        let copy = match lock(&opened).copy() {
                            Ok(c) => c,
                            Err(e) => return say(&e, true),
                        };
                        let name = safe_name(&window.title());
                        let day = chrono::Local::now().format("%Y-%m-%d");
                        let file = rfd::FileDialog::new()
                            .set_parent(&window)
                            .set_title("Save a copy of your data")
                            .add_filter("Nyx data", &["db"])
                            .set_file_name(format!("{name} {day}.db"))
                            .save_file();
                        if let Some(file) = file {
                            match std::fs::write(&file, copy) {
                                Ok(()) => say(&format!("Copy saved in {}", file.display()), false),
                                Err(e) => say(&format!("Could not save the copy: {e}"), true),
                            }
                        }
                    }
                    "share" => {
                        let bytes = match build_program(&opened) {
                            Ok(b) => b,
                            Err(e) => return say(&e, true),
                        };
                        let file = rfd::FileDialog::new()
                            .set_parent(&window)
                            .set_title("Create a program to share")
                            .add_filter("Program", &["exe"])
                            .set_file_name(format!("{}.exe", safe_name(&window.title())))
                            .save_file();
                        if let Some(file) = file {
                            match std::fs::write(&file, bytes) {
                                Ok(()) => say(&format!("Program created in {}", file.display()), false),
                                Err(e) => say(&format!("Could not create the program: {e}"), true),
                            }
                        }
                    }
                    "restore" => {
                        let file = rfd::FileDialog::new()
                            .set_parent(&window)
                            .set_title("Restore a copy of your data")
                            .add_filter("Nyx data", &["db"])
                            .pick_file();
                        if let Some(file) = file {
                            let done = std::fs::read(&file)
                                .map_err(|e| format!("Could not read the copy: {e}"))
                                .and_then(|bytes| lock(&opened).restore(&bytes));
                            match done {
                                Ok(()) => {
                                    let _ = page.evaluate_script("call('/api/state')");
                                    say("Copy restored. The previous data was kept in the data folder.", false);
                                }
                                Err(e) => say(&e, true),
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
