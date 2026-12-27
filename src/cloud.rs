//! Signing in, and data kept in Firebase or Supabase. Both are used with the same words, and
//! what each person can do there is decided by the rules of the service, not by the app.

use crate::lang::Kind;
use crate::net;
use crate::run::{Halt, Run};
use crate::value::{as_num, from_json, is_true, stored, to_json, Pairs, Value};
use serde_json::{json, Map, Value as Json};

#[derive(Debug, Clone, PartialEq)]
pub struct Cloud {
    pub firebase: bool,
    /// The project of Firebase, or the address of Supabase.
    pub place: String,
    pub key: String,
}

/// The names of what is remembered. No app can use them, because names don't have spaces.
pub const ME: &str = " me";
const TOKEN: &str = " token";
pub const REFRESH: &str = " refresh";
const EXPIRES: &str = " expires";
pub const KEPT: &str = " cloud";

const DENIED: &str = "You don't have permission to do this.";

impl Cloud {
    /// Reads what the file says, and refuses the keys that can't be in it.
    pub fn new(firebase: bool, place: &str, key: &str) -> Result<Cloud, String> {
        let key = key.trim();
        let bare = place.trim().trim_end_matches('/').trim_end_matches("/rest/v1").trim_end_matches('/');
        let master = claims(key)["role"] == "service_role";
        if key.starts_with("sb_secret_") || master || key.contains("PRIVATE KEY") {
            return Err("This key opens everything and can't be in an app. Use the public one: publishable in Supabase, or the web API key in Firebase.".into());
        }
        let fine = |c: char| c.is_ascii_alphanumeric() || "-.:_".contains(c);
        let host = bare.trim_start_matches("https://").trim_start_matches("http://");
        if key.is_empty() || host.is_empty() || !host.chars().all(fine) {
            return Err("Write the address and the key in quotes, separated by a comma.".into());
        }
        if firebase {
            return Ok(Cloud { firebase, place: host.into(), key: key.into() });
        }
        let host = host.to_lowercase();
        let here = matches!(host.split(':').next(), Some("localhost" | "127.0.0.1"));
        Ok(Cloud { firebase, place: format!("http{}://{host}", if here { "" } else { "s" }), key: key.into() })
    }

    pub fn hosts(&self) -> Vec<String> {
        match self.firebase {
            true => ["identitytoolkit", "securetoken", "firestore"].map(|n| format!("{n}.googleapis.com")).to_vec(),
            false => vec![self.place.split("://").last().unwrap_or("").to_string()],
        }
    }

    fn auth(&self, what: &str) -> String {
        if !self.firebase {
            let to = match what {
                "in" => "token?grant_type=password",
                "up" => "signup",
                "again" => "token?grant_type=refresh_token",
                "out" => "logout?scope=local",
                _ => "recover",
            };
            return format!("{}/auth/v1/{to}", self.place);
        }
        let key = net::encode(&self.key);
        match what {
            "again" => format!("https://securetoken.googleapis.com/v1/token?key={key}"),
            "in" => format!("https://identitytoolkit.googleapis.com/v1/accounts:signInWithPassword?key={key}"),
            "up" => format!("https://identitytoolkit.googleapis.com/v1/accounts:signUp?key={key}"),
            _ => format!("https://identitytoolkit.googleapis.com/v1/accounts:sendOobCode?key={key}"),
        }
    }

    /// The address of a table or a collection, which may be inside a document: teams/1/tasks.
    fn table(&self, name: &str) -> String {
        let path = name.split('/').map(net::encode).collect::<Vec<_>>().join("/");
        match self.firebase {
            true => format!("https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents/{path}", self.place),
            false => format!("{}/rest/v1/{path}", self.place),
        }
    }
}

/// What a token says. It came straight from the service, so there is nobody to doubt.
fn claims(token: &str) -> Json {
    use base64::Engine;
    let part = token.split('.').nth(1).unwrap_or("").trim_end_matches('=');
    let raw = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(part).unwrap_or_default();
    serde_json::from_slice(&raw).unwrap_or_default()
}

