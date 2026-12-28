//! What the page does with an app that is open, and what it gets to draw.

use crate::api;
use crate::net;
use crate::run::{Host, Run};
use crate::screen;
use crate::session::{lock, Handle, Session};
use crate::value::{is_true, number, Value};
use serde_json::{json, Value as Json};
use std::collections::BTreeMap;
use std::sync::atomic::Ordering;
use std::sync::Arc;

pub fn change(s: &Arc<Session>, path: &str, b: &Json) -> Result<Json, String> {
    let text = |n: &str| b[n].as_str().ok_or("Something is missing in this request.");
    let data = || text("data").and_then(|d| s.app.data(d).map(|_| d).ok_or("Unknown data."));
    let id = b["id"].as_i64();
    let effects = |list: Vec<Json>| Ok(json!({ "effects": list }));
    match path {
        "/api/permit" => {
            s.permit(b["yes"] == true)?;
            api::start(s);
        }
        "/api/account" => {
            s.use_account(text("what")?, b["email"].as_str().unwrap_or(""), b["password"].as_str().unwrap_or(""))?;
            // What the app does when it opens waits for the account.
            if s.account().is_none() {
                api::start(s);
            }
        }
        "/api/secret" => {
            let name = text("name")?;
            if !s.app.options.secrets.iter().any(|n| n == name) {
                return Err("Unknown key.".into());
            }
            s.store(|x| x.set_secret(name, text("value")?.trim()))?;
        }
        "/api/delete" => {
            let (d, id) = (data()?, id.ok_or("Something is missing in this request.")?);
            allowed(s, |run| run.may("delete", d, Value::Rec(d.into(), id)))?;
            s.delete(d, id)?;
            s.touch();
        }
        "/api/save" => {
            let mut values = BTreeMap::new();
            for (k, v) in b["values"].as_object().ok_or("Something is missing in this request.")? {
                values.insert(k.clone(), v.as_str().ok_or("Values must be text.")?.to_string());
            }
            let owner = b["owner"]["data"].as_str().zip(b["owner"]["id"].as_i64());
            let d = data()?;
            allowed(s, |run| match id {
                Some(id) => run.may("change", d, Value::Rec(d.into(), id)),
                None => {
                    let made = run.fresh(d, &values, owner);
                    run.may("add", d, made)
                }
            })?;
            let saved = s.save(d, id, &values, owner)?;
            s.touch();
            return Ok(json!({ "saved": saved }));
        }
        "/api/use" => {
            let handle = |n: &str| {
                let id = b[n].as_u64()?;
                lock(&s.handles).all.get(&id).cloned()
            };
            if b["set"].is_null() && b["act"].is_null() {
                return Err("Something is missing in this request.".into());
            }
            let (place, action) = (handle("set"), handle("act"));
            if place.is_none() && action.is_none() {
                return Err("The screen changed. Try again.".into());
            }
            if let Some(Handle::Visit(url)) = &action {
                return visit(url);
            }
            return effects(s.act(|run| {
                if let Some(Handle::Place(e, locals)) = place {
                    run.locals = locals;
                    let was = run.eval(&e);
                    let value = match (&b["value"], was) {
                        (Json::Bool(b), _) => Value::Bool(*b),
                        // What starts as a number stays one.
                        (Json::String(t), Value::Num(_)) => number(t).map_or(Value::Num(0.0), Value::Num),
                        (Json::String(t), _) => Value::text(t.as_str()),
                        _ => Value::Empty,
                    };
                    run.set(&e, value);
                }
                if let Some(Handle::Act(i, locals)) = action {
                    run.locals = locals;
                    run.act(&run.app.acts[i]);
                }
            }));
        }
        // The editor opens and closes a window of the app to change what is in it.
        "/api/peek" => {
            let name = text("name")?;
            if !s.app.states.iter().any(|x| x.name == name) {
                return Err("The screen changed. Try again.".into());
            }
            s.set_state(name, Value::Bool(b["on"] == true));
            s.touch();
            return Ok(json!({}));
        }
        "/api/click" => {
            let action = b["action"].as_u64().unwrap_or(u64::MAX) as usize;
            let fits = s.app.funcs.get(action).is_some_and(|f| f.action && f.params.len() == 1);
            let record = Value::Rec(data()?.to_string(), id.ok_or("Something is missing in this request.")?);
            if !fits {
                return Err("Unknown action.".into());
            }
            return effects(s.act(|run| drop(run.own(action, vec![record]))));
        }
        "/api/visit" => return visit(text("url")?),
        _ => return Err("Not found.".into()),
    }
    Ok(json!({}))
}

