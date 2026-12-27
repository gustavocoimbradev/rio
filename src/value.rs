//! The values an app works with, and how they become text, numbers, dates and JSON.

use chrono::{Datelike, NaiveDate, NaiveDateTime};
use serde_json::{json, Value as Json};
use std::cmp::Ordering;
use std::sync::atomic::{AtomicU8, Ordering as Sync};
use std::sync::Arc;

pub type Pairs = Vec<(String, Value)>;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Empty,
    Num(f64),
    Text(String),
    /// Text that must not be shown or saved, like the key of a service.
    Secret(String),
    Bool(bool),
    Date(NaiveDate),
    Time(NaiveDateTime),
    Days(i64),
    List(Arc<Vec<Value>>),
    Map(Arc<Pairs>),
    /// One record: the name of its data and its number.
    Rec(String, i64),
}

pub const FILE: &str = "nyx-file:";

impl Value {
    pub fn text(t: impl Into<String>) -> Value {
        Value::Text(t.into())
    }
    pub fn list(items: Vec<Value>) -> Value {
        Value::List(Arc::new(items))
    }
    pub fn map(items: Pairs) -> Value {
        Value::Map(Arc::new(items))
    }
    pub fn items(&self) -> &[Value] {
        match self {
            Value::List(l) => l,
            Value::Empty => &[],
            one => std::slice::from_ref(one),
        }
    }
    pub fn key(&self, name: &str) -> Option<&Value> {
        match self {
            Value::Map(m) => m.iter().find(|(k, _)| k == name).map(|(_, v)| v),
            _ => None,
        }
    }
}

/// How the person's country writes numbers and dates: 0 for 1,234.5 and month first.
static STYLE: AtomicU8 = AtomicU8::new(0);

pub fn set_language(tag: &str) {
    let tag = tag.to_lowercase();
    let comma = ["pt", "es", "fr", "de", "it", "nl", "ru", "pl", "tr", "sv", "da", "nb", "fi", "cs", "id", "vi"];
    let style = match tag.split('-').next().unwrap_or("") {
        "es" if tag.ends_with("-mx") => 1,
        l if comma.contains(&l) => 2,
        "en" if tag != "en" && !tag.ends_with("-us") => 1,
        _ => 0,
    };
    STYLE.store(style, Sync::Relaxed);
}

/// Reads numbers the way people type them: "1500", "1.500,50", "1,500.50", "R$ 1.500".
pub fn number(text: &str) -> Option<f64> {
    let t: String = text.trim().chars().filter(|c| !c.is_whitespace()).collect();
    let t = ["R$", "US$", "$", "€", "£"].iter().find_map(|p| t.strip_prefix(p)).unwrap_or(&t);
    let (sign, t) = match t.strip_prefix('-') {
        Some(rest) => (-1.0, rest),
        None => (1.0, t),
    };
    if !t.starts_with(|c: char| c.is_ascii_digit())
        || !t.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',')
    {
        return None;
    }
    let decimal = match (t.rfind('.'), t.rfind(',')) {
        (Some(dot), Some(comma)) => Some(if dot > comma { '.' } else { ',' }),
        (None, None) => None,
        (dot, _) => {
            let sep = if dot.is_some() { '.' } else { ',' };
            let groups: Vec<&str> = t.split(sep).collect();
            let thousands = groups[0] != "0" && groups[0].len() <= 3 && groups[1..].iter().all(|g| g.len() == 3);
            if thousands { None } else { Some(sep) }
        }
    };
    let clean: String = t
        .chars()
        .filter(|c| c.is_ascii_digit() || Some(*c) == decimal)
        .map(|c| if c.is_ascii_digit() { c } else { '.' })
        .collect();
    clean.parse::<f64>().ok().map(|n| n * sign)
}

pub fn as_num(v: &Value) -> Option<f64> {
    match v {
        Value::Num(n) => Some(*n),
        Value::Text(t) => number(t),
        Value::Days(d) => Some(*d as f64),
        Value::Rec(_, id) => Some(*id as f64),
        _ => None,
    }
}

pub fn as_time(v: &Value) -> Option<NaiveDateTime> {
    match v {
        Value::Time(t) => Some(*t),
        Value::Date(d) => d.and_hms_opt(0, 0, 0),
        Value::Text(t) => {
            let t = t.trim();
            let local = |d: chrono::DateTime<chrono::FixedOffset>| d.with_timezone(&chrono::Local).naive_local();
            // Some services write the zone without a colon, as in +0000.
            let zoned = chrono::DateTime::parse_from_rfc3339(t).or_else(|_| chrono::DateTime::parse_from_str(t, "%Y-%m-%dT%H:%M:%S%.f%z"));
            zoned.ok().map(local).or_else(|| {
                ["%Y-%m-%d %H:%M", "%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M", "%Y-%m-%dT%H:%M:%S%.f"]
                    .iter()
                    .find_map(|f| NaiveDateTime::parse_from_str(t, f).ok())
                    .or_else(|| NaiveDate::parse_from_str(t, "%Y-%m-%d").ok()?.and_hms_opt(0, 0, 0))
            })
        }
        _ => None,
    }
}

