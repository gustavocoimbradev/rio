//! rio in a web page. The language, the calculations and the screens are the same files the
//! program uses. Only what depends on a computer is different: here the data lives in memory.
#![allow(dead_code)]

#[path = "../../../src/answers.rs"]
mod answers;
#[path = "../../../src/cloud.rs"]
mod cloud;
#[path = "../../../src/help.rs"]
mod help;
#[path = "../../../src/home.rs"]
mod home;
#[path = "../../../src/lang.rs"]
mod lang;
#[path = "../../../src/net.rs"]
mod net;
#[path = "../../../src/online.rs"]
mod online;
#[path = "../../../src/run.rs"]
mod run;
#[path = "../../../src/screen.rs"]
mod screen;
#[path = "../../../src/session.rs"]
mod session;
#[path = "../../../src/syntax.rs"]
mod syntax;
#[path = "../../../src/value.rs"]
mod value;
#[path = "../../../src/web.rs"]
mod web;

mod api;
mod store;
mod vault;
mod wire;

use base64::Engine;
use run::{Host, Kept};
use serde_json::{json, Value as Json};
use session::{lock, Session};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

/// The code as it was given, what is being tried in the editor, and the app that is running.
struct Opened {
    source: String,
    draft: Option<String>,
    session: Result<Arc<Session>, String>,
    /// A page made to be put on the web, that shows only its app.
    page: bool,
    /// What an example of the site does when it opens, so it doesn't start empty.
    demo: Option<Vec<String>>,
}

static OPENED: Mutex<Option<Opened>> = Mutex::new(None);

fn start(source: &str, again: bool) -> Result<Arc<Session>, String> {
    let app = lang::parse(source).map_err(|e| {
        let text = source.lines().nth(e.line.saturating_sub(1)).unwrap_or("").trim();
        let help = help::Problem::new(e.line, &e.message, false);
        let why = if help.why.is_empty() { String::new() } else { format!("\n\n{}\n\n{}", help.why, help.example) };
        format!("app.rio, line {}: {}\n\n  {text}{why}", e.line, e.message)
    })?;
    let (folder, tag) = (PathBuf::from("rio"), vault::Tag::default());
    match again {
        true => Session::again(folder, app, tag, Path::new("rio/data"), Some(vault::new_key()?)),
        false => Session::start(folder, app, tag),
    }
}

/// Opens the way of an example. After a change in the code, a line may not fit anymore.
fn show(o: &Opened) {
    let (Ok(s), Some(demo)) = (&o.session, &o.demo) else { return };
    let _ = s.permit(true);
    for line in demo {
        if let Ok(e) = lang::action(&s.app, line) {
            s.act(|run| drop(run.eval(&e)));
        }
    }
}

/// Puts the sample records in: a list of { data, values, under: [...] }.
fn fill(s: &Session, list: &Json, files: &Json, owner: Option<(&str, i64)>) -> Result<(), String> {
    for r in list.as_array().into_iter().flatten() {
        let data = r["data"].as_str().unwrap_or("");
        let values = r["values"].as_object().into_iter().flatten();
        let mut values: BTreeMap<_, _> = values.map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string())).collect();
        // @file:name is one of the files that came along: its kind and its bytes in base64.
        for v in values.values_mut() {
            let Some(name) = v.strip_prefix("@file:").map(String::from) else { continue };
            let bytes = base64::engine::general_purpose::STANDARD.decode(files[&name][1].as_str().unwrap_or("")).unwrap_or_default();
            *v = format!("{}{}", value::FILE, s.keep(Kept { name: name.clone(), kind: files[&name][0].as_str().unwrap_or("").into(), bytes })?);
        }
        let id = s.save(data, None, &values, owner)?;
        fill(s, &r["under"], files, Some((data, id)))?;
    }
    s.touch();
    Ok(())
}

