//! Runs an app: calculates its values and carries out its actions.
//!
//! Data is never rejected: what can't be used in a calculation is skipped and counted.
//! A problem inside an action stops it, and `try` can handle it.

use crate::lang::{App, Do, Expr, Kind, Op, Part, Stmt, View};
use crate::net;
use crate::value::*;
use chrono::{Datelike, NaiveDate};
use serde_json::{json, Value as Json};
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Record {
    pub id: i64,
    pub values: BTreeMap<String, String>,
    /// Owner records, by the name of the owner's data.
    pub owners: BTreeMap<String, i64>,
}

/// Records by the name of their data, each list in the order of its ids.
pub type Records = HashMap<String, Vec<Record>>;

pub struct Kept {
    pub name: String,
    pub kind: String,
    pub bytes: Vec<u8>,
}

/// What an app can reach outside its own calculations.
pub trait Host {
    fn records(&self) -> Arc<Records>;
    fn save(&self, data: &str, id: Option<i64>, values: &BTreeMap<String, String>, owner: Option<(&str, i64)>) -> Result<i64, String>;
    fn delete(&self, data: &str, id: i64) -> Result<(), String>;
    fn state(&self, name: &str) -> Value;
    fn set_state(&self, name: &str, value: Value);
    fn secret(&self, name: &str) -> Option<String>;
    /// Keeps something encrypted for the next time. Empty forgets it.
    fn remember(&self, name: &str, value: &str) -> Result<(), String>;
    fn file(&self, id: &str) -> Option<Kept>;
    fn keep(&self, file: Kept) -> Result<String, String>;
    /// Whether the person let this app talk to the internet.
    fn online(&self) -> Result<(), String>;
    fn log(&self, text: String);
    /// Reads the records again, when they live in a service.
    fn refresh(&self) -> Result<(), String>;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Halt {
    pub message: String,
    /// The app itself said so, with `stop`.
    pub meant: bool,
}

#[derive(Debug, Clone)]
pub struct Reply {
    pub status: u16,
    pub value: Value,
    pub headers: Pairs,
}

enum Flow {
    Next,
    Break,
    Continue,
    Return(Value),
}

/// The app is only being tried, so nothing waits.
pub static QUICK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

const DEPTH: usize = 200;
const STEPS: u64 = 30_000_000;

type Links = HashMap<(String, String), HashMap<i64, Vec<i64>>>;

pub struct Run<'a> {
    pub app: &'a App,
    host: Option<&'a dyn Host>,
    pub records: Arc<Records>,
    pub today: NaiveDate,
    /// The records and values being looked at, the closest one last.
    around: Vec<Value>,
    pub locals: Pairs,
    depth: usize,
    steps: u64,
    pub halt: Option<Halt>,
    pub reply: Option<Reply>,
    /// What the page has to do after an action.
    pub effects: Vec<Json>,
    /// How many filled-in values were not numbers in the last sum or average.
    pub skipped: usize,
    links: Links,
    /// Texts are being made for the screen.
    pub pretty: bool,
    /// The app itself is working, not a person, so the `allow` lines don't apply.
    pub free: bool,
}

pub fn row<'r>(records: &'r Records, data: &str, id: i64) -> Option<&'r Record> {
    let list = records.get(data)?;
    list.binary_search_by_key(&id, |r| r.id).ok().map(|i| &list[i])
}