/// Asks the `allow` lines of the app.
fn allowed(s: &Session, f: impl FnOnce(&mut Run) -> bool) -> Result<(), String> {
    let mut run = Run::new(&s.app, s.records(), Some(s));
    if f(&mut run) { Ok(()) } else { Err("You don't have permission to do this.".into()) }
}

fn visit(url: &str) -> Result<Json, String> {
    if !net::is_link(url) {
        return Err("This address can't be opened.".into());
    }
    crate::open_with_system(url);
    Ok(json!({}))
}

/// Everything the page needs: what the app is, the open screen and, when they changed, the records.
pub fn state(s: &Session, at: &str, seen: &str) -> Result<Json, String> {
    if let Some(w) = s.waiting() {
        return Ok(w);
    }
    let changes = s.changes.load(Ordering::Relaxed);
    let all = if s.remote() { s.records() } else { s.store(|x| x.records(&s.app))? };
    let mut run = Run::new(&s.app, all, Some(s));
    run.only_visible();
    // A screen the person can't open gives its place to the first one they can.
    let open: Vec<bool> = s.app.screens.iter().map(|x| x.when.as_ref().is_none_or(|w| is_true(&run.eval(w)))).collect();
    let first = |tab: bool| s.app.screens.iter().zip(&open).position(|(x, o)| *o && !(tab && x.hidden));
    let asked = at.parse().unwrap_or(0).min(s.app.screens.len().saturating_sub(1));
    let at = if open.get(asked) == Some(&false) { first(true).or(first(false)).unwrap_or(usize::MAX) } else { asked };
    let o = &s.app.options;
    let screens: Vec<Json> = s.app.screens.iter().zip(&open).map(|(x, o)| json!({ "name": x.name, "hidden": x.hidden || !o })).collect();
    let secrets = o.secrets.iter().map(|n| json!({ "name": n, "set": s.secret(n).is_some() })).collect::<Vec<_>>();
    let problem = lock(&s.services).as_ref().and_then(|x| x.problem.clone());
    let live = !s.app.timers.is_empty() || !s.app.routes.is_empty();
    let shown = screen::screen(s, &mut run, at);
    let mut j = json!({
        "app": s.app.name, "screens": screens, "at": if at == usize::MAX { asked } else { at }, "screen": shown, "changes": changes, "currency": o.currency,
        "theme": screen::theme(&mut run), "secrets": secrets, "permission": s.permission(), "password": s.has_password(),
        "signed": o.asks.then(|| s.state(crate::cloud::ACCOUNT).key("email").map(crate::value::stored)).flatten(), "online": s.remote(),
        "api": o.api, "api_problem": problem, "live": live || s.remote()
    });
    if seen != changes.to_string() {
        j["data"] = screen::data(&mut run);
        j["records"] = screen::records(&mut run);
    }
    if let Some(h) = run.halt.take() {
        let text = format!("Problem: {}", h.message);
        // The screen is drawn often: once is enough, and it isn't a change.
        let mut logs = lock(&s.logs);
        if logs.back().is_none_or(|l| l.1 != text) {
            let n = logs.back().map_or(1, |l| l.0 + 1);
            logs.push_back((n, text));
        }
        drop(logs);
        j["effects"] = json!([{ "do": "say", "text": h.message, "bad": true }]);
    }
    Ok(j)
}