fn answer(path: &str, head: &Json, body: Vec<u8>) -> Result<Json, String> {
    let mut opened = lock(&OPENED);
    let header = |n: &str| head[n].as_str().unwrap_or("");
    let text = |b: &Json, n: &str| b[n].as_str().map(String::from).ok_or("Something is missing in this request.");
    if path == "/api/upload" {
        let s = opened.as_ref().ok_or("Nothing is open.")?.session.clone()?;
        let id = s.keep(Kept { name: header("name").into(), kind: header("Content-Type").into(), bytes: body })?;
        return Ok(json!({ "file": format!("{}{id}", value::FILE) }));
    }
    let b: Json = serde_json::from_slice(&body).map_err(|_| "Could not read the request.")?;
    if !header("X-Language").is_empty() {
        value::set_language(header("X-Language"));
    }
    // Says everything that is wrong in a file. What was open here goes away.
    if path == "/check" {
        run::QUICK.store(true, Ordering::Relaxed);
        store::clear();
        *opened = None;
        let said = help::report(&text(&b, "source")?.replace("\r\n", "\n"), "app.rio", |app| {
            Session::start(PathBuf::from("rio"), app, vault::Tag::default()).map(|s| help::attempt(&s))
        });
        store::clear();
        return Ok(said);
    }
    // Makes a page for the web out of an app.
    if path == "/page" {
        let source = text(&b, "source")?;
        let app = lang::parse(&source).map_err(|e| e.message)?;
        return Ok(json!({ "page": web::build(&text(&b, "page")?, &app, &source, &json!({}), &text(&b, "icon")?, &text(&b, "language")?)? }));
    }
    // The same with a page for each screen: every file, and the one to give to the person.
    if path == "/site" {
        let source = text(&b, "source")?;
        let app = lang::parse(&source).map_err(|e| e.message)?;
        // Each file next to the app comes as its name, its kind and its bytes in base64.
        let one = |a: &Json| Some((a[0].as_str()?.to_string(), a[1].as_str()?.to_string(), base64::engine::general_purpose::STANDARD.decode(a[2].as_str()?).ok()?));
        let assets: Vec<_> = b["assets"].as_array().into_iter().flatten().filter_map(one).collect();
        let files = web::files(&text(&b, "page")?, &app, &source, &assets, ("image/svg+xml", text(&b, "icon")?.as_bytes()), &text(&b, "language")?)?;
        let code = |bytes: &[u8]| base64::engine::general_purpose::STANDARD.encode(bytes);
        let list: Vec<Json> = files.iter().map(|(n, b)| json!([n, code(b)])).collect();
        let (name, bytes) = web::pack("site", files);
        return Ok(json!({ "files": list, "name": name, "whole": code(&bytes) }));
    }
    if path == "/start" {
        store::clear();
        let page = b["on_web"] == true;
        store::kept(page, b["kept"].as_str());
        let source = text(&b, "source")?;
        lang::set_tongue(b["tongue"].as_str().unwrap_or(""));
        let session = start(&source, false);
        if let Ok(s) = &session {
            fill(s, &b["seed"], &b["files"], None)?;
            // Who opens a page already chose to talk to where it talks.
            if page {
                let _ = s.permit(true);
            }
            api::start(s);
        }
        let demo = b["demo"].as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect());
        if demo.is_some() {
            store::pretend();
        }
        let o = opened.insert(Opened { source, draft: None, session, page, demo });
        show(o);
        return Ok(json!({}));
    }
    let o = opened.as_mut().ok_or("Nothing is open.")?;
    match path {
        "/tick" => {
            api::tick(o.session.as_ref().map_err(|e| e.clone())?);
            return Ok(json!({}));
        }
        "/api/source" => return Ok(json!({ "source": o.source, "revision": home::fingerprint(&o.source), "name": "app.rio" })),
        "/api/draft" => {
            let source = text(&b, "source")?;
            if let Err(e) = lang::parse(&source) {
                return Ok(json!({ "problem": help::Problem::new(e.line, &e.message, false).json(&source) }));
            }
            let draft = (source != o.source).then(|| source.clone());
            if draft != o.draft || o.session.is_err() {
                o.draft = draft;
                o.session = start(&source, true);
                show(o);
            }
            return Ok(json!({ "problem": null }));
        }
        "/api/write" => {
            o.source = text(&b, "source")?;
            o.draft = None;
            o.session = start(&o.source, true);
            show(o);
            return Ok(json!({ "revision": home::fingerprint(&o.source) }));
        }
        "/api/tongue" => {
            lang::set_tongue(&text(&b, "tongue")?);
            o.session = start(o.draft.as_ref().unwrap_or(&o.source), true);
            show(o);
        }
        "/api/news" => {
            let s = o.session.clone()?;
            let seen = b["log"].as_u64().unwrap_or(0);
            let logs: Vec<Json> = lock(&s.logs).iter().filter(|l| l.0 > seen).map(|l| json!([l.0, l.1])).collect();
            return Ok(json!({ "changes": s.changes.load(Ordering::Relaxed), "log": logs }));
        }
        "/api/secret" => return Err("The playground doesn't take keys. Install rio to use this app with your own.".into()),
        "/api/state" | "/api/peek" | "/api/permit" | "/api/account" | "/api/delete" | "/api/save" | "/api/use" | "/api/click" | "/api/visit" => {}
        _ => return Err("This works only in the installed rio.".into()),
    }
    let mut j = match &o.session {
        Err(problem) => json!({ "problem": problem }),
        Ok(s) => {
            let mut extra = if path == "/api/state" || path == "/api/tongue" { json!({}) } else { answers::change(s, path, &b)? };
            let mut j = answers::state(s, header("X-Screen"), header("X-Seen"))?;
            for (k, v) in extra.as_object_mut().into_iter().flatten() {
                j[k] = v.take();
            }
            j
        }
    };
    j["revision"] = json!(home::fingerprint(&o.source));
    j["program"] = json!(o.page);
    Ok(j)
}