fn person(token: &str) -> Value {
    let c = claims(token);
    // In Supabase "role" is about the database. The one of the person is in what only the owner can change.
    let role = [&c["app_metadata"]["role"], &c["user_role"], if c["app_metadata"].is_null() { &c["role"] } else { &Json::Null }];
    let role = role.into_iter().find(|r| r.is_string()).cloned().unwrap_or_default();
    let name = [&c["name"], &c["user_metadata"]["name"], &c["user_metadata"]["full_name"]];
    let name = name.into_iter().find(|r| r.is_string()).cloned().unwrap_or_default();
    from_json(&json!({ "id": c["sub"], "email": c["email"], "name": name, "role": role }))
}

/// A value the way Firestore writes it.
fn packed(j: &Json) -> Json {
    match j {
        Json::Null => json!({ "nullValue": null }),
        Json::Bool(b) => json!({ "booleanValue": b }),
        Json::Number(n) => match n.as_f64().filter(|f| f.fract() == 0.0 && f.abs() < 9e15) {
            Some(whole) => json!({ "integerValue": (whole as i64).to_string() }),
            None => json!({ "doubleValue": n }),
        },
        Json::String(s) => json!({ "stringValue": s }),
        Json::Array(l) => json!({ "arrayValue": { "values": l.iter().map(packed).collect::<Vec<_>>() } }),
        Json::Object(m) => json!({ "mapValue": { "fields": fields(m) } }),
    }
}
fn fields(m: &Map<String, Json>) -> Json {
    Json::Object(m.iter().filter(|(k, _)| *k != "id").map(|(k, v)| (k.clone(), packed(v))).collect())
}
fn unpacked(j: &Json) -> Json {
    let Some((kind, v)) = j.as_object().and_then(|m| m.iter().next()) else { return Json::Null };
    match kind.as_str() {
        "integerValue" => v.as_str().and_then(|s| s.parse::<i64>().ok()).map_or(Json::Null, |n| json!(n)),
        "arrayValue" => Json::Array(v["values"].as_array().into_iter().flatten().map(unpacked).collect()),
        "mapValue" => Json::Object(v["fields"].as_object().into_iter().flatten().map(|(k, v)| (k.clone(), unpacked(v))).collect()),
        _ => v.clone(),
    }
}
/// A document of Firestore as a plain value, with its id.
fn document(d: &Json) -> Json {
    let id = d["name"].as_str().and_then(|n| n.rsplit('/').next()).unwrap_or("");
    let mut out = Map::from_iter([("id".to_string(), json!(id))]);
    out.extend(d["fields"].as_object().into_iter().flatten().map(|(k, v)| (k.clone(), unpacked(v))));
    Json::Object(out)
}
fn path_of(field: &str) -> String {
    let simple = field.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !field.starts_with(|c: char| c.is_ascii_digit());
    if simple { field.into() } else { format!("`{}`", field.replace('\\', "\\\\").replace('`', "\\`")) }
}

/// The question Firestore understands, for one collection.
fn question(name: &str, filter: &Map<String, Json>, sort: Option<(&str, bool)>, limit: Option<u32>) -> Json {
    let one = |(k, v): (&String, &Json)| {
        let op = if v.is_array() { "IN" } else { "EQUAL" };
        json!({ "fieldFilter": { "field": { "fieldPath": path_of(k) }, "op": op, "value": packed(v) } })
    };
    let mut q = json!({ "from": [{ "collectionId": name }] });
    if !filter.is_empty() {
        q["where"] = json!({ "compositeFilter": { "op": "AND", "filters": filter.iter().map(one).collect::<Vec<_>>() } });
    }
    if let Some((by, down)) = sort {
        q["orderBy"] = json!([{ "field": { "fieldPath": path_of(by) }, "direction": if down { "DESCENDING" } else { "ASCENDING" } }]);
    }
    if let Some(n) = limit {
        q["limit"] = json!(n);
    }
    json!({ "structuredQuery": q })
}

/// How Supabase wants a value compared.
fn compared(v: &Json) -> String {
    let plain = |v: &Json| v.as_str().map_or_else(|| v.to_string(), String::from);
    match v {
        Json::Null => "is.null".into(),
        Json::Array(l) => {
            let quoted = |v: &Json| format!("\"{}\"", plain(v).replace('\\', "\\\\").replace('"', "\\\""));
            format!("in.({})", l.iter().map(quoted).collect::<Vec<_>>().join(","))
        }
        v => format!("eq.{}", plain(v)),
    }
}