impl<'a> Run<'a> {
    pub fn new(app: &'a App, records: Arc<Records>, host: Option<&'a dyn Host>) -> Run<'a> {
        Run {
            app,
            host,
            records,
            today: chrono::Local::now().date_naive(),
            around: vec![],
            locals: vec![],
            depth: 0,
            steps: 0,
            halt: None,
            reply: None,
            effects: vec![],
            skipped: 0,
            links: Links::new(),
            pretty: false,
            free: false,
        }
    }

    pub fn fail(&mut self, message: impl Into<String>) -> Value {
        if self.halt.is_none() {
            self.halt = Some(Halt { message: message.into(), meant: false });
        }
        Value::Empty
    }

    fn step(&mut self) -> bool {
        self.steps += 1;
        if self.steps > STEPS {
            self.fail("This was taking too long, so it was stopped. Look for a loop that never ends.");
        }
        self.halt.is_none()
    }

    fn host(&mut self) -> Option<&'a dyn Host> {
        if self.host.is_none() {
            self.fail("This can't be done here.");
        }
        self.host
    }

    /// Calculates something about one value alone.
    pub fn about(&mut self, value: Value, e: &Expr) -> Value {
        self.around.push(value);
        let out = self.eval(e);
        self.around.pop();
        out
    }

    pub fn state_of(&self, name: &str) -> Value {
        self.host.map_or(Value::Empty, |h| h.state(name))
    }
    pub fn keep_state(&self, name: &str, value: Value) {
        if let Some(h) = self.host {
            h.set_state(name, value);
        }
    }
    pub fn remember(&mut self, name: &str, value: &str) {
        if let Some(Err(e)) = self.host.map(|h| h.remember(name, value)) {
            self.fail(e);
        }
    }
    pub fn exists(&self, data: &str, id: i64) -> bool {
        row(&self.records, data, id).is_some()
    }
    /// Goes on with the records of who just came in.
    pub fn bring_records(&mut self) {
        let Some(h) = self.host.filter(|_| self.halt.is_none()) else { return };
        match h.refresh() {
            Ok(()) => {
                self.records = h.records();
                self.links.clear();
            }
            Err(e) => drop(self.fail(e)),
        }
    }
    /// Goes on with other records.
    pub fn see(&mut self, records: Records) {
        self.records = Arc::new(records);
        self.links.clear();
    }

    /// Calculates with only `around` in sight.
    pub fn alone(&mut self, around: Vec<Value>, e: &Expr) -> Value {
        if self.depth >= DEPTH {
            return self.fail("This calls itself too many times.");
        }
        self.depth += 1;
        let before = std::mem::replace(&mut self.around, around);
        let out = self.eval(e);
        self.around = before;
        self.depth -= 1;
        out
    }

    pub fn eval(&mut self, e: &Expr) -> Value {
        if !self.step() {
            return Value::Empty;
        }
        match e {
            Expr::Num(n) => Value::Num(*n),
            Expr::Text(t) => Value::Text(t.clone()),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::Empty => Value::Empty,
            Expr::Today => Value::Date(self.today),
            Expr::Now => Value::Time(chrono::Local::now().naive_local()),
            Expr::Days(e) => as_num(&self.eval(e)).map_or(Value::Empty, |n| Value::Days(n as i64)),
            Expr::This => self.around.last().cloned().unwrap_or(Value::Empty),
            Expr::Field(_, n) | Expr::Calc(_, n) => match self.around.last().cloned() {
                Some(v) => self.member(&v, n),
                None => Value::Empty,
            },
            Expr::Up(levels, e) => {
                let keep = self.around.len().saturating_sub(*levels);
                let hidden = self.around.split_off(keep);
                let out = self.eval(e);
                self.around.extend(hidden);
                out
            }
            Expr::Loose(n, other) => {
                let near = self.around.iter().rev().find(|v| match v {
                    Value::Map(_) => v.key(n).is_some(),
                    Value::Rec(d, _) => self.app.data(d).is_some_and(|d| d.field(n).is_some() || d.calc(n).is_some()),
                    _ => false,
                });
                match (near.cloned(), other) {
                    (Some(v), _) => self.member(&v, n),
                    (None, Some(e)) => self.eval(e),
                    (None, None) => Value::Empty,
                }
            }
            Expr::Total(n) => {
                let app = self.app;
                match app.totals.iter().find(|t| t.name == *n) {
                    Some(t) => self.alone(vec![], &t.expr),
                    None => Value::Empty,
                }
            }
            Expr::Local(n) => self.locals.iter().rev().find(|(k, _)| k == n).map_or(Value::Empty, |(_, v)| v.clone()),
            Expr::State(n) => self.state_of(n),
            Expr::Secret(n) => match self.host().and_then(|h| h.secret(n)) {
                Some(s) => Value::Secret(s),
                None => {
                    self.effects.push(json!({ "do": "keys" }));
                    self.fail(format!("Fill in \"{}\" first, in File, Keys for services.", crate::lang::label(n)))
                }
            },
            Expr::Records(d) => {
                let ids = self.records.get(d).into_iter().flatten().map(|r| Value::Rec(d.clone(), r.id));
                Value::list(ids.collect())
            }
            Expr::Get(of, n, _) => {
                let v = self.eval(of);
                self.member(&v, n)
            }
            Expr::At(of, at) => {
                let (of, at) = (self.eval(of), self.eval(at));
                match (&of, &at) {
                    (Value::List(l), at) => as_num(at).and_then(|i| l.get(index(i, l.len())?)).cloned().unwrap_or(Value::Empty),
                    (Value::Text(t), at) => {
                        let c: Vec<char> = t.chars().collect();
                        as_num(at).and_then(|i| c.get(index(i, c.len())?)).map_or(Value::Empty, |c| Value::text(*c))
                    }
                    (v, at) => self.member(v, &stored(at)),
                }
            }
            Expr::List(items) => Value::list(items.iter().map(|i| self.eval(i)).collect()),
            Expr::Map(items) => Value::map(items.iter().map(|(k, e)| (k.clone(), self.eval(e))).collect()),
            Expr::Not(e) => Value::Bool(!is_true(&self.eval(e))),
            Expr::Neg(e) => match self.eval(e) {
                Value::Days(d) => Value::Days(-d),
                v => as_num(&v).map_or(Value::Empty, |n| Value::Num(-n)),
            },
            Expr::Part(part, e) => match (as_date(&self.eval(e)), part) {
                (Some(d), Part::Month) => Value::Text(d.format("%Y-%m").to_string()),
                (Some(d), Part::Year) => Value::Text(d.year().to_string()),
                (None, _) => Value::Empty,
            },
            Expr::In(left, items) => {
                let left = self.eval(left);
                Value::Bool(items.iter().any(|i| {
                    let i = self.eval(i);
                    self.same(&left, &i)
                }))
            }
            Expr::Within(a, b) => {
                let (a, b) = (self.eval(a), self.eval(b));
                Value::Bool(match &b {
                    Value::Text(t) => t.to_lowercase().contains(&stored(&a).to_lowercase()),
                    Value::Map(_) => b.key(&stored(&a)).is_some(),
                    b => b.items().iter().any(|i| self.same(&a, i)),
                })
            }
            Expr::If(c, a, b) => {
                let c = self.eval(c);
                self.eval(if is_true(&c) { a } else { b })
            }
            Expr::Bin(Op::And, a, b) => Value::Bool(is_true(&self.eval(a)) && is_true(&self.eval(b))),
            Expr::Bin(Op::Or, a, b) => Value::Bool(is_true(&self.eval(a)) || is_true(&self.eval(b))),
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.eval(a), self.eval(b));
                match op {
                    Op::Eq => Value::Bool(self.same(&a, &b)),
                    Op::Ne => Value::Bool(!self.same(&a, &b)),
                    Op::Lt => Value::Bool(compare(&a, &b) == Some(Ordering::Less)),
                    Op::Gt => Value::Bool(compare(&a, &b) == Some(Ordering::Greater)),
                    Op::Le => Value::Bool(matches!(compare(&a, &b), Some(Ordering::Less | Ordering::Equal))),
                    Op::Ge => Value::Bool(matches!(compare(&a, &b), Some(Ordering::Greater | Ordering::Equal))),
                    _ => self.arithmetic(*op, a, b),
                }
            }
            Expr::Query { list, cond, sort, limit } => {
                let mut items = self.eval(list).items().to_vec();
                if let Some(c) = cond {
                    items.retain(|i| is_true(&self.about(i.clone(), c)));
                }
                if let Some((by, down)) = sort {
                    let keys = items.into_iter().map(|i| (self.about(i.clone(), by), i));
                    items = sorted(keys.collect(), *down);
                }
                if let Some(l) = limit {
                    let most = as_num(&self.eval(l)).unwrap_or(0.0).max(0.0) as usize;
                    items.truncate(most);
                }
                Value::list(items)
            }
            Expr::Agg { func, source, item, cond } => {
                let mut values = Vec::new();
                for v in self.eval(source).items() {
                    if cond.as_ref().is_some_and(|c| !is_true(&self.about(v.clone(), c))) {
                        continue;
                    }
                    match item.as_ref().map_or_else(|| v.clone(), |i| self.about(v.clone(), i)) {
                        Value::Empty => {}
                        // `count(order.lines)` of one order, when only running tells what it is.
                        Value::List(l) if item.is_some() => values.extend(l.iter().filter(|v| **v != Value::Empty).cloned()),
                        v => values.push(v),
                    }
                }
                self.aggregate(func, values)
            }
            Expr::Own(i, args) => {
                let args = args.iter().map(|a| self.eval(a)).collect();
                self.own(*i, args)
            }
            Expr::Add(data, values) => {
                let values: Vec<(String, Value)> = values.iter().map(|(n, e)| (n.clone(), self.eval(e))).collect();
                self.add(data, values)
            }
            Expr::Call(f, args, named) => {
                let args: Vec<Value> = args.iter().map(|a| self.eval(a)).collect();
                let named: Pairs = named.iter().map(|(n, e)| (n.clone(), self.eval(e))).collect();
                if self.halt.is_some() {
                    return Value::Empty;
                }
                self.builtin(f, args, named)
            }
        }
    }

    /// Runs one of the app's own functions or actions.
    pub fn own(&mut self, i: usize, args: Vec<Value>) -> Value {
        let app = self.app;
        let f = &app.funcs[i];
        if self.depth >= DEPTH {
            return self.fail(format!("\"{}\" calls itself too many times.", f.name));
        }
        self.depth += 1;
        let locals = std::mem::replace(&mut self.locals, f.params.iter().cloned().zip(args).collect());
        let around = std::mem::take(&mut self.around);
        let out = self.block(&f.body);
        self.locals = locals;
        self.around = around;
        self.depth -= 1;
        match out {
            Flow::Return(v) => v,
            _ => Value::Empty,
        }
    }

    fn same(&mut self, a: &Value, b: &Value) -> bool {
        match (a, b) {
            // A record is also known by its first field, as in `client == "Ana"`.
            (Value::Rec(d, id), Value::Text(t)) | (Value::Text(t), Value::Rec(d, id)) => {
                *t == self.title(d, *id) || *t == id.to_string()
            }
            _ => equal(a, b),
        }
    }

    /// What a record is called: its first field.
    pub fn title(&self, data: &str, id: i64) -> String {
        let first = self.app.data(data).and_then(|d| d.fields.iter().find(|f| !matches!(f.kind, Kind::Many(_))));
        first.and_then(|f| row(&self.records, data, id)?.values.get(&f.name)).cloned().unwrap_or_default()
    }

    /// Text for people to read, with records by their names.
    pub fn say(&self, v: &Value) -> String {
        match v {
            Value::Rec(d, id) => self.title(d, *id),
            Value::List(l) => l.iter().map(|v| self.say(v)).collect::<Vec<_>>().join(", "),
            v => say(v),
        }
    }

    pub fn member(&mut self, v: &Value, n: &str) -> Value {
        match v {
            Value::Rec(d, id) => self.of_record(d, *id, n),
            Value::Map(_) => v.key(n).cloned().unwrap_or(Value::Empty),
            Value::List(l) => {
                let all: Vec<Value> = l.iter().map(|v| self.member(v, n)).collect();
                Value::list(all.into_iter().filter(|v| *v != Value::Empty).collect())
            }
            _ => Value::Empty,
        }
    }

    fn of_record(&mut self, data: &str, id: i64, n: &str) -> Value {
        let app = self.app;
        let Some(d) = app.data(data) else { return Value::Empty };
        if n == "id" {
            return Value::Num(id as f64);
        }
        if let Some(c) = d.calc(n) {
            return self.alone(vec![Value::Rec(data.into(), id)], &c.expr);
        }
        let records = self.records.clone();
        let Some(r) = row(&records, data, id) else { return Value::Empty };
        match d.field(n).map(|f| &f.kind) {
            Some(Kind::Many(child)) => {
                let ids = self.children(data, child).get(&id).cloned().unwrap_or_default();
                Value::list(ids.into_iter().map(|i| Value::Rec(child.clone(), i)).collect())
            }
            Some(kind) => self.typed(kind, r.values.get(n)),
            None => r.owners.get(n).map_or(Value::Empty, |i| Value::Rec(n.into(), *i)),
        }
    }

    /// A record that is about to exist, for the rules that decide whether it can.
    pub fn fresh(&self, data: &str, values: &BTreeMap<String, String>, owner: Option<(&str, i64)>) -> Value {
        let fields = self.app.data(data).map(|d| d.fields.as_slice()).unwrap_or_default();
        let fields = fields.iter().filter(|f| !matches!(f.kind, Kind::Many(_)));
        let mut out: Pairs = fields.map(|f| (f.name.clone(), self.typed(&f.kind, values.get(&f.name)))).collect();
        out.extend(owner.map(|(o, id)| (o.to_string(), Value::Rec(o.into(), id))));
        Value::map(out)
    }

    /// What was typed in a field, as the value it stands for.
    fn typed(&self, kind: &Kind, text: Option<&String>) -> Value {
        let text = text.filter(|t| !t.trim().is_empty());
        match kind {
            Kind::Check => Value::Bool(text.is_some_and(|t| t == "yes")),
            Kind::One(target) => match text.and_then(|t| t.parse().ok()) {
                Some(i) if row(&self.records, target, i).is_some() => Value::Rec(target.clone(), i),
                // Something typed before the two were linked.
                _ => text.map_or(Value::Empty, |t| Value::Text(t.clone())),
            },
            Kind::Number | Kind::Money => {
                text.map_or(Value::Empty, |t| number(t).map_or_else(|| Value::Text(t.clone()), Value::Num))
            }
            _ => text.map_or(Value::Empty, |t| Value::Text(t.clone())),
        }
    }

    /// The records of `child` that belong to each record of `owner`.
    fn children(&mut self, owner: &str, child: &str) -> &HashMap<i64, Vec<i64>> {
        let (app, records) = (self.app, self.records.clone());
        self.links.entry((owner.into(), child.into())).or_insert_with(|| {
            let field = app.link(owner, child);
            let mut out: HashMap<i64, Vec<i64>> = HashMap::new();
            for r in records.get(child).into_iter().flatten() {
                let linked = field.and_then(|f| r.values.get(f)?.parse().ok());
                if let Some(o) = linked.or_else(|| r.owners.get(owner).copied()) {
                    out.entry(o).or_default().push(r.id);
                }
            }
            out
        })
    }

    fn arithmetic(&mut self, op: Op, a: Value, b: Value) -> Value {
        if let Value::Days(d) = b {
            let days = if op == Op::Sub { -d } else { d };
            if matches!(op, Op::Add | Op::Sub) {
                if let Value::Time(t) = a {
                    let moved = chrono::Duration::try_days(days).and_then(|d| t.checked_add_signed(d));
                    return moved.map_or(Value::Empty, Value::Time);
                }
                if let Some(date) = as_date(&a) {
                    let moved = chrono::Duration::try_days(days).and_then(|d| date.checked_add_signed(d));
                    return moved.map_or(Value::Empty, Value::Date);
                }
            }
        }
        if op == Op::Sub {
            if let (Some(x), Some(y)) = (as_date(&a), as_date(&b)) {
                return Value::Days((x - y).num_days());
            }
        }
        if op == Op::Add {
            match (&a, &b) {
                (Value::Secret(x), y) => return Value::Secret(format!("{x}{}", open(y))),
                (x, Value::Secret(y)) => return Value::Secret(format!("{}{y}", open(x))),
                (Value::List(x), y) => {
                    let mut all = x.to_vec();
                    all.extend_from_slice(y.items());
                    return Value::list(all);
                }
                _ => {}
            }
        }
        // Nothing filled in adds nothing, as in "price - discount".
        let (x, y) = match (as_num(&a), as_num(&b)) {
            (Some(x), Some(y)) => (x, y),
            (Some(x), None) if b == Value::Empty && matches!(op, Op::Add | Op::Sub) => (x, 0.0),
            (None, Some(y)) if a == Value::Empty && matches!(op, Op::Add | Op::Sub) => (0.0, y),
            _ if op == Op::Add => return self.join(a, b),
            _ => return Value::Empty,
        };
        let n = match op {
            Op::Add => x + y,
            Op::Sub => x - y,
            Op::Mul => x * y,
            Op::Rem => x.rem_euclid(y),
            _ => x / y,
        };
        if n.is_finite() { Value::Num(n) } else { Value::Empty }
    }

    fn join(&mut self, a: Value, b: Value) -> Value {
        match (a, b) {
            (Value::Empty, Value::Empty) => Value::Empty,
            // On the screen, dates and numbers are for people. Elsewhere, for other programs.
            (a, b) => {
                let part = |v: &Value| match v {
                    Value::Text(t) => t.clone(),
                    Value::Num(n) if *n == n.trunc() => plain(*n),
                    Value::Rec(..) => self.say(v),
                    v if self.pretty => self.say(v),
                    v => stored(v),
                };
                Value::Text(part(&a) + &part(&b))
            }
        }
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
            // Records and texts come in the order they were created. Dates and numbers, by size.
            "first" | "last" if values.iter().any(|v| as_num(v).is_none() && as_date(v).is_none() || matches!(v, Value::Rec(..))) => {
                let end = if func == "first" { values.first() } else { values.last() };
                end.cloned().unwrap_or(Value::Empty)
            }
            _ => {
                let keep = if matches!(func, "max" | "last") { Ordering::Greater } else { Ordering::Less };
                values
                    .into_iter()
                    .reduce(|best, v| if compare(&v, &best) == Some(keep) { v } else { best })
                    .unwrap_or(Value::Empty)
            }
        }
    }

    /// The records a part of a screen shows, in order.
    pub fn view(&mut self, v: &View) -> Vec<i64> {
        let records = self.records.clone();
        let mut found = Vec::new();
        for r in records.get(&v.data).into_iter().flatten() {
            let me = Value::Rec(v.data.clone(), r.id);
            if v.cond.as_ref().is_some_and(|c| !is_true(&self.about(me.clone(), c))) {
                continue;
            }
            let key = match &v.sort {
                Some((by, _)) => self.member(&me, by),
                None => Value::Empty,
            };
            // Records are put in order by their names, not by their numbers.
            let key = if let Value::Rec(..) = key { Value::Text(self.say(&key)) } else { key };
            found.push((key, r.id));
        }
        match v.sort {
            Some((_, down)) => sorted(found, down),
            None => found.into_iter().map(|(_, id)| id).collect(),
        }
    }

    /// One value for each group, in the order the groups first appear.
    pub fn chart(&mut self, value: &Expr, by: &Expr) -> Vec<(String, Option<f64>)> {
        let Expr::Agg { func, source, item, cond } = value else { return vec![] };
        let mut groups: Vec<(String, Vec<Value>)> = Vec::new();
        for r in self.eval(source).items() {
            if cond.as_ref().is_some_and(|c| !is_true(&self.about(r.clone(), c))) {
                continue;
            }
            let v = item.as_ref().map_or(Value::Bool(true), |i| self.about(r.clone(), i));
            if v == Value::Empty {
                continue;
            }
            let key = match self.about(r.clone(), by) {
                Value::Rec(d, id) => self.title(&d, id),
                v => stored(&v),
            };
            match groups.iter_mut().find(|(k, _)| *k == key) {
                Some((_, list)) => list.push(v),
                None => groups.push((key, vec![v])),
            }
        }
        groups.into_iter().map(|(k, list)| (k, as_num(&self.aggregate(func, list)))).collect()
    }

    /// A record as other programs read it.
    pub fn export(&mut self, v: &Value) -> Value {
        match v {
            Value::Rec(d, id) => {
                let app = self.app;
                let Some(data) = app.data(d) else { return Value::Empty };
                let mut out = vec![("id".to_string(), Value::Num(*id as f64))];
                let fields = data.fields.iter().filter(|f| !matches!(f.kind, Kind::Many(_) | Kind::Password)).map(|f| &f.name);
                for n in fields.chain(data.calcs.iter().map(|c| &c.name)) {
                    let v = self.of_record(d, *id, n);
                    out.push((n.clone(), if let Value::Rec(_, i) = v { Value::Num(i as f64) } else { v }));
                }
                Value::map(out)
            }
            Value::List(l) => Value::list(l.iter().map(|v| self.export(v)).collect()),
            Value::Map(m) => Value::map(m.iter().map(|(k, v)| (k.clone(), self.export(v))).collect()),
            v => v.clone(),
        }
    }

    // ------------------------------------------------------------ actions

    /// Runs lines and says what they returned.
    pub fn act(&mut self, body: &[Stmt]) -> Value {
        match self.block(body) {
            Flow::Return(v) => v,
            _ => Value::Empty,
        }
    }

    fn block(&mut self, body: &[Stmt]) -> Flow {
        for s in body {
            if !self.step() {
                return Flow::Return(Value::Empty);
            }
            let flow = self.stmt(&s.what);
            if let Some(h) = self.halt.as_mut().filter(|h| !h.meant && !h.message.ends_with(')')) {
                h.message.push_str(&format!(" (line {})", s.line));
            }
            if self.halt.is_some() || self.reply.is_some() {
                return Flow::Return(Value::Empty);
            }
            if !matches!(flow, Flow::Next) {
                return flow;
            }
        }
        Flow::Next
    }

    fn stmt(&mut self, s: &Do) -> Flow {
        match s {
            Do::Set(place, value) => {
                let value = self.eval(value);
                if self.halt.is_none() {
                    self.set(place, value);
                }
            }
            Do::Run(e) => {
                self.eval(e);
            }
            Do::If(branches, other) => {
                for (cond, body) in branches {
                    if is_true(&self.eval(cond)) {
                        return self.block(body);
                    }
                }
                return self.block(other);
            }
            Do::For(name, list, body) => {
                let list = self.eval(list);
                let items: Vec<Value> = match &list {
                    Value::Map(m) => m.iter().map(|(k, _)| Value::text(k.as_str())).collect(),
                    v => v.items().to_vec(),
                };
                for i in items {
                    self.set_local(name, i);
                    match self.block(body) {
                        Flow::Break => break,
                        Flow::Return(v) => return Flow::Return(v),
                        _ => {}
                    }
                }
            }
            Do::While(cond, body) => {
                while is_true(&self.eval(cond)) && self.halt.is_none() {
                    match self.block(body) {
                        Flow::Break => break,
                        Flow::Return(v) => return Flow::Return(v),
                        _ => {}
                    }
                }
            }
            Do::Break => return Flow::Break,
            Do::Continue => return Flow::Continue,
            Do::Return(e) => {
                let v = e.as_ref().map_or(Value::Empty, |e| self.eval(e));
                return Flow::Return(v);
            }
            Do::Delete(e) => {
                let v = self.eval(e);
                for v in v.items() {
                    let Value::Rec(d, id) = v else {
                        self.fail("Only records can be deleted.");
                        break;
                    };
                    if !self.check("delete", d, v.clone()) {
                        break;
                    }
                    self.change(|h| h.delete(d, *id));
                }
            }
            Do::Show(e) => {
                self.pretty = true;
                let v = self.eval(e);
                self.pretty = false;
                let text = self.say(&v);
                self.effects.push(json!({ "do": "say", "text": text }));
            }
            Do::Log(e) => {
                let v = self.eval(e);
                let v = self.export(&v);
                let text = match &v {
                    Value::List(_) | Value::Map(_) => serde_json::to_string_pretty(&to_json(&v, false)).unwrap_or_default(),
                    v => stored(v),
                };
                if let Some(h) = self.host() {
                    h.log(text);
                }
            }
            Do::Stop(e) => {
                let v = self.eval(e);
                if self.halt.is_none() {
                    self.halt = Some(Halt { message: self.say(&v), meant: true });
                }
            }
            Do::Go(screen) => {
                let at = self.app.screens.iter().position(|s| s.name == *screen);
                self.effects.push(json!({ "do": "go", "screen": at }));
            }
            Do::Open(e) => match self.eval(e) {
                Value::Rec(d, id) => self.effects.push(json!({ "do": "open", "data": d, "id": id })),
                Value::Text(t) if net::is_link(&t) => self.effects.push(json!({ "do": "visit", "url": t })),
                Value::Empty => {}
                _ => {
                    self.fail("Only a record or an address can be opened.");
                }
            },
            Do::OpenNew(data, values) => {
                let start: Pairs = values.iter().map(|(n, e)| (n.clone(), Value::text(stored(&self.eval(e))))).collect();
                self.effects.push(json!({ "do": "new", "data": data, "values": to_json(&Value::map(start), false) }));
            }
            Do::Try(body, name, other) => {
                let effects = self.effects.len();
                let flow = self.block(body);
                // Running for too long can't be ignored.
                match self.halt.take_if(|_| self.steps <= STEPS) {
                    None => return flow,
                    Some(h) => {
                        self.effects.truncate(effects);
                        if let Some(n) = name {
                            self.set_local(n, Value::Text(h.message));
                        }
                        return self.block(other);
                    }
                }
            }
        }
        Flow::Next
    }

    pub fn set_local(&mut self, name: &str, value: Value) {
        match self.locals.iter_mut().find(|(n, _)| n == name) {
            Some((_, v)) => *v = value,
            None => self.locals.push((name.into(), value)),
        }
    }

    /// Changes the data, and sees it as it became.
    fn change<T>(&mut self, f: impl FnOnce(&dyn Host) -> Result<T, String>) -> Option<T> {
        let h = self.host()?;
        // Letting go of the records first means nothing has to be copied.
        self.records = Arc::default();
        self.links.clear();
        let done = f(h);
        self.records = h.records();
        done.map_err(|e| self.fail(e)).ok()
    }

    pub fn add(&mut self, data: &str, values: Pairs) -> Value {
        if self.halt.is_some() {
            return Value::Empty;
        }
        let app = self.app;
        let Some(d) = app.data(data) else { return self.fail(format!("There is no \"{data}\".")) };
        let mut owner = None;
        let mut out = BTreeMap::new();
        for (n, v) in values {
            if d.field(&n).is_none() {
                if let Value::Rec(_, id) = v {
                    owner = Some((n, id));
                }
                continue;
            }
            out.insert(n, stored(&v));
        }
        // What wasn't given starts as it would in a form.
        for f in &d.fields {
            let start = match &f.kind {
                Kind::Choice(o) => o[0].clone(),
                Kind::Check => "no".into(),
                Kind::Date if f.name == "date" => self.today.to_string(),
                _ => continue,
            };
            out.entry(f.name.clone()).or_insert(start);
        }
        let made = self.fresh(data, &out, owner.as_ref().map(|(o, i)| (o.as_str(), *i)));
        if !self.check("add", data, made) {
            return Value::Empty;
        }
        let id = self.change(|h| h.save(data, None, &out, owner.as_ref().map(|(o, i)| (o.as_str(), *i))));
        id.map_or(Value::Empty, |id| Value::Rec(data.into(), id))
    }

    pub fn set(&mut self, place: &Expr, value: Value) {
        match place {
            Expr::Local(n) => self.set_local(n, value),
            Expr::State(n) => {
                if let Some(h) = self.host() {
                    h.set_state(n, value);
                }
            }
            Expr::Get(of, _, _) | Expr::At(of, _) => {
                let key = match place {
                    Expr::Get(_, n, _) => Value::text(n.as_str()),
                    Expr::At(_, at) => self.eval(at),
                    _ => return,
                };
                match self.eval(of) {
                    Value::Rec(d, id) => {
                        let n = stored(&key);
                        let known = self.app.data(&d).and_then(|d| d.field(&n)).is_some_and(|f| !matches!(f.kind, Kind::Many(_)));
                        if !known {
                            self.fail(format!("\"{n}\" can't be changed in \"{d}\"."));
                            return;
                        }
                        if !self.check("change", &d, Value::Rec(d.clone(), id)) {
                            return;
                        }
                        let values = BTreeMap::from([(n, stored(&value))]);
                        self.change(|h| h.save(&d, Some(id), &values, None));
                    }
                    Value::List(mut l) => {
                        let Some(at) = as_num(&key).and_then(|i| index(i, l.len())) else {
                            self.fail("There is nothing in this position of the list.");
                            return;
                        };
                        Arc::make_mut(&mut l)[at] = value;
                        self.set(of, Value::List(l));
                    }
                    Value::Map(mut m) => {
                        let n = stored(&key);
                        let pairs = Arc::make_mut(&mut m);
                        match pairs.iter_mut().find(|(k, _)| *k == n) {
                            Some((_, v)) => *v = value,
                            None => pairs.push((n, value)),
                        }
                        self.set(of, Value::Map(m));
                    }
                    Value::Empty => self.set(of, Value::map(vec![(stored(&key), value)])),
                    _ => {
                        self.fail("This value has no parts to change.");
                    }
                }
            }
            _ => {
                self.fail("Only a name can receive a value.");
            }
        }
    }

    // ------------------------------------------------------------ functions that come with rio

    fn builtin(&mut self, f: &str, mut a: Vec<Value>, named: Pairs) -> Value {
        let text = |v: &Value| match v {
            Value::Rec(d, id) => self.title(d, *id),
            v => stored(v),
        };
        let t = |i: usize| a.get(i).map(text).unwrap_or_default();
        let n = |i: usize| a.get(i).and_then(as_num);
        let num = |n: Option<f64>| n.filter(|n| n.is_finite()).map_or(Value::Empty, Value::Num);
        let yes = Value::Bool;
        match f {
            "text" => match &a[0] {
                Value::Secret(_) => Value::Secret(open(&a[0])),
                v => Value::Text(self.say(v)),
            },
            "number" => num(n(0)),
            "date" => as_date(&a[0]).map_or(Value::Empty, Value::Date),
            "day" => as_date(&a[0]).map_or(Value::Empty, |d| Value::Num(d.day() as f64)),
            "month" => as_date(&a[0]).map_or(Value::Empty, |d| Value::Num(d.month() as f64)),
            "year" => as_date(&a[0]).map_or(Value::Empty, |d| Value::Num(d.year() as f64)),
            "weekday" => as_date(&a[0]).map_or(Value::Empty, |d| Value::text(d.format("%A").to_string().to_lowercase())),
            "minutes_between" => match (as_time(&a[0]), as_time(&a[1])) {
                (Some(x), Some(y)) => Value::Num((y - x).num_minutes() as f64),
                _ => Value::Empty,
            },
            "round" => {
                let by = 10f64.powi(n(1).unwrap_or(0.0).clamp(-10.0, 10.0) as i32);
                // Values like 1.005 are stored as a little less than they look.
                num(n(0).map(|x| ((x * by).abs() + 1e-9).round().copysign(x) / by))
            }
            "floor" => num(n(0).map(f64::floor)),
            "ceil" => num(n(0).map(f64::ceil)),
            "abs" => num(n(0).map(f64::abs)),
            "sqrt" => num(n(0).map(f64::sqrt)),
            "power" => num(n(0).zip(n(1)).map(|(x, y)| x.powf(y))),
            "min" | "max" => self.aggregate(f, a.into_iter().filter(|v| *v != Value::Empty).collect()),
            "random" => match (n(0), n(1)) {
                (None, _) => Value::Num(chance()),
                (Some(top), None) => Value::Num((chance() * top.max(0.0)).floor() + 1.0),
                (Some(low), Some(top)) => Value::Num(low + (chance() * (top - low + 1.0).max(1.0)).floor()),
            },
            "upper" => Value::Text(t(0).to_uppercase()),
            "lower" => Value::Text(t(0).to_lowercase()),
            "trim" => Value::text(t(0).trim()),
            "length" => Value::Num(match &a[0] {
                Value::List(l) => l.len(),
                Value::Map(m) => m.len(),
                _ => t(0).chars().count(),
            } as f64),
            "contains" => match &a[0] {
                Value::List(l) => {
                    let what = a[1].clone();
                    let l = l.clone();
                    yes(l.iter().any(|i| self.same(i, &what)))
                }
                _ => yes(t(0).to_lowercase().contains(&t(1).to_lowercase())),
            },
            "starts_with" => yes(t(0).starts_with(&t(1))),
            "ends_with" => yes(t(0).ends_with(&t(1))),
            "replace" if t(1).is_empty() => a.swap_remove(0),
            "replace" => Value::Text(t(0).replace(&t(1), &t(2))),
            "split" => {
                let by = t(1);
                let whole = t(0);
                Value::list(if by.is_empty() {
                    whole.chars().map(Value::text).collect()
                } else {
                    whole.split(&by).map(Value::text).collect()
                })
            }
            "join" => {
                let by = if a.len() > 1 { t(1) } else { ", ".into() };
                Value::Text(a[0].items().iter().map(|v| self.say(v)).collect::<Vec<_>>().join(&by))
            }
            "slice" => {
                let cut = |size: usize| {
                    let place = |i: f64| (if i < 0.0 { i + size as f64 } else { i }).clamp(0.0, size as f64) as usize;
                    let start = place(n(1).unwrap_or(0.0));
                    start..place(n(2).unwrap_or(size as f64)).max(start)
                };
                match &a[0] {
                    Value::List(l) => Value::list(l[cut(l.len())].to_vec()),
                    _ => {
                        let c: Vec<char> = t(0).chars().collect();
                        Value::Text(c[cut(c.len())].iter().collect())
                    }
                }
            }
            "range" => {
                let (from, to) = if a.len() == 1 { (1.0, n(0)) } else { (n(0).unwrap_or(0.0), n(1)) };
                let by = n(2).unwrap_or(1.0);
                let size = to.map_or(0.0, |to| ((to - from) / by).floor() + 1.0);
                if !size.is_finite() || size > 1_000_000.0 {
                    return self.fail("This range is too long.");
                }
                Value::list((0..size.max(0.0) as usize).map(|i| Value::Num(from + i as f64 * by)).collect())
            }
            "append" => {
                let last = a.swap_remove(1);
                match a.swap_remove(0) {
                    Value::List(mut l) => {
                        Arc::make_mut(&mut l).push(last);
                        Value::List(l)
                    }
                    Value::Empty => Value::list(vec![last]),
                    one => Value::list(vec![one, last]),
                }
            }
            "reverse" => match &a[0] {
                Value::List(l) => Value::list(l.iter().rev().cloned().collect()),
                _ => Value::Text(t(0).chars().rev().collect()),
            },
            "unique" => {
                let mut out: Vec<Value> = Vec::new();
                for v in a[0].items() {
                    if !out.iter().any(|o| equal(o, v)) {
                        out.push(v.clone());
                    }
                }
                Value::list(out)
            }
            "keys" => match &a[0] {
                Value::Map(m) => Value::list(m.iter().map(|(k, _)| Value::text(k.as_str())).collect()),
                _ => Value::list(vec![]),
            },
            "values" => match &a[0] {
                Value::Map(m) => Value::list(m.iter().map(|(_, v)| v.clone()).collect()),
                v => v.clone(),
            },
            "find" => {
                let (list, what) = (a[0].clone(), a[1].clone());
                let by_id = as_num(&what);
                let hit = list.items().iter().find(|i| match i {
                    Value::Rec(_, id) if by_id.is_some() => by_id == Some(*id as f64),
                    i => self.same(i, &what),
                });
                hit.cloned().unwrap_or(Value::Empty)
            }
            "format" => match (&a[0], n(1)) {
                (_, Some(decimals)) => n(0).map_or(Value::Empty, |x| Value::Text(pretty(x, decimals.clamp(0.0, 10.0) as usize))),
                (v, None) => as_time(v).map_or(Value::Empty, |d| {
                    let parts = [("YYYY", "%Y"), ("YY", "%y"), ("MM", "%m"), ("DD", "%d"), ("HH", "%H"), ("mm", "%M"), ("ss", "%S")];
                    Value::Text(parts.iter().fold(t(1), |s, (p, c)| s.replace(p, &d.format(c).to_string())))
                }),
            },
            "money" => n(0).map_or(Value::Empty, |x| Value::Text(money(x, self.app.options.currency.as_deref()))),
            "json" => {
                let v = a[0].clone();
                let v = self.export(&v);
                Value::Text(to_json(&v, false).to_string())
            }
            "parse_json" => match serde_json::from_str::<Json>(&t(0)) {
                Ok(j) => from_json(&j),
                Err(_) => self.fail("This text isn't valid JSON."),
            },
            "csv" => {
                let v = a[0].clone();
                let v = self.export(&v);
                Value::Text(to_csv(v.items()))
            }
            "parse_csv" => from_csv(&t(0)),
            "url_encode" => Value::Text(net::encode(&t(0))),
            "base64" => {
                use base64::Engine;
                let code = |b: &[u8]| base64::engine::general_purpose::STANDARD.encode(b);
                match &a[0] {
                    Value::Secret(s) => Value::Secret(code(s.as_bytes())),
                    Value::Text(id) if id.starts_with(FILE) => match self.kept(id) {
                        Some(k) => Value::Text(code(&k.bytes)),
                        None => Value::Empty,
                    },
                    _ => Value::Text(code(t(0).as_bytes())),
                }
            }
            "from_base64" => {
                use base64::Engine;
                let raw = base64::engine::general_purpose::STANDARD.decode(t(0).trim());
                raw.map_or(Value::Empty, |b| Value::text(String::from_utf8_lossy(&b)))
            }
            "sha256" => {
                use sha2::Digest;
                Value::Text(hex(&sha2::Sha256::digest(open(&a[0]))))
            }
            "hmac_sha256" => {
                use hmac::Mac;
                let mut m = hmac::Hmac::<sha2::Sha256>::new_from_slice(open(&a[0]).as_bytes()).expect("any size works");
                m.update(open(&a[1]).as_bytes());
                Value::Text(hex(&m.finalize().into_bytes()))
            }
            "uuid" => Value::Text(uuid::Uuid::new_v4().to_string()),
            "language" => Value::Text(self.app.tongue.clone()),
            "hash_password" => match crate::vault::hash_password(&open(&a[0])) {
                Ok(h) => Value::Text(h),
                Err(e) => self.fail(e),
            },
            "check_password" => yes(crate::vault::check_password(&open(&a[0]), &t(1))),
            "reply" => {
                let status = n(0).filter(|s| (100.0..600.0).contains(s) && matches!(a[0], Value::Num(_)));
                let value = if status.is_some() { a.get(1).cloned().unwrap_or(Value::Empty) } else { a[0].clone() };
                let headers = match a.get(2) {
                    Some(Value::Map(m)) => m.to_vec(),
                    _ => vec![],
                };
                let value = self.export(&value);
                self.reply = Some(Reply { status: status.unwrap_or(200.0) as u16, value, headers });
                Value::Empty
            }
            "copy" => {
                self.effects.push(json!({ "do": "copy", "text": t(0) }));
                Value::Empty
            }
            "save_file" => {
                self.effects.push(json!({ "do": "download", "name": t(0), "text": t(1) }));
                Value::Empty
            }
            "read_file" => match self.kept(&t(0)) {
                Some(k) => Value::text(String::from_utf8_lossy(&k.bytes).trim_start_matches('\u{feff}')),
                None => self.fail("This file isn't here."),
            },
            "wait" if QUICK.load(std::sync::atomic::Ordering::Relaxed) => Value::Empty,
            "wait" => {
                std::thread::sleep(std::time::Duration::from_secs_f64(n(0).unwrap_or(0.0).clamp(0.0, 60.0)));
                Value::Empty
            }
            "get" | "post" | "put" | "patch" | "remove" => self.request(f, &t(0), a.swap_remove(0), named),
            _ => self.cloud(f, a, named),
        }
    }

    fn kept(&mut self, id: &str) -> Option<Kept> {
        self.host()?.file(id.strip_prefix(FILE)?)
    }

    fn request(&mut self, method: &str, shown: &str, url: Value, named: Pairs) -> Value {
        let url = if let Value::Secret(s) = url { s } else { shown.to_string() };
        let named: Pairs = named.into_iter().map(|(k, v)| (k, self.export(&v))).collect();
        let full = named.iter().any(|(k, v)| k == "full" && is_true(v));
        let Some((status, headers, body)) = self.ask(method, &url, &named) else { return Value::Empty };
        if full {
            return Value::map(vec![
                ("status".into(), Value::Num(status as f64)),
                ("headers".into(), Value::map(headers)),
                ("body".into(), body),
            ]);
        }
        if status >= 400 {
            return self.refused(status, &body);
        }
        body
    }

    pub fn talk(&mut self, method: &str, url: &str, named: &Pairs) -> Option<(u16, Value)> {
        self.ask(method, url, named).map(|(status, _, body)| (status, body))
    }

    /// Sends a request and brings the answer, whatever its status is.
    fn ask(&mut self, method: &str, url: &str, named: &Pairs) -> Option<(u16, Pairs, Value)> {
        let host = self.host()?;
        let answer = host.online().and_then(|_| net::request(&self.app.options.connects, method, url, named));
        // Other things may have happened while waiting.
        self.records = host.records();
        self.links.clear();
        let answer = answer.map_err(|e| self.fail(e)).ok()?;
        let body = match answer.body {
            net::Body::Json(j) => from_json(&j),
            net::Body::Text(t) => Value::Text(t),
            net::Body::File(kind, bytes) => match host.keep(Kept { name: "download".into(), kind, bytes }) {
                Ok(id) => Value::Text(format!("{FILE}{id}")),
                Err(e) => {
                    self.fail(e);
                    return None;
                }
            },
        };
        Some((answer.status, answer.headers, body))
    }

    /// Says what the service said when it didn't do what was asked.
    pub fn refused(&mut self, status: u16, body: &Value) -> Value {
        let first = body.items().first().unwrap_or(body);
        let told = [first.key("error").and_then(|e| e.key("message")), first.key("message"), first.key("msg"), first.key("error")];
        let why = told.into_iter().flatten().map(stored).find(|t| !t.is_empty()).unwrap_or_else(|| stored(body));
        let why: String = why.chars().take(300).collect();
        self.fail(format!("The service answered {status}: {why}"))
    }
}

