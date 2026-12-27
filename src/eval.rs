//! Calculates `=` values. Data is never rejected: what can't be used is skipped and counted.

use crate::lang::{App, Expr, Kind, Op, Part, Source, View};
use chrono::{Datelike, NaiveDate};
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Empty,
    Num(f64),
    Text(String),
    Bool(bool),
    Date(NaiveDate),
    Days(i64),
}

#[derive(Debug, Clone, Default)]
pub struct Record {
    pub id: i64,
    pub values: BTreeMap<String, String>,
    /// Owner records, by the name of the owner's data.
    pub owners: BTreeMap<String, i64>,
}

pub type Records = HashMap<String, Vec<Record>>;

pub struct Eval<'a> {
    pub app: &'a App,
    pub records: &'a Records,
    pub today: NaiveDate,
    /// How many filled-in values were not numbers in the last sum or average.
    pub skipped: usize,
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

fn as_num(v: &Value) -> Option<f64> {
    match v {
        Value::Num(n) => Some(*n),
        Value::Text(t) => number(t),
        Value::Days(d) => Some(*d as f64),
        _ => None,
    }
}

fn as_date(v: &Value) -> Option<NaiveDate> {
    match v {
        Value::Date(d) => Some(*d),
        Value::Text(t) => NaiveDate::parse_from_str(t.trim(), "%Y-%m-%d").ok(),
        _ => None,
    }
}

fn is_true(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::Num(n) => *n != 0.0,
        Value::Empty => false,
        _ => true,
    }
}

fn compare(a: &Value, b: &Value) -> Option<Ordering> {
    use Value::*;
    match (a, b) {
        (Empty, _) | (_, Empty) => None,
        (Date(_), _) | (_, Date(_)) => Some(as_date(a)?.cmp(&as_date(b)?)),
        (Num(_) | Days(_), _) | (_, Num(_) | Days(_)) => as_num(a)?.partial_cmp(&as_num(b)?),
        (Bool(x), Bool(y)) => Some(x.cmp(y)),
        (Text(x), Text(y)) => match (as_date(a), as_date(b), number(x), number(y)) {
            (Some(x), Some(y), _, _) => Some(x.cmp(&y)),
            (_, _, Some(x), Some(y)) => x.partial_cmp(&y),
            _ => Some(x.cmp(y)),
        },
        _ => None,
    }
}

/// A complete order for lists, even when the values are of different kinds.
fn order(a: &Value, b: &Value) -> Ordering {
    fn rank(v: &Value) -> (u8, f64, String) {
        match v {
            Value::Text(t) => match (as_date(v), number(t)) {
                (Some(d), _) => (1, d.num_days_from_ce() as f64, String::new()),
                (_, Some(n)) => (0, n, String::new()),
                _ => (2, 0.0, t.to_lowercase()),
            },
            Value::Date(d) => (1, d.num_days_from_ce() as f64, String::new()),
            Value::Bool(b) => (0, *b as u8 as f64, String::new()),
            v => (0, as_num(v).unwrap_or(0.0), String::new()),
        }
    }
    let (a, b) = (rank(a), rank(b));
    a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2))
}

fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Text(x), Value::Text(y)) => x == y,
        (Value::Bool(b), Value::Text(t)) | (Value::Text(t), Value::Bool(b)) => t == if *b { "yes" } else { "no" },
        (Value::Empty, Value::Text(t)) | (Value::Text(t), Value::Empty) => t.is_empty(),
        (Value::Empty, Value::Empty) => true,
        _ => compare(a, b) == Some(Ordering::Equal),
    }
}

fn add_days(date: NaiveDate, days: i64) -> Value {
    chrono::Duration::try_days(days)
        .and_then(|d| date.checked_add_signed(d))
        .map_or(Value::Empty, Value::Date)
}