/// The reasons people meet when signing in, in plain words.
fn reason(body: &Json) -> Option<&'static str> {
    let text = body.to_string();
    let has = |list: &[&str]| list.iter().any(|w| text.contains(w));
    Some(match () {
        _ if has(&["INVALID_LOGIN_CREDENTIALS", "EMAIL_NOT_FOUND", "INVALID_PASSWORD", "invalid_credentials"]) => "The email or the password is wrong.",
        _ if has(&["EMAIL_EXISTS", "user_already_exists", "email_exists"]) => "There is already an account with this email.",
        _ if has(&["WEAK_PASSWORD", "weak_password", "MISSING_PASSWORD"]) => "Choose a longer password.",
        _ if has(&["INVALID_EMAIL", "email_address_invalid", "MISSING_EMAIL"]) => "This email isn't valid.",
        _ if has(&["USER_DISABLED", "user_banned"]) => "This account was turned off.",
        _ if has(&["TOO_MANY_ATTEMPTS", "over_request_rate_limit", "over_email_send_rate_limit"]) => "Too many tries. Wait a little and try again.",
        _ if has(&["email_not_confirmed"]) => "Confirm your email first. The service sent you a message.",
        _ if has(&["OPERATION_NOT_ALLOWED", "CONFIGURATION_NOT_FOUND", "email_provider_disabled", "signup_disabled"]) => "Turn on accounts with email and password in the service.",
        _ if has(&["API_KEY_INVALID", "Invalid API key"]) => "The service doesn't know the key written in this app.",
        _ => return None,
    })
}

