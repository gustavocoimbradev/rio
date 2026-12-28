//! What an app does without its window: answering other programs and working from time to time.
//!
//! The API only listens to this computer unless the file says `open to network` and the
//! person allows it. Every route needs the key, except the ones marked `public`.

use crate::net;
use crate::run::{Host, Run};
use crate::session::{deep, lock, Session};
use crate::value::{same_secret, stored, to_json, Pairs, Value};
use serde_json::json;
use std::collections::HashMap;
use std::io::Read;
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};
use tiny_http::{Header, Request, Response, Server};

const BODY: u64 = 20_000_000;
const WORKERS: usize = 8;
/// How often to see what other computers changed, in seconds.
const LOOK: u64 = 30;
/// How many requests one address can make in a minute.
const RATE: u32 = 600;

/// Stops everything when the app closes or its code changes.
pub struct Services {
    server: Option<Arc<Server>>,
    stop: Arc<AtomicBool>,
    pub problem: Option<String>,
}

impl Drop for Services {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(s) = &self.server {
            (0..WORKERS).for_each(|_| s.unblock());
        }
    }
}

/// Starts what the app does behind its window. Safe to call again after a permission.
pub fn start(session: &Arc<Session>) {
    let mut place = lock(&session.services);
    // The old server has to leave the port first.
    *place = None;
    if !session.is_open() {
        return;
    }
    let mut out = Services { server: None, stop: Arc::default(), problem: None };
    if let Some(port) = session.app.options.api.filter(|_| session.permitted()) {
        let address = if session.app.options.network { "0.0.0.0" } else { "127.0.0.1" };
        match listen(address, port) {
            Some(s) => {
                let s = Arc::new(s);
                let seen: Arc<Mutex<HashMap<IpAddr, (Instant, u32)>>> = Arc::default();
                for _ in 0..WORKERS {
                    let (s, me, stop, seen) = (s.clone(), Arc::downgrade(session), out.stop.clone(), seen.clone());
                    std::thread::spawn(move || {
                        while !stop.load(Ordering::Relaxed) {
                            if let Ok(req) = s.recv() {
                                serve(req, &me, &seen);
                            }
                        }
                    });
                }
                out.server = Some(s);
            }
            None => out.problem = Some(format!("The API could not start: port {port} is in use by another program.")),
        }
    }
    let me = session.clone();
    std::thread::spawn(move || deep(|| me.begin()));
    if session.remote() {
        let (me, stop) = (Arc::downgrade(session), out.stop.clone());
        std::thread::spawn(move || {
            for i in 1u64.. {
                std::thread::sleep(Duration::from_millis(500));
                if stop.load(Ordering::Relaxed) {
                    return;
                }
                let Some(s) = me.upgrade() else { return };
                deep(|| s.begin());
                if i % (2 * LOOK) == 0 {
                    s.look();
                }
            }
        });
    }
    for i in 0..session.app.timers.len() {
        let (me, stop) = (Arc::downgrade(session), out.stop.clone());
        std::thread::spawn(move || timer(i, me, stop));
    }
    *place = Some(out);
}

fn listen(address: &str, port: u16) -> Option<Server> {
    // After a change in the code, the port takes a moment to be free.
    (0..20).find_map(|i| {
        if i > 0 {
            std::thread::sleep(Duration::from_millis(50));
        }
        Server::http((address, port)).ok()
    })
}

fn timer(i: usize, me: Weak<Session>, stop: Arc<AtomicBool>) {
    let Some(seconds) = me.upgrade().map(|s| s.app.timers[i].seconds) else { return };
    let mut next = Instant::now() + Duration::from_secs(seconds);
    while !stop.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(500));
        if Instant::now() < next {
            continue;
        }
        let Some(s) = me.upgrade() else { return };
        if !s.ready() {
            continue;
        }
        deep(|| {
            s.act(|run| {
                run.free = true;
                run.act(&run.app.timers[i].body);
            })
        });
        next = Instant::now() + Duration::from_secs(seconds);
    }
}

type Answer = (u16, Vec<(String, String)>, Vec<u8>);

fn text(status: u16, message: &str) -> Answer {
    let json = ("Content-Type".to_string(), "application/json; charset=utf-8".to_string());
    (status, vec![json], json!({ "error": message }).to_string().into_bytes())
}

fn serve(mut req: Request, me: &Weak<Session>, seen: &Mutex<HashMap<IpAddr, (Instant, u32)>>) {
    let ip = req.remote_addr().map(|a| a.ip());
    let too_many = ip.is_some_and(|ip| {
        let mut seen = lock(seen);
        if seen.len() > 10_000 {
            seen.retain(|_, (t, _)| t.elapsed() < Duration::from_secs(60));
        }
        let e = seen.entry(ip).or_insert((Instant::now(), 0));
        if e.0.elapsed() > Duration::from_secs(60) {
            *e = (Instant::now(), 0);
        }
        e.1 += 1;
        e.1 > RATE
    });
    let answer = match me.upgrade() {
        _ if too_many => text(429, "Too many requests. Wait a minute."),
        Some(s) => {
            // A mistake in one request must not take the others down.
            let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| deep(|| answer(&mut req, &s))));
            done.unwrap_or_else(|_| text(500, "Something went wrong."))
        }
        None => text(503, "The app is closing."),
    };
    let (status, headers, body) = answer;
    let mut res = Response::from_data(body).with_status_code(status);
    let fixed = [("Cache-Control", "no-store"), ("X-Content-Type-Options", "nosniff"), ("X-Frame-Options", "DENY")];
    let fixed = fixed.iter().map(|(k, v)| (k.to_string(), v.to_string()));
    for (k, v) in fixed.chain(headers) {
        if let Ok(h) = Header::from_bytes(k, v) {
            res.add_header(h);
        }
    }
    let _ = req.respond(res);
}

