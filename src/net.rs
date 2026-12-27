//! Requests to other services. An app only reaches the addresses written in its file.

use crate::value::{from_json, is_true, stored, to_json, Pairs, Value};
use serde_json::Value as Json;
use std::io::Read;
use std::time::Duration;
use ureq::http::{Method, Request};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

const LIMIT: u64 = 50_000_000;

pub enum Body {
    Json(Json),
    Text(String),
    File(String, Vec<u8>),
}

pub struct Answer {
    pub status: u16,
    pub headers: Pairs,
    pub body: Body,
}

/// Addresses the system may open for the person.
pub fn is_link(text: &str) -> bool {
    let known = ["https://", "http://", "mailto:", "tel:"].iter().any(|p| text.starts_with(p));
    known && !text.contains(|c: char| c.is_control() || c.is_whitespace() || "\"<>^`{|}\\".contains(c))
}

pub fn encode(text: &str) -> String {
    let safe = |b: u8| b.is_ascii_alphanumeric() || b"-_.~".contains(&b);
    text.bytes().map(|b| if safe(b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn is_here(host: &str) -> bool {
    matches!(host, "localhost" | "127.0.0.1")
}

/// Checks an address against the list in the file.
pub fn allowed(connects: &[String], url: &str) -> Result<(), String> {
    let bad = || format!("\"{}\" isn't a valid address.", url.chars().take(100).collect::<String>());
    let uri: ureq::http::Uri = url.parse().map_err(|_| bad())?;
    let host = uri.host().ok_or_else(bad)?.to_lowercase();
    if uri.authority().is_some_and(|a| a.as_str().contains('@')) {
        return Err(bad());
    }
    let place = uri.port_u16().map_or(host.clone(), |p| format!("{host}:{p}"));
    let fits = |rule: &String| match rule.strip_prefix("*.") {
        Some(end) => place.strip_suffix(end).is_some_and(|start| start.ends_with('.')),
        None => *rule == place,
    };
    if !connects.iter().any(fits) {
        return Err(format!("This app isn't allowed to talk to {place}. Add it to connects, under app."));
    }
    match uri.scheme_str() {
        Some("https") => Ok(()),
        Some("http") if is_here(&host) => Ok(()),
        _ => Err(format!("Use https to talk to {place}, so nobody can read it on the way.")),
    }
}

fn agent(seconds: f64, family: ureq::config::IpFamily) -> ureq::Agent {
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs_f64(seconds)))
        .user_agent("nyx")
        .ip_family(family)
        .build()
        .into()
}

pub fn request(connects: &[String], method: &str, url: &str, named: &Pairs) -> Result<Answer, String> {
    let given = |n: &str| named.iter().find(|(k, _)| k == n).map(|(_, v)| v).filter(|v| **v != Value::Empty);
    let raw = |v: &Value| if let Value::Secret(s) = v { s.clone() } else { stored(v) };
    let pairs = |v: &Value| match v {
        Value::Map(m) => m.iter().map(|(k, v)| (k.clone(), raw(v))).collect(),
        _ => vec![],
    };
    let form = |v: &Value| pairs(v).iter().map(|(k, v)| format!("{}={}", encode(k), encode(v))).collect::<Vec<_>>().join("&");
    let mut url = url.to_string();
    if let Some(q) = given("query") {
        url = format!("{url}{}{}", if url.contains('?') { '&' } else { '?' }, form(q));
    }
    let mut headers: Vec<(String, String)> = given("headers").map(&pairs).unwrap_or_default();
    let has = |h: &[(String, String)], n: &str| h.iter().any(|(k, _)| k.eq_ignore_ascii_case(n));
    let mut body = String::new();
    let kind = match (given("form"), given("body")) {
        (Some(f), _) => {
            body = form(f);
            "application/x-www-form-urlencoded"
        }
        (_, Some(v @ (Value::Map(_) | Value::List(_)))) => {
            body = to_json(v, true).to_string();
            "application/json"
        }
        (_, Some(v)) => {
            body = raw(v);
            "text/plain; charset=utf-8"
        }
        _ => "",
    };
    if !kind.is_empty() && !has(&headers, "content-type") {
        headers.push(("Content-Type".into(), kind.into()));
    }
    let seconds = given("timeout").and_then(crate::value::as_num).unwrap_or(60.0).clamp(1.0, 600.0);
    // Many networks announce IPv6 without carrying it, and waiting for that to fail takes
    // long. The older kind goes first, and the other one only when it can't even connect.
    let agents = [agent(seconds, ureq::config::IpFamily::Ipv4Only), agent(seconds, ureq::config::IpFamily::Any)];
    let mut method = match method {
        "get" => Method::GET,
        "post" => Method::POST,
        "put" => Method::PUT,
        "patch" => Method::PATCH,
        _ => Method::DELETE,
    };
    for _ in 0..6 {
        allowed(connects, &url)?;
        let bad = |_| "One of the headers of this request isn't valid.".to_string();
        // What goes wrong is told without the address, which may carry a key.
        let failed = |e: ureq::Error| match e {
            ureq::Error::Timeout(_) => "The service took too long to answer.".to_string(),
            ureq::Error::HostNotFound => "Could not find this service. Check the internet connection.".into(),
            e => format!("Could not talk to the service: {e}"),
        };
        let send = |agent: &ureq::Agent| -> Result<_, String> {
            let req = headers.iter().fold(Request::builder().method(method.clone()).uri(&url), |r, (k, v)| r.header(k, v));
            Ok(if body.is_empty() && kind.is_empty() {
                agent.run(req.body(()).map_err(bad)?)
            } else {
                agent.run(req.body(body.clone()).map_err(bad)?)
            })
        };
        let mut res = match send(&agents[0])? {
            // Nothing was sent yet, so trying again can't do anything twice.
            Err(ureq::Error::HostNotFound | ureq::Error::ConnectionFailed) => send(&agents[1])?,
            other => other,
        }
        .map_err(failed)?;
        let status = res.status().as_u16();
        let next = res.headers().get("location").and_then(|l| l.to_str().ok()).map(String::from);
        if let (301 | 302 | 303 | 307 | 308, Some(next)) = (status, next) {
            let to = join(&url, &next);
            if origin(&to) != origin(&url) {
                // Keys meant for one address never follow to another.
                headers.clear();
                if !body.is_empty() {
                    return Err("The service sent this request somewhere else, so it was stopped.".into());
                }
            }
            if status == 303 || (status < 303 && method == Method::POST) {
                method = Method::GET;
                body.clear();
            }
            url = to;
            continue;
        }
        let headers: Pairs = res
            .headers()
            .iter()
            .map(|(k, v)| (k.as_str().to_string(), Value::text(String::from_utf8_lossy(v.as_bytes()))))
            .collect();
        let kind = res.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_lowercase();
        let mut bytes = Vec::new();
        let read = res.body_mut().as_reader().take(LIMIT + 1).read_to_end(&mut bytes);
        read.map_err(|e| format!("The answer of the service stopped halfway: {e}"))?;
        if bytes.len() as u64 > LIMIT {
            return Err("The answer of the service is too large.".into());
        }
        let kind = kind.split(';').next().unwrap_or("").trim().to_string();
        let media = ["image/", "audio/", "video/"].iter().any(|p| kind.starts_with(p)) || kind == "application/pdf";
        let body = if media {
            Body::File(kind, bytes)
        } else {
            let text = String::from_utf8_lossy(&bytes).into_owned();
            match serde_json::from_str(&text) {
                Ok(j) if kind.contains("json") || matches!(j, Json::Object(_) | Json::Array(_)) => Body::Json(j),
                _ => Body::Text(text),
            }
        };
        return Ok(Answer { status, headers, body });
    }
    Err("The service kept sending this request somewhere else.".into())
}

fn origin(url: &str) -> &str {
    let start = url.find("://").map_or(0, |i| i + 3);
    url[start..].find(['/', '?', '#']).map_or(url, |i| &url[..start + i])
}

fn join(from: &str, to: &str) -> String {
    if to.contains("://") {
        return to.to_string();
    }
    if let Some(rest) = to.strip_prefix("//") {
        return format!("https://{rest}");
    }
    if to.starts_with('/') {
        return format!("{}{to}", origin(from));
    }
    let bare = from.split(['?', '#']).next().unwrap_or(from);
    let folder = bare.rfind('/').filter(|i| *i >= origin(from).len()).map_or(bare, |i| &bare[..i]);
    format!("{folder}/{to}")
}

/// What a page or a form sent, as values.
pub fn read_form(text: &str) -> Value {
    let part = |t: &str| {
        let t = t.replace('+', " ");
        let mut out = Vec::new();
        let b = t.as_bytes();
        let mut i = 0;
        while i < b.len() {
            let code = b.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
            match code.filter(|_| b[i] == b'%') {
                Some(c) => {
                    out.push(c);
                    i += 3;
                }
                None => {
                    out.push(b[i]);
                    i += 1;
                }
            }
        }
        String::from_utf8_lossy(&out).into_owned()
    };
    let pairs = text.split('&').filter(|p| !p.is_empty()).map(|p| {
        let (k, v) = p.split_once('=').unwrap_or((p, ""));
        (part(k), Value::Text(part(v)))
    });
    Value::map(pairs.collect())
}

/// JSON when it is JSON, otherwise what the form had, otherwise the text.
pub fn read_body(kind: &str, text: &str) -> Value {
    if kind.contains("x-www-form-urlencoded") {
        return read_form(text);
    }
    match serde_json::from_str::<Json>(text) {
        Ok(j) => from_json(&j),
        Err(_) if is_true(&Value::text(text)) => Value::text(text),
        Err(_) => Value::Empty,
    }
}