impl Run<'_> {
    // ------------------------------------------------------------ who can do what

    /// Stops because of a rule of the app, which isn't a mistake in it.
    fn deny(&mut self, message: &str) -> Value {
        if self.halt.is_none() {
            self.halt = Some(Halt { message: message.into(), meant: true });
        }
        Value::Empty
    }

    /// Who is signed in: a record of the app, or what the service says about the person.
    pub fn me(&self) -> Value {
        match self.state_of(ME) {
            Value::Rec(d, id) if !self.exists(&d, id) => Value::Empty,
            v => v,
        }
    }

    /// Whether the `allow` lines let the person see, add, change or delete something.
    pub fn may(&mut self, what: &str, data: &str, about: Value) -> bool {
        let app = self.app;
        let rule = app.data(data).and_then(|d| d.rules.iter().find(|r| r.name == what));
        self.free || rule.is_none_or(|r| is_true(&self.alone(vec![about], &r.expr)))
    }

    pub fn check(&mut self, what: &str, data: &str, about: Value) -> bool {
        let fine = self.may(what, data, about);
        if !fine {
            self.deny(DENIED);
        }
        fine && self.halt.is_none()
    }

    /// Whether adding is possible at all, when that doesn't depend on what is filled in.
    pub fn may_add(&mut self, data: &str) -> bool {
        let app = self.app;
        let rule = app.data(data).and_then(|d| d.rules.iter().find(|r| r.name == "add"));
        rule.is_none_or(|r| crate::lang::about_record(&r.expr) || self.may("add", data, Value::map(vec![])))
    }

    /// Leaves only what the person can see, so nothing on the screen can count or show the rest.
    pub fn only_visible(&mut self) {
        let app = self.app;
        let hidden: Vec<_> = app.data.iter().filter(|d| d.rules.iter().any(|r| r.name == "see")).collect();
        if hidden.is_empty() {
            return;
        }
        let me = self.me();
        let mut all = (*self.records).clone();
        for d in hidden {
            if let Some(list) = all.get_mut(&d.name) {
                list.retain(|r| {
                    let one = Value::Rec(d.name.clone(), r.id);
                    one == me || self.may("see", &d.name, one)
                });
            }
        }
        self.see(all);
    }

    // ------------------------------------------------------------ signing in

    pub fn cloud(&mut self, f: &str, a: Vec<Value>, named: Pairs) -> Value {
        let text = |i: usize| a.get(i).map(stored).unwrap_or_default();
        match (f, a.first()) {
            ("me", _) => return self.me(),
            ("sign_in", Some(Value::Rec(..))) if a.len() == 1 => {
                self.forget();
                self.keep_state(ME, a[0].clone());
                return a[0].clone();
            }
            ("sign_in", _) if a.len() == 1 => return self.deny("The email or the password is wrong."),
            _ => {}
        }
        let Some(c) = self.app.options.cloud.clone() else {
            if f == "sign_out" {
                self.forget();
                return Value::Empty;
            }
            return self.fail("This app doesn't say which service it uses.");
        };
        match f {
            "sign_in" | "sign_up" => {
                let body = json!({ "email": text(0).trim(), "password": text(1), "returnSecureToken": true });
                let Some(j) = self.auth(&c, if f == "sign_in" { "in" } else { "up" }, body) else { return Value::Empty };
                // Supabase may want the email confirmed before anyone comes in.
                self.enter(&c, &j)
            }
            "sign_out" => {
                if !c.firebase {
                    if let Value::Text(token) = self.state_of(TOKEN) {
                        // Leaving works even without internet.
                        let headers = self.headers(&c, Some(&token));
                        let _ = self.talk("post", &c.auth("out"), &vec![("headers".into(), headers)]);
                        self.halt = None;
                    }
                }
                self.forget();
                Value::Empty
            }
            "reset_password" => {
                self.auth(&c, "reset", json!({ "email": text(0).trim(), "requestType": "PASSWORD_RESET" }));
                Value::Empty
            }
            _ => self.rows(&c, f, &text(0), a, named).unwrap_or(Value::Empty),
        }
    }

    fn auth(&mut self, c: &Cloud, what: &str, body: Json) -> Option<Json> {
        let headers = self.headers(c, None);
        let part = if what == "again" && c.firebase { "form" } else { "body" };
        let (status, body) = self.talk("post", &c.auth(what), &vec![("headers".into(), headers), (part.into(), from_json(&body))])?;
        if status < 400 {
            return Some(to_json(&body, false));
        }
        match reason(&to_json(&body, false)) {
            Some(why) => self.deny(why),
            None => self.refused(status, &body),
        };
        None
    }

    fn enter(&mut self, c: &Cloud, j: &Json) -> Value {
        let find = |names: &[&str]| names.iter().find_map(|n| j[*n].as_str()).map(String::from);
        let Some(token) = find(&["idToken", "id_token", "access_token"]) else { return Value::Empty };
        let lasts = ["expiresIn", "expires_in"].iter().find_map(|n| j[*n].as_f64().or_else(|| j[*n].as_str()?.parse().ok()));
        let me = person(&token);
        let refresh = find(&["refreshToken", "refresh_token"]).unwrap_or_default();
        let kept = json!({ "place": c.place, "refresh": refresh, "me": to_json(&me, false) });
        self.keep_state(TOKEN, Value::Text(token));
        self.keep_state(REFRESH, Value::Text(refresh));
        self.keep_state(EXPIRES, Value::Num(now() + lasts.unwrap_or(3600.0)));
        self.keep_state(ME, me.clone());
        self.remember(KEPT, &kept.to_string());
        me
    }

    fn forget(&mut self) {
        for n in [TOKEN, REFRESH, EXPIRES, ME] {
            self.keep_state(n, Value::Empty);
        }
        if self.app.options.cloud.is_some() {
            self.remember(KEPT, "");
        }
    }

    /// The proof of who is signed in, made new when it is about to expire.
    fn token(&mut self, c: &Cloud) -> Option<String> {
        if let (Value::Text(t), Some(end)) = (self.state_of(TOKEN), as_num(&self.state_of(EXPIRES))) {
            if end > now() + 60.0 {
                return Some(t);
            }
        }
        let Value::Text(refresh) = self.state_of(REFRESH) else { return None };
        let j = self.auth(c, "again", json!({ "grant_type": "refresh_token", "refresh_token": refresh }));
        match j {
            Some(j) => {
                self.enter(c, &j);
                stored(&self.state_of(TOKEN)).into()
            }
            None => {
                // Without internet the person stays signed in. Refused by the service, they don't.
                if self.halt.as_ref().is_some_and(|h| h.meant || h.message.starts_with("The service answered 4")) {
                    self.forget();
                    self.halt = Some(Halt { message: "Your sign in expired. Sign in again.".into(), meant: true });
                }
                None
            }
        }
    }

    fn headers(&self, c: &Cloud, token: Option<&str>) -> Value {
        let mut h = Pairs::new();
        if !c.firebase {
            h.push(("apikey".into(), Value::text(c.key.as_str())));
            h.push(("Prefer".into(), Value::text("return=representation")));
        }
        if let Some(t) = token {
            h.push(("Authorization".into(), Value::Text(format!("Bearer {t}"))));
        }
        Value::map(h)
    }

    // ------------------------------------------------------------ data in the service

    fn rows(&mut self, c: &Cloud, f: &str, name: &str, a: Vec<Value>, named: Pairs) -> Option<Value> {
        let fine = |ch: char| ch.is_alphanumeric() || "_-/".contains(ch);
        if name.is_empty() || !name.chars().all(fine) || name.split('/').any(str::is_empty) || (c.firebase && name.split('/').count() % 2 == 0) {
            self.fail(format!("\"{name}\" isn't the name of a table or a collection."));
            return None;
        }
        let token = self.token(c);
        if self.halt.is_some() {
            return None;
        }
        let headers = self.headers(c, token.as_deref());
        let given = |n: &str| named.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone()).unwrap_or(Value::Empty);
        let plain = |s: &mut Self, v: &Value| match to_json(&s.export(v), false) {
            Json::Object(m) => m,
            _ => Map::new(),
        };
        let table = c.table(name);
        let id = if f == "cloud_get" || f == "cloud_change" || f == "cloud_delete" { a.get(1).map(stored).unwrap_or_default() } else { String::new() };
        if id.is_empty() && f != "cloud_list" && f != "cloud_add" {
            self.fail("Say the id of the record.");
            return None;
        }
        let values = match f {
            "cloud_add" => plain(self, &a[1]),
            "cloud_change" => plain(self, &a[2]),
            "cloud_list" => plain(self, &given("filter")),
            _ => Map::new(),
        };
        if f == "cloud_change" && values.is_empty() {
            self.fail("Nothing to save.");
            return None;
        }
        let sort = Some(stored(&given("sort"))).filter(|s| !s.is_empty());
        let down = is_true(&given("down"));
        let limit = as_num(&given("limit")).map(|n| n.max(1.0) as u32);
        let mut send = vec![("headers".to_string(), headers)];
        let (method, url) = if c.firebase {
            match f {
                "cloud_list" => {
                    let (parent, last) = table.rsplit_once('/').unwrap_or((&table, ""));
                    let last = if last.is_empty() { name } else { name.rsplit('/').next().unwrap_or(name) };
                    send.push(("body".into(), from_json(&question(last, &values, sort.as_deref().map(|s| (s, down)), limit))));
                    ("post", format!("{parent}:runQuery"))
                }
                "cloud_add" => ("post", table),
                "cloud_change" => {
                    let mask: String = values.keys().filter(|k| *k != "id").map(|k| format!("&updateMask.fieldPaths={}", net::encode(&path_of(k)))).collect();
                    ("patch", format!("{table}/{}?currentDocument.exists=true{mask}", net::encode(&id)))
                }
                "cloud_delete" => ("remove", format!("{table}/{}", net::encode(&id))),
                _ => ("get", format!("{table}/{}", net::encode(&id))),
            }
        } else {
            let mut query = Pairs::new();
            match f {
                "cloud_list" => {
                    query.push(("select".into(), Value::text("*")));
                    query.extend(values.iter().map(|(k, v)| (k.clone(), Value::Text(compared(v)))));
                    query.extend(sort.map(|s| ("order".into(), Value::Text(format!("{s}.{}", if down { "desc" } else { "asc" })))));
                    query.extend(limit.map(|n| ("limit".into(), Value::Num(n as f64))));
                }
                "cloud_add" => {}
                _ => query.push(("id".into(), Value::Text(format!("eq.{id}")))),
            }
            if !query.is_empty() {
                send.push(("query".into(), Value::map(query)));
            }
            let method = match f {
                "cloud_add" => "post",
                "cloud_change" => "patch",
                "cloud_delete" => "remove",
                _ => "get",
            };
            (method, table)
        };
        if f == "cloud_add" || f == "cloud_change" {
            let body = if c.firebase { json!({ "fields": fields(&values) }) } else { Json::Object(values) };
            send.push(("body".into(), Value::Text(body.to_string())));
            if let Value::Map(h) = &mut send[0].1 {
                std::sync::Arc::make_mut(h).push(("Content-Type".into(), Value::text("application/json")));
            }
        }
        let (status, body) = self.talk(method, &url, &send)?;
        if status == 404 && f == "cloud_get" {
            return Some(Value::Empty);
        }
        if status >= 400 {
            let j = to_json(&body, false);
            let text = j.to_string();
            match text.contains("PERMISSION_DENIED") || text.contains("42501") {
                true => self.deny("The rules of the service don't let this person do this."),
                false => match reason(&j) {
                    Some(why) => self.deny(why),
                    None => self.refused(status, &body),
                },
            };
            return None;
        }
        let j = to_json(&body, false);
        let list: Vec<Json> = match (c.firebase, &j) {
            (true, Json::Array(l)) => l.iter().filter(|x| x["document"].is_object()).map(|x| document(&x["document"])).collect(),
            (true, _) if j["name"].is_string() => vec![document(&j)],
            (false, Json::Array(l)) => l.clone(),
            _ => vec![],
        };
        if f == "cloud_list" {
            return Some(from_json(&Json::Array(list)));
        }
        let missing = list.is_empty() && !c.firebase && f != "cloud_get";
        if missing {
            self.deny("Nothing was changed. This record isn't there, or this person can't change it.");
            return None;
        }
        Some(if f == "cloud_delete" { Value::Empty } else { list.first().map_or(Value::Empty, from_json) })
    }
}