fn arithmetic(op: Op, a: &Value, b: &Value) -> Value {
    if let Value::Days(d) = b {
        if let Some(date) = as_date(a) {
            return add_days(date, if op == Op::Sub { -d } else { *d });
        }
    }
    if op == Op::Sub {
        if let (Some(x), Some(y)) = (as_date(a), as_date(b)) {
            return Value::Days((x - y).num_days());
        }
    }
    // Nothing filled in adds nothing, as in "price - discount".
    let (x, y) = match (as_num(a), as_num(b)) {
        (Some(x), Some(y)) => (x, y),
        (Some(x), None) if *b == Value::Empty && matches!(op, Op::Add | Op::Sub) => (x, 0.0),
        (None, Some(y)) if *a == Value::Empty && matches!(op, Op::Add | Op::Sub) => (0.0, y),
        _ => return Value::Empty,
    };
    let n = match op {
        Op::Add => x + y,
        Op::Sub => x - y,
        Op::Mul => x * y,
        _ => x / y,
    };
    if n.is_finite() { Value::Num(n) } else { Value::Empty }
}

impl<'a> Eval<'a> {
    pub fn new(app: &'a App, records: &'a Records) -> Eval<'a> {
        Eval { app, records, today: chrono::Local::now().date_naive(), skipped: 0 }
    }

    /// `here` is the data name and record the calculation is about, if any.
    pub fn eval(&mut self, e: &Expr, here: Option<(&str, &Record)>) -> Value {
        match e {
            Expr::Num(n) => Value::Num(*n),
            Expr::Text(t) => Value::Text(t.clone()),
            Expr::Today => Value::Date(self.today),
            Expr::Days(inner) => as_num(&self.eval(inner, here)).map_or(Value::Empty, |n| Value::Days(n as i64)),
            Expr::Field(name) if self.is_check(name, here) => {
                Value::Bool(here.is_some_and(|(_, r)| r.values.get(name).is_some_and(|v| v == "yes")))
            }
            Expr::Field(name) => match here.and_then(|(_, r)| r.values.get(name)) {
                Some(t) if !t.trim().is_empty() => Value::Text(t.clone()),
                _ => Value::Empty,
            },
            Expr::Calc(name) => {
                let app = self.app;
                match here.and_then(|(d, _)| app.data(d)).and_then(|d| d.calc(name)) {
                    Some(c) => self.eval(&c.expr, here),
                    None => Value::Empty,
                }
            }
            Expr::Total(name) => {
                let app = self.app;
                match app.totals.iter().find(|t| t.name == *name) {
                    Some(t) => self.eval(&t.expr, None),
                    None => Value::Empty,
                }
            }
            Expr::Part(part, inner) => match (as_date(&self.eval(inner, here)), part) {
                (Some(d), Part::Month) => Value::Text(d.format("%Y-%m").to_string()),
                (Some(d), Part::Year) => Value::Text(d.year().to_string()),
                (None, _) => Value::Empty,
            },
            Expr::Not(inner) => Value::Bool(!is_true(&self.eval(inner, here))),
            Expr::In(left, items) => {
                let left = self.eval(left, here);
                Value::Bool(items.iter().any(|i| equal(&left, &self.eval(i, here))))
            }
            Expr::Bin(Op::And, a, b) => Value::Bool(is_true(&self.eval(a, here)) && is_true(&self.eval(b, here))),
            Expr::Bin(Op::Or, a, b) => Value::Bool(is_true(&self.eval(a, here)) || is_true(&self.eval(b, here))),
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.eval(a, here), self.eval(b, here));
                match op {
                    Op::Eq => Value::Bool(equal(&a, &b)),
                    Op::Ne => Value::Bool(!equal(&a, &b)),
                    Op::Lt => Value::Bool(compare(&a, &b) == Some(Ordering::Less)),
                    Op::Gt => Value::Bool(compare(&a, &b) == Some(Ordering::Greater)),
                    Op::Le => Value::Bool(matches!(compare(&a, &b), Some(Ordering::Less | Ordering::Equal))),
                    Op::Ge => Value::Bool(matches!(compare(&a, &b), Some(Ordering::Greater | Ordering::Equal))),
                    _ => arithmetic(*op, &a, &b),
                }
            }
            Expr::Agg { func, source, item, cond } => {
                let records = self.records;
                let (Source::All(data) | Source::Linked(data)) = source;
                let mut values = Vec::new();
                for r in records.get(data).into_iter().flatten() {
                    if let Source::Linked(_) = source {
                        let mine = here.is_some_and(|(d, owner)| r.owners.get(d) == Some(&owner.id));
                        if !mine {
                            continue;
                        }
                    }
                    let there = Some((data.as_str(), r));
                    if cond.as_ref().is_some_and(|c| !is_true(&self.eval(c, there))) {
                        continue;
                    }
                    let v = item.as_ref().map_or(Value::Bool(true), |i| self.eval(i, there));
                    if v != Value::Empty {
                        values.push(v);
                    }
                }
                self.aggregate(func, values)
            }
        }
    }

    fn is_check(&self, name: &str, here: Option<(&str, &Record)>) -> bool {
        here.and_then(|(d, _)| self.app.data(d)?.field(name)).is_some_and(|f| f.kind == Kind::Check)
    }

    fn named(&mut self, name: &str, data: &str, r: &Record) -> Value {
        let is_field = self.app.data(data).is_some_and(|d| d.field(name).is_some());
        let e = if is_field { Expr::Field(name.into()) } else { Expr::Calc(name.into()) };
        self.eval(&e, Some((data, r)))
    }

    /// The records a part of a screen shows, in order.
    pub fn view(&mut self, v: &View) -> Vec<i64> {
        let records = self.records;
        let mut found: Vec<(Value, i64)> = Vec::new();
        for r in records.get(&v.data).into_iter().flatten() {
            if v.cond.as_ref().is_some_and(|c| !is_true(&self.eval(c, Some((&v.data, r))))) {
                continue;
            }
            let key = v.sort.as_ref().map_or(Value::Empty, |(by, _)| self.named(by, &v.data, r));
            found.push((key, r.id));
        }
        if let Some((_, down)) = v.sort {
            found.sort_by(|(a, _), (b, _)| match (a, b) {
                // What is empty goes to the end either way.
                (Value::Empty, Value::Empty) => Ordering::Equal,
                (Value::Empty, _) => Ordering::Greater,
                (_, Value::Empty) => Ordering::Less,
                _ => {
                    let o = order(a, b);
                    if down { o.reverse() } else { o }
                }
            });
        }
        found.into_iter().map(|(_, id)| id).collect()
    }

    /// One value for each group, in the order the groups first appear.
    pub fn chart(&mut self, value: &Expr, by: &Expr) -> Vec<(String, Option<f64>)> {
        let Expr::Agg { func, source: Source::All(data), item, cond } = value else { return vec![] };
        let records = self.records;
        let mut groups: Vec<(String, Vec<Value>)> = Vec::new();
        for r in records.get(data).into_iter().flatten() {
            let here = Some((data.as_str(), r));
            if cond.as_ref().is_some_and(|c| !is_true(&self.eval(c, here))) {
                continue;
            }
            let v = item.as_ref().map_or(Value::Bool(true), |i| self.eval(i, here));
            if v == Value::Empty {
                continue;
            }
            let key = match self.eval(by, here) {
                Value::Empty => String::new(),
                Value::Text(t) => t,
                Value::Num(n) => n.to_string(),
                Value::Days(n) => n.to_string(),
                Value::Date(d) => d.to_string(),
                Value::Bool(b) => if b { "yes" } else { "no" }.into(),
            };
            match groups.iter_mut().find(|(k, _)| *k == key) {
                Some((_, list)) => list.push(v),
                None => groups.push((key, vec![v])),
            }
        }
        groups.into_iter().map(|(k, list)| (k, as_num(&self.aggregate(func, list)))).collect()
    }

    fn aggregate(&mut self, func: &str, values: Vec<Value>) -> Value {
        match func {
            "count" => Value::Num(values.len() as f64),
            "sum" | "average" => {
                let nums: Vec<f64> = values.iter().filter_map(as_num).collect();
                self.skipped += values.len() - nums.len();
                let sum = nums.iter().fold(0.0, |a, b| a + b); // an empty `sum()` would give -0
                match (func, nums.len()) {
                    ("sum", _) => Value::Num(sum),
                    (_, 0) => Value::Empty,
                    (_, n) => Value::Num(sum / n as f64),
                }
            }
            // The first and last of a list are its smallest and greatest values.
            _ => {
                let keep = if matches!(func, "max" | "last") { Ordering::Greater } else { Ordering::Less };
                values
                    .into_iter()
                    .reduce(|best, v| if compare(&v, &best) == Some(keep) { v } else { best })
                    .unwrap_or(Value::Empty)
            }
        }
    }
}
