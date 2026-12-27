//! The assistant's free option: models on the internet, through the person's own OpenRouter account.
//!
//! The person signs in on OpenRouter's page, in their browser, and Nyx receives a key made for it.
//! Only models that cost nothing are ever asked for, so using it can't create a bill.

use crate::home;
use crate::session::lock;
use crate::vault;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde_json::{json, Value as Json};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const ID: &str = "online";
const SITE: &str = "https://openrouter.ai";
/// The best free ones for writing code, in order. Those that stop being offered are skipped.
const LIKED: [&str; 3] = ["z-ai/glm-5.3:free", "nvidia/nemotron-3-ultra-550b-a55b:free", "google/gemma-4-31b-it:free"];
/// Chooses among the free models that are available.
const ANY_FREE: &str = "openrouter/free";
/// How long the page waits for the person to sign in.
const PATIENCE: Duration = Duration::from_secs(600);

#[derive(Default)]
struct Signing {
    /// Each attempt has a number, and only the last one counts.
    turn: u64,
    waiting: bool,
    link: String,
    problem: Option<String>,
}
static SIGNING: Mutex<Signing> = Mutex::new(Signing { turn: 0, waiting: false, link: String::new(), problem: None });

/// Tests use a server of their own on this computer.
fn test_site() -> Option<String> {
    std::env::var("NYX_ONLINE").ok().filter(|s| s.starts_with("http://127.0.0.1:"))
}
fn site() -> String {
    test_site().unwrap_or_else(|| SITE.into())
}
pub fn address() -> String {
    format!("{}/api/v1/chat/completions", site())
}

fn file() -> Result<std::path::PathBuf, String> {
    Ok(home::folder()?.join("online.key"))
}
pub fn key() -> Option<String> {
    vault::kept(&file().ok()?).and_then(|b| String::from_utf8(b.to_vec()).ok())
}
pub fn forget() {
    if let Ok(f) = file() {
        let _ = std::fs::remove_file(f);
    }
    let mut s = lock(&SIGNING);
    s.turn += 1;
    s.waiting = false;
    s.problem = None;
}

pub fn state() -> Json {
    let s = lock(&SIGNING);
    json!({ "connected": key().is_some(), "waiting": s.waiting, "link": if s.waiting { s.link.as_str() } else { "" }, "problem": s.problem })
}

/// Opens the sign-in page and waits, in the background, for the answer to come back to this computer.
pub fn connect() -> Result<(), String> {
    let verifier = URL_SAFE_NO_PAD.encode(vault::random::<32>()?);
    let secret = URL_SAFE_NO_PAD.encode(vault::random::<16>()?);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let door = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("Could not wait for the sign-in: {e}"))?;
    let port = door.local_addr().map_err(|e| e.to_string())?.port();
    door.set_nonblocking(true).map_err(|e| e.to_string())?;
    let link = format!(
        "{}/auth?callback_url=http%3A%2F%2Flocalhost%3A{port}%2Fcallback&code_challenge={challenge}&code_challenge_method=S256&state={secret}&key_label=Nyx",
        site()
    );
    let turn = {
        let mut s = lock(&SIGNING);
        s.turn += 1;
        (s.waiting, s.link, s.problem) = (true, link.clone(), None);
        s.turn
    };
    std::thread::spawn(move || {
        let end = wait(&door, turn, &secret).and_then(|code| code.map(|c| exchange(&c, &verifier)).transpose());
        let mut s = lock(&SIGNING);
        if s.turn == turn {
            s.waiting = false;
            s.problem = end.err();
        }
    });
    if test_site().is_none() {
        crate::open_with_system(&link);
    }
    Ok(())
}

/// The code the browser brings, or nothing when this attempt was given up.
fn wait(door: &TcpListener, turn: u64, secret: &str) -> Result<Option<String>, String> {
    let start = Instant::now();
    while start.elapsed() < PATIENCE {
        if lock(&SIGNING).turn != turn {
            return Ok(None);
        }
        match door.accept() {
            Ok((visit, _)) => {
                if let Some(answer) = hear(visit, secret) {
                    return answer.map(Some);
                }
            }
            Err(_) => std::thread::sleep(Duration::from_millis(150)),
        }
    }
    Err("The sign-in took too long. Try again.".into())
}

/// One visit from the browser. Anything that isn't the answer to this sign-in is ignored.
fn hear(mut visit: TcpStream, secret: &str) -> Option<Result<String, String>> {
    visit.set_nonblocking(false).ok()?;
    visit.set_read_timeout(Some(Duration::from_secs(3))).ok()?;
    let mut line = String::new();
    BufReader::new((&visit).take(8000)).read_line(&mut line).ok()?;
    let answer = understand(&line, secret);
    let (status, title, text) = match &answer {
        Some(Ok(_)) => ("200 OK", "Almost there", "You can close this page and go back to Nyx."),
        Some(Err(_)) => ("200 OK", "Not connected", "Nothing was connected. Go back to Nyx to try again."),
        None => ("404 Not Found", "Nothing here", "This address is only for signing in."),
    };
    let page = format!(
        "<!DOCTYPE html><html lang=en><meta charset=utf-8><title>Nyx</title><style>body{{font:17px system-ui;background:#f4f2ee;color:#1c1917;display:grid;place-content:center;text-align:center;min-height:90vh}}h1{{color:#3a3f86}}</style><h1>{title}</h1><p>{text}</p></html>"
    );
    let _ = write!(
        visit,
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{page}",
        page.len()
    );
    answer
}