fn now() -> f64 {
    chrono::Utc::now().timestamp() as f64
}

/// Passwords are never kept as they were typed. An empty one means it stays as it is.
pub fn hide_passwords(d: &crate::lang::Data, values: &mut std::collections::BTreeMap<String, String>) -> Result<(), String> {
    for f in d.fields.iter().filter(|f| f.kind == Kind::Password) {
        let Some(v) = values.get(&f.name).cloned() else { continue };
        if v.is_empty() {
            values.remove(&f.name);
        } else if !(v.starts_with("argon2id$") && v.split('$').count() == 6) {
            values.insert(f.name.clone(), crate::vault::hash_password(&v)?);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn firestore_values_go_and_come_back() {
        let j = json!({ "a": "x", "n": 3, "f": 1.5, "b": true, "l": [1, "z"], "m": { "k": null } });
        let packed = json!({ "name": "projects/p/databases/(default)/documents/tasks/k1", "fields": fields(j.as_object().unwrap()) });
        assert_eq!(packed["fields"]["n"], json!({ "integerValue": "3" }));
        let mut back = document(&packed);
        assert_eq!(back["id"], "k1");
        back.as_object_mut().unwrap().remove("id");
        assert_eq!(back, j);
    }

    #[test]
    fn questions_are_written_the_way_each_service_reads() {
        let filter = json!({ "done": false, "stage": ["a", "b"] });
        let q = question("tasks", filter.as_object().unwrap(), Some(("due date", true)), Some(5));
        let q = &q["structuredQuery"];
        assert_eq!(q["where"]["compositeFilter"]["filters"][1]["fieldFilter"]["op"], "IN");
        assert_eq!(q["orderBy"][0], json!({ "field": { "fieldPath": "`due date`" }, "direction": "DESCENDING" }));
        assert_eq!(compared(&json!(false)), "eq.false");
        assert_eq!(compared(&json!(["a", "b,c"])), "in.(\"a\",\"b,c\")");
    }

    #[test]
    fn keys_that_open_everything_are_refused() {
        use base64::Engine;
        let jwt = |role: &str| format!("eyJh.{}.x", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(json!({ "role": role }).to_string()));
        assert!(Cloud::new(false, "https://a.supabase.co/", "sb_secret_x").is_err());
        assert!(Cloud::new(false, "a.supabase.co", &jwt("service_role")).is_err());
        assert_eq!(Cloud::new(false, "a.supabase.co", &jwt("anon")).unwrap().place, "https://a.supabase.co");
        assert_eq!(Cloud::new(false, "http://localhost:54321", "k").unwrap().hosts(), ["localhost:54321"]);
    }
}