pub fn as_date(v: &Value) -> Option<NaiveDate> {
    match v {
        Value::Date(d) => Some(*d),
        // Most texts aren't dates, and this is asked about all of them.
        Value::Text(t) if !t.trim_start().starts_with(|c: char| c.is_ascii_digit()) => None,
        v => as_time(v).map(|t| t.date()),
    }
}

pub fn is_true(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::Num(n) => *n != 0.0,
        Value::Text(t) | Value::Secret(t) => !t.is_empty(),
        Value::List(l) => !l.is_empty(),
        Value::Map(m) => !m.is_empty(),
        Value::Empty => false,
        _ => true,
    }
}

pub fn compare(a: &Value, b: &Value) -> Option<Ordering> {
    use Value::*;
    match (a, b) {
        (Empty, _) | (_, Empty) => None,
        (Time(_), _) | (_, Time(_)) => Some(as_time(a)?.cmp(&as_time(b)?)),
        (Date(_), _) | (_, Date(_)) => Some(as_date(a)?.cmp(&as_date(b)?)),
        (Num(_) | Days(_), _) | (_, Num(_) | Days(_)) => as_num(a)?.partial_cmp(&as_num(b)?),
        (Bool(x), Bool(y)) => Some(x.cmp(y)),
        (Text(x), Text(y)) => match (as_date(a), as_date(b), number(x), number(y)) {
            (Some(_), Some(_), _, _) => Some(as_time(a)?.cmp(&as_time(b)?)),
            (_, _, Some(x), Some(y)) => x.partial_cmp(&y),
            _ => Some(x.cmp(y)),
        },
        _ => None,
    }
}

/// A complete order for lists, even when the values are of different kinds.
pub fn order(a: &Value, b: &Value) -> Ordering {
    fn rank(v: &Value) -> (u8, f64, String) {
        let time = |t: NaiveDateTime| (1, t.and_utc().timestamp() as f64, String::new());
        match v {
            Value::Text(t) => match (as_date(v).and_then(|_| as_time(v)), number(t)) {
                (Some(d), _) => time(d),
                (_, Some(n)) => (0, n, String::new()),
                _ => (2, 0.0, t.to_lowercase()),
            },
            Value::Date(_) | Value::Time(_) => as_time(v).map_or((3, 0.0, String::new()), time),
            Value::Bool(b) => (0, *b as u8 as f64, String::new()),
            v => (0, as_num(v).unwrap_or(0.0), String::new()),
        }
    }
    // What is empty goes first here. Lists on the screen put it last.
    match (a, b) {
        (Value::Empty, Value::Empty) => return Ordering::Equal,
        (Value::Empty, _) => return Ordering::Less,
        (_, Value::Empty) => return Ordering::Greater,
        _ => {}
    }
    let (a, b) = (rank(a), rank(b));
    a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2))
}

/// Takes the same time whatever the difference, so a secret can't be guessed bit by bit.
pub fn same_secret(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

pub fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Secret(x), Value::Secret(y) | Value::Text(y)) | (Value::Text(y), Value::Secret(x)) => {
            same_secret(x.as_bytes(), y.as_bytes())
        }
        (Value::Text(x), Value::Text(y)) => x == y,
        (Value::Bool(b), Value::Text(t)) | (Value::Text(t), Value::Bool(b)) => t == if *b { "yes" } else { "no" },
        (Value::Empty, Value::Text(t)) | (Value::Text(t), Value::Empty) => t.is_empty(),
        (Value::Rec(d, x), Value::Rec(e, y)) => d == e && x == y,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::List(x), Value::List(y)) => x.len() == y.len() && x.iter().zip(y.iter()).all(|(x, y)| equal(x, y)),
        (Value::Map(x), Value::Map(y)) => x == y,
        (Value::Empty, Value::Empty) => true,
        _ => compare(a, b) == Some(Ordering::Equal),
    }
}

/// A number without the noise of binary fractions.
pub fn plain(n: f64) -> String {
    if n == n.trunc() {
        return format!("{}", if n == 0.0 { 0.0 } else { n });
    }
    format!("{n:.10}").trim_end_matches('0').trim_end_matches('.').to_string()
}