/// A file kept in the data, or the address of a picture from another place.
fn place(path: &str) -> Option<(String, Vec<u8>)> {
    let s = lock(&OPENED).as_ref()?.session.clone().ok()?;
    if let Some(id) = path.strip_prefix("/file/") {
        let f = s.file(id)?;
        let media = ["image/", "video/", "audio/"].iter().any(|p| f.kind.starts_with(p));
        return Some((if media { f.kind } else { "application/octet-stream".into() }, f.bytes));
    }
    let url = lock(&s.handles).remote.get(path.strip_prefix("/remote/")?)?.clone();
    s.online().ok()?;
    net::allowed(&s.app.options.connects, &url).ok()?;
    Some(("url".into(), url.into_bytes()))
}

pub fn open_with_system(url: &str) {
    wire::tell("visit", url.as_bytes());
}

// ---------------------------------------------------------------- how the page talks to this

#[no_mangle]
pub extern "C" fn room(size: usize) -> *mut u8 {
    Box::leak(vec![0u8; size].into_boxed_slice()).as_mut_ptr()
}

/// # Safety
/// `at` and `size` have to come from `room`, and are given back here.
pub(crate) unsafe fn take(at: *mut u8, size: usize) -> Vec<u8> {
    Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, size)).into_vec()
}

/// Gets a line of JSON with the path and the headers, and then the body. Gives, the same way, a
/// line of JSON and what comes after it. The place is in the high half of the number, the size in the low.
///
/// # Safety
/// The bytes have to come from `room`.
#[no_mangle]
pub unsafe extern "C" fn ask(at: *mut u8, size: usize) -> u64 {
    let given = take(at, size);
    let split = given.iter().position(|b| *b == b'\n').unwrap_or(given.len());
    let head: Json = serde_json::from_slice(&given[..split]).unwrap_or_default();
    let body = given.get(split + 1..).unwrap_or_default().to_vec();
    let path = head["path"].as_str().unwrap_or("");
    let (kind, bytes) = match path.starts_with("/file/") || path.starts_with("/remote/") {
        true => place(path).unwrap_or_default(),
        false => ("json".into(), answer(path, &head, body).unwrap_or_else(|e| json!({ "error": e })).to_string().into_bytes()),
    };
    let mut out = json!({ "kind": kind }).to_string().into_bytes();
    out.push(b'\n');
    out.extend(bytes);
    let size = out.len() as u64;
    ((Box::leak(out.into_boxed_slice()).as_mut_ptr() as u64) << 32) | size
}

/// # Safety
/// The bytes have to come from `ask`.
#[no_mangle]
pub unsafe extern "C" fn done(at: *mut u8, size: usize) {
    drop(take(at, size));
}