fn answer(req: &mut Request, s: &Session) -> Answer {
    let url = req.url().to_string();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    let parts: Vec<String> = path.split('/').filter(|p| !p.is_empty()).map(decode).collect();
    let method = req.method().as_str().to_uppercase();

    let fits = |route: &[String]| -> Option<Pairs> {
        if route.len() != parts.len() {
            return None;
        }
        let mut names = Pairs::new();
        for (r, p) in route.iter().zip(&parts) {
            match r.strip_prefix(':') {
                Some(n) => names.push((n.to_string(), Value::text(p.as_str()))),
                None if r == p => {}
                None => return None,
            }
        }
        Some(names)
    };
    let here: Vec<_> = s.app.routes.iter().filter_map(|r| Some((r, fits(&r.path)?))).collect();
    // Fixed addresses win over the ones with names, as in /clients/new and /clients/:id.
    let found = here.iter().filter(|(r, _)| r.method == method).min_by_key(|(_, names)| names.len());

    let headers: Pairs = req
        .headers()
        .iter()
        .map(|h| (h.field.as_str().as_str().to_lowercase(), Value::text(h.value.as_str())))
        .collect();
    let header = |n: &str| headers.iter().find(|(k, _)| k == n).map(|(_, v)| stored(v)).unwrap_or_default();
    if !found.is_some_and(|(r, _)| r.public) {
        let bearer = header("authorization");
        let given = bearer.strip_prefix("Bearer ").map_or_else(|| header("x-api-key"), String::from);
        let right = s.api_key(false).unwrap_or_default();
        if right.is_empty() || !same_secret(given.trim().as_bytes(), right.as_bytes()) {
            return text(401, "Send the key of this app in the header: Authorization: Bearer KEY");
        }
    }
    let Some((route, names)) = found else {
        return if here.is_empty() { text(404, "Not found.") } else { text(405, "This address doesn't accept this method.") };
    };
    let mut body = Vec::new();
    match req.as_reader().take(BODY + 1).read_to_end(&mut body) {
        Ok(n) if n as u64 > BODY => return text(413, "This is too large."),
        Ok(_) => {}
        Err(_) => return text(400, "Could not read the request."),
    }
    let raw = String::from_utf8_lossy(&body).into_owned();
    let request = Value::map(vec![
        ("method".into(), Value::text(method)),
        ("path".into(), Value::text(path)),
        ("query".into(), net::read_form(query)),
        ("body".into(), net::read_body(&header("content-type"), &raw)),
        ("text".into(), Value::Text(raw)),
        ("ip".into(), req.remote_addr().map_or(Value::Empty, |a| Value::text(a.ip().to_string()))),
        ("headers".into(), Value::map(headers.clone())),
    ]);

    if !s.ready() {
        return text(503, "The app is waiting for someone to sign in.");
    }
    let mut run = Run::new(&s.app, s.records(), Some(s));
    run.free = true;
    run.locals = names.clone();
    run.locals.push(("request".into(), request));
    let (value, sent) = s.together(|| run.act(&route.body));
    if let Err(message) = sent {
        run.halt = Some(crate::run::Halt { message, meant: false });
    }
    let value = run.export(&value);
    s.touch();
    if let Some(h) = run.halt.take() {
        if h.meant {
            return text(400, &h.message);
        }
        // Details stay here: they could help someone attack the app.
        s.log(format!("Problem in {} {path}: {}", route.method, h.message));
        return text(500, "Something went wrong.");
    }
    match run.reply.take() {
        Some(r) => write(r.status, &r.value, &r.headers),
        None => write(if value == Value::Empty { 204 } else { 200 }, &value, &[]),
    }
}

fn write(status: u16, value: &Value, headers: &[(String, Value)]) -> Answer {
    let mut out: Vec<(String, String)> = headers.iter().map(|(k, v)| (k.clone(), stored(v))).collect();
    let (kind, body) = match value {
        Value::Empty => return (status, out, vec![]),
        Value::Text(t) => ("text/plain; charset=utf-8", t.clone()),
        v => ("application/json; charset=utf-8", to_json(v, false).to_string()),
    };
    if !out.iter().any(|(k, _)| k.eq_ignore_ascii_case("content-type")) {
        out.push(("Content-Type".into(), kind.into()));
    }
    (status, out, body.into_bytes())
}

fn decode(part: &str) -> String {
    match net::read_form(&format!("x={}", part.replace('+', "%2B"))) {
        Value::Map(m) => m.first().map(|(_, v)| stored(v)).unwrap_or_default(),
        _ => String::new(),
    }
}