/// A number as the person's country writes it.
pub fn pretty(n: f64, decimals: usize) -> String {
    let text = format!("{:.decimals$}", n.abs());
    let (whole, rest) = text.split_once('.').unwrap_or((&text, ""));
    let (thousand, point) = if STYLE.load(Sync::Relaxed) == 2 { ('.', ',') } else { (',', '.') };
    let mut out = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(thousand);
        }
        out.push(c);
    }
    if !rest.is_empty() {
        out.push(point);
        out.push_str(rest);
    }
    let zero = text.chars().all(|c| c == '0' || c == '.');
    if n < 0.0 && !zero { format!("-{out}") } else { out }
}

pub fn money(n: f64, currency: Option<&str>) -> String {
    let (sign, decimals) = match currency {
        Some("BRL") => ("R$ ", 2),
        Some("USD") => ("$", 2),
        Some("EUR") => ("€", 2),
        Some("GBP") => ("£", 2),
        Some("JPY") => ("¥", 0),
        Some(c) => return format!("{c} {}", pretty(n, 2)),
        None => ("", 2),
    };
    let text = pretty(n.abs(), decimals);
    if n < 0.0 { format!("-{sign}{text}") } else { format!("{sign}{text}") }
}

fn pretty_date(d: NaiveDate) -> String {
    match STYLE.load(Sync::Relaxed) {
        0 => format!("{}/{}/{}", d.month(), d.day(), d.year()),
        _ => format!("{:02}/{:02}/{}", d.day(), d.month(), d.year()),
    }
}

/// Text for people to read.
pub fn say(v: &Value) -> String {
    match v {
        Value::Num(n) => {
            // Small whole numbers stay as they are: they may be years or codes.
            match n.abs() < 10_000.0 && *n == n.trunc() {
                true => plain(*n),
                false => pretty(*n, if *n == n.trunc() { 0 } else { 2 }),
            }
        }
        Value::Bool(b) => if *b { "Yes" } else { "No" }.into(),
        Value::Date(d) => pretty_date(*d),
        Value::Time(t) => format!("{} {}", pretty_date(t.date()), t.format("%H:%M")),
        Value::Text(t) if t.len() == 10 => as_date(v).map_or_else(|| t.clone(), pretty_date),
        Value::List(l) => l.iter().map(say).collect::<Vec<_>>().join(", "),
        v => stored(v),
    }
}

/// Text to be saved or joined to another text. It reads back as the same value.
pub fn stored(v: &Value) -> String {
    match v {
        Value::Empty => String::new(),
        Value::Num(n) => plain(*n),
        Value::Text(t) => t.clone(),
        Value::Secret(_) => "••••••".into(),
        Value::Bool(b) => if *b { "yes" } else { "no" }.into(),
        Value::Date(d) => d.to_string(),
        Value::Time(t) => t.format("%Y-%m-%d %H:%M").to_string(),
        Value::Days(d) => d.to_string(),
        Value::Rec(_, id) => id.to_string(),
        v => to_json(v, false).to_string(),
    }
}

/// `open` lets secrets through, which only a request to a service may do.
pub fn to_json(v: &Value, open: bool) -> Json {
    match v {
        Value::Empty => Json::Null,
        Value::Num(n) if *n == n.trunc() && n.abs() < 9e15 => json!(*n as i64),
        Value::Num(n) => json!(n),
        Value::Bool(b) => json!(b),
        Value::Days(d) => json!(d),
        Value::Secret(s) if open => json!(s),
        Value::Rec(_, id) => json!(id),
        Value::List(l) => l.iter().map(|v| to_json(v, open)).collect(),
        Value::Map(m) => Json::Object(m.iter().map(|(k, v)| (k.clone(), to_json(v, open))).collect()),
        v => json!(stored(v)),
    }
}

pub fn from_json(j: &Json) -> Value {
    match j {
        Json::Null => Value::Empty,
        Json::Bool(b) => Value::Bool(*b),
        Json::Number(n) => {
            // Long ids don't fit in a number without losing digits.
            let exact = n.as_i64().is_none_or(|i| i.unsigned_abs() <= 1 << 53);
            n.as_f64().filter(|_| exact).map_or_else(|| Value::text(n.to_string()), Value::Num)
        }
        Json::String(s) => Value::text(s.as_str()),
        Json::Array(a) => Value::list(a.iter().map(from_json).collect()),
        Json::Object(o) => Value::map(o.iter().map(|(k, v)| (k.clone(), from_json(v))).collect()),
    }
}