fn understand(line: &str, secret: &str) -> Option<Result<String, String>> {
    let query = line.strip_prefix("GET /callback?")?.split(' ').next()?;
    let get = |name: &str| query.split('&').find_map(|p| p.strip_prefix(name)?.strip_prefix('='));
    if get("error").is_some() {
        return Some(Err("The sign-in was cancelled.".into()));
    }
    if get("state") != Some(secret) {
        return None;
    }
    let code = get("code")?;
    let plain = !code.is_empty() && code.len() < 500 && code.chars().all(|c| c.is_ascii_alphanumeric() || "-_.~".contains(c));
    plain.then(|| Ok(code.to_string()))
}

fn exchange(code: &str, verifier: &str) -> Result<(), String> {
    let trouble = "OpenRouter didn't finish the sign-in. Try again.".to_string();
    let body = json!({ "code": code, "code_verifier": verifier, "code_challenge_method": "S256" });
    let mut res = crate::ai::web(30)
        .post(&format!("{}/api/v1/auth/keys", site()))
        .header("Content-Type", "application/json")
        .send(body.to_string())
        .map_err(|_| "Could not reach OpenRouter. Check the internet connection.".to_string())?;
    let mut text = String::new();
    let _ = res.body_mut().as_reader().take(100_000).read_to_string(&mut text);
    let key = serde_json::from_str::<Json>(&text).ok().and_then(|j| j["key"].as_str().map(str::to_string));
    match key {
        Some(k) if res.status() == 200 && !k.is_empty() && k.chars().all(|c| c.is_ascii_graphic()) => vault::keep(&file()?, k.as_bytes()),
        _ => Err(trouble),
    }
}

/// The free models to ask for, best first. The list is read once each time Nyx opens.
pub fn models() -> Vec<String> {
    static FOUND: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let mut found = lock(&FOUND);
    if found.is_empty() {
        let list = (|| -> Option<Json> {
            let mut res = crate::ai::web(20).get(&format!("{}/api/v1/models", site())).call().ok()?;
            let mut text = String::new();
            res.body_mut().as_reader().take(20_000_000).read_to_string(&mut text).ok()?;
            serde_json::from_str(&text).ok()
        })();
        *found = list.map(|l| choose(&l)).unwrap_or_default();
    }
    match found.is_empty() {
        true => vec![ANY_FREE.into()],
        false => found.clone(),
    }
}

fn choose(list: &Json) -> Vec<String> {
    let free = |m: &Json| ["prompt", "completion"].iter().all(|p| m["pricing"][p].as_str().and_then(|v| v.parse::<f64>().ok()) == Some(0.0));
    let offered: Vec<&str> = list["data"].as_array().into_iter().flatten().filter(|m| free(m)).filter_map(|m| m["id"].as_str()).collect();
    LIKED.iter().filter(|l| l.ends_with(":free") && offered.contains(l)).map(|l| l.to_string()).collect()
}

/// What to tell the person when OpenRouter refuses a request.
pub fn refusal(status: u16, said: &str) -> String {
    match status {
        401 => {
            forget();
            "OpenRouter doesn't accept this connection anymore. Connect again.".into()
        }
        429 if said.contains("per-day") || said.contains("per day") => {
            "The free requests of today are over. They come back tomorrow, or you can use a model on this computer.".into()
        }
        429 => "The free models are busy right now. Wait a minute and try again.".into(),
        404 if said.contains("polic") => {
            "Your OpenRouter account doesn't allow free models yet. Allow them at openrouter.ai/settings/privacy and try again.".into()
        }
        402 | 403 => "OpenRouter refused the request for this account. See openrouter.ai/activity.".into(),
        _ => format!("The online assistant could not answer now ({status}). Try again in a little while."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_answer_to_this_sign_in_is_accepted() {
        let hear = |l: &str| understand(l, "abc");
        assert_eq!(hear("GET /callback?code=x-1&state=abc HTTP/1.1"), Some(Ok("x-1".into())));
        assert_eq!(hear("GET /callback?code=x-1&state=other HTTP/1.1"), None);
        assert_eq!(hear("GET /callback?code=x-1 HTTP/1.1"), None);
        assert_eq!(hear("GET /callback?code=x%22&state=abc HTTP/1.1"), None);
        assert_eq!(hear("GET /favicon.ico HTTP/1.1"), None);
        assert!(hear("GET /callback?error=access_denied HTTP/1.1").unwrap().is_err());
    }

    #[test]
    fn a_model_that_costs_something_is_never_chosen() {
        let m = |id: &str, price: &str| json!({ "id": id, "pricing": { "prompt": price, "completion": price } });
        let list = json!({ "data": [m(LIKED[1], "0"), m(LIKED[0], "0.000001"), m("other/one", "0")] });
        assert_eq!(choose(&list), vec![LIKED[1].to_string()]);
        assert!(choose(&json!({})).is_empty());
        assert!(LIKED.iter().all(|l| l.ends_with(":free")));
    }
}