/// A place in a list. Negative numbers count from the end.
fn index(i: f64, size: usize) -> Option<usize> {
    let at = if i < 0.0 { i + size as f64 } else { i };
    (at >= 0.0 && at < size as f64).then_some(at as usize)
}

/// What is empty goes to the end either way.
fn sorted<T>(mut items: Vec<(Value, T)>, down: bool) -> Vec<T> {
    items.sort_by(|(a, _), (b, _)| match (a, b) {
        (Value::Empty, Value::Empty) => Ordering::Equal,
        (Value::Empty, _) => Ordering::Greater,
        (_, Value::Empty) => Ordering::Less,
        _ if down => order(b, a),
        _ => order(a, b),
    });
    items.into_iter().map(|(_, v)| v).collect()
}

/// The text of a value, with secrets as they are.
fn open(v: &Value) -> String {
    match v {
        Value::Secret(s) => s.clone(),
        v => stored(v),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn chance() -> f64 {
    let mut b = [0; 8];
    let _ = getrandom::fill(&mut b);
    (u64::from_le_bytes(b) >> 11) as f64 / (1u64 << 53) as f64
}

fn to_csv(rows: &[Value]) -> String {
    let mut names: Vec<String> = Vec::new();
    for r in rows {
        if let Value::Map(m) = r {
            for (k, _) in m.iter().filter(|(k, _)| !names.contains(k)).collect::<Vec<_>>() {
                names.push(k.clone());
            }
        }
    }
    let cell = |t: String| {
        // Spreadsheets run texts that start like a formula, so those are marked as text.
        let t = if t.starts_with(['=', '+', '-', '@', '\t']) && number(&t).is_none() { format!("'{t}") } else { t };
        if t.contains([',', '"', '\n', ';']) { format!("\"{}\"", t.replace('"', "\"\"")) } else { t }
    };
    let line = |cells: Vec<String>| cells.into_iter().map(cell).collect::<Vec<_>>().join(",");
    let mut out = vec![];
    if !names.is_empty() {
        out.push(line(names.clone()));
    }
    for r in rows {
        out.push(match r {
            Value::Map(_) => line(names.iter().map(|n| r.key(n).map(stored).unwrap_or_default()).collect()),
            r => line(r.items().iter().map(stored).collect()),
        });
    }
    out.join("\r\n")
}

/// The first line gives the names, whether cells are split by comma, semicolon or tab.
fn from_csv(text: &str) -> Value {
    let head = text.lines().next().unwrap_or("");
    let by = [',', ';', '\t'].into_iter().max_by_key(|c| head.matches(*c).count()).unwrap_or(',');
    let mut rows: Vec<Vec<String>> = vec![vec![String::new()]];
    let mut quoted = false;
    let mut c = text.trim_start_matches('\u{feff}').chars().peekable();
    while let Some(x) = c.next() {
        let row = rows.last_mut().expect("there is always a row");
        let cell = row.last_mut().expect("there is always a cell");
        match x {
            '"' if quoted && c.peek() == Some(&'"') => {
                cell.push('"');
                c.next();
            }
            '"' if quoted || cell.is_empty() => quoted = !quoted,
            '\r' if !quoted => {}
            '\n' if !quoted => rows.push(vec![String::new()]),
            x if x == by && !quoted => row.push(String::new()),
            x => cell.push(x),
        }
    }
    let mut rows = rows.into_iter().filter(|r| r.iter().any(|c| !c.is_empty()));
    let names: Vec<String> = rows.next().unwrap_or_default().iter().map(|n| n.trim().to_string()).collect();
    let make = |r: Vec<String>| Value::map(names.iter().cloned().zip(r.into_iter().map(Value::Text)).collect());
    Value::list(rows.map(make).collect())
}
