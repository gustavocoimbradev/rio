//! Turns the screens of an app into what the page draws. The page only gets results:
//! what a button does stays here, known to the page by a number.

use crate::lang::{Data, Expr, Kind, Look, Node, Setting, Shape, Style, What};
use crate::net;
use crate::run::Run;
use crate::session::{lock, Handle, Handles, Session};
use crate::value::{as_num, is_true, number, stored, to_json, Value, FILE};
use serde_json::{json, Map, Value as Json};
use sha2::Digest;

/// The kinds of fields, for forms and tables.
pub fn data(run: &mut Run) -> Json {
    let app = run.app;
    let mut one = |d: &Data| {
        let fields: Vec<Json> = d
            .fields
            .iter()
            .map(|f| {
                let (options, target) = match &f.kind {
                    Kind::Choice(o) => (json!(o), Json::Null),
                    Kind::Many(t) | Kind::One(t) => (Json::Null, json!(t)),
                    _ => (Json::Null, Json::Null),
                };
                let link = if let Kind::Many(t) = &f.kind { json!(run.app.link(&d.name, t)) } else { Json::Null };
                json!({ "name": f.name, "kind": f.kind.name(), "options": options, "target": target, "link": link })
            })
            .collect();
        let money = d.calcs.iter().filter(|c| crate::lang::kind_of(run.app, &c.expr) == Some(Kind::Money));
        let money: Vec<_> = money.map(|c| &c.name).collect();
        json!({ "fields": fields, "money": money, "add": run.may_add(&d.name) })
    };
    Json::Object(app.data.iter().map(|d| (d.name.clone(), one(d))).collect())
}

pub fn records(run: &mut Run) -> Json {
    let (app, all) = (run.app, run.records.clone());
    let mut out = Map::new();
    for d in &app.data {
        let mut list = Vec::new();
        for r in all.get(&d.name).into_iter().flatten() {
            let me = Value::Rec(d.name.clone(), r.id);
            let mut calcs = Map::new();
            for c in &d.calcs {
                let v = run.member(&me, &c.name);
                calcs.insert(c.name.clone(), if let Value::Rec(..) = v { json!(run.say(&v)) } else { to_json(&v, false) });
            }
            let numbers: Map<String, Json> = d
                .fields
                .iter()
                .filter(|f| f.kind.is_number())
                .filter_map(|f| Some((f.name.clone(), json!(number(r.values.get(&f.name)?)?))))
                .collect();
            let secret = |n: &String| d.field(n).is_some_and(|f| f.kind == Kind::Password);
            let values: Map<String, Json> = r.values.iter().filter(|(n, _)| !secret(n)).map(|(n, v)| (n.clone(), json!(v))).collect();
            let can = ["change", "delete"].map(|w| (w.to_string(), json!(run.may(w, &d.name, me.clone()))));
            let can = Map::from_iter(can.into_iter().filter(|_| !d.rules.is_empty()));
            list.push(json!({ "id": r.id, "can": can, "values": values, "owners": r.owners, "calcs": calcs, "numbers": numbers }));
        }
        out.insert(d.name.clone(), json!(list));
    }
    Json::Object(out)
}

pub fn screen(s: &Session, run: &mut Run, at: usize) -> Json {
    let app = run.app;
    let Some(screen) = app.screens.get(at) else { return json!({ "nodes": [], "css": [] }) };
    let mut handles = lock(&s.handles);
    handles.new_screen();
    run.pretty = true;
    let mut d = Drawer { run, handles: &mut handles };
    let css = d.look(&screen.look);
    let nodes = d.nodes(&screen.nodes);
    json!({ "nodes": nodes, "css": css })
}

pub fn theme(run: &mut Run) -> Json {
    let app = run.app;
    Json::Object(app.theme.iter().map(|(n, e)| {
        let v = run.eval(e);
        (n.clone(), setting(app, &v))
    }).collect())
}

fn setting(app: &crate::lang::App, v: &Value) -> Json {
    match v {
        Value::Num(n) => json!(n),
        Value::Bool(b) => json!(b),
        v => {
            let t = stored(v);
            if app.assets.contains(&t) { json!({ "asset": net::encode(&t) }) } else { json!(t) }
        }
    }
}

struct Drawer<'a, 'b> {
    run: &'b mut Run<'a>,
    handles: &'b mut Handles,
}

impl<'a> Drawer<'a, '_> {
    fn nodes(&mut self, nodes: &'a [Node]) -> Vec<Json> {
        let mut out = Vec::new();
        for n in nodes {
            self.node(n, &mut out);
        }
        out
    }

    fn look(&mut self, look: &'a Look) -> Json {
        let app = self.run.app;
        let mut all = Vec::new();
        for (style, cond) in &look.0 {
            if cond.as_ref().is_none_or(|c| is_true(&self.run.eval(c))) {
                let inside = match style {
                    Style::Made(inside) => Some(inside),
                    Style::Named(n) => app.styles.iter().find(|s| s.0 == *n).map(|s| &s.1),
                };
                self.settings(inside.map_or(&[], |v| v), &mut all);
            }
        }
        all.into_iter().map(|(n, e)| {
            let v = self.run.eval(e);
            json!([n, setting(app, &v)])
        }).collect()
    }

    fn settings(&mut self, from: &'a [Setting], all: &mut Vec<(&'a String, &'a Expr)>) {
        for s in from {
            match s {
                Setting::Is(n, e) => all.push((n, e)),
                Setting::If(branches, other) => {
                    let on = branches.iter().find(|(c, _)| is_true(&self.run.eval(c)));
                    self.settings(on.map_or(other, |b| &b.1), all);
                }
            }
        }
    }

    fn act(&mut self, n: &Node) -> Json {
        n.act.map_or(Json::Null, |i| json!(self.handles.add(Handle::Act(i, self.run.locals.clone()))))
    }
    fn place(&mut self, e: &Expr) -> u64 {
        self.handles.add(Handle::Place(e.clone(), self.run.locals.clone()))
    }
    fn text(&mut self, e: &Expr) -> String {
        let v = self.run.eval(e);
        self.run.say(&v)
    }

    /// Where the page finds a picture, a video or a sound.
    fn source(&mut self, v: &Value) -> String {
        let t = stored(v);
        if let Some(id) = t.strip_prefix(FILE) {
            return format!("/file/{}", net::encode(id));
        }
        if t.contains("://") {
            let hash = sha2::Sha256::digest(&t);
            let id: String = hash[..16].iter().map(|b| format!("{b:02x}")).collect();
            self.handles.remote.insert(id.clone(), t);
            return format!("/remote/{id}");
        }
        if t.is_empty() { t } else { format!("/asset/{}", net::encode(&t)) }
    }

    fn node(&mut self, n: &'a Node, out: &mut Vec<Json>) {
        let j = match &n.what {
            What::If(branches, other) => {
                for (cond, inner) in branches {
                    if is_true(&self.run.eval(cond)) {
                        return out.extend(self.nodes(inner));
                    }
                }
                return out.extend(self.nodes(other));
            }
            What::For(name, list) => {
                let before = self.run.locals.clone();
                for i in self.run.eval(list).items() {
                    self.run.set_local(name, i.clone());
                    out.extend(self.nodes(&n.under));
                }
                self.run.locals = before;
                return;
            }
            What::Text(tag, e) => {
                let v = self.run.eval(e);
                let text = match &v {
                    Value::Map(_) | Value::List(_) if *tag == "code" => {
                        let v = self.run.export(&v);
                        serde_json::to_string_pretty(&to_json(&v, false)).unwrap_or_default()
                    }
                    v => self.run.say(v),
                };
                json!({ "t": "text", "tag": tag, "text": text })
            }
            What::Media(kind, e) => {
                let v = self.run.eval(e);
                // Another page, shown inside this one.
                if *kind == "frame" {
                    let to = stored(&v);
                    let to = if to.starts_with("https://") { to } else { String::new() };
                    let visit = self.handles.add(Handle::Visit(to.clone()));
                    return self.finish(json!({ "t": "frame", "src": to, "visit": visit }), n, out);
                }
                let source = self.source(&v);
                json!({ "t": "media", "kind": kind, "src": source })
            }
            What::Link(e, to) => {
                let (text, to) = (self.text(e), stored(&self.run.eval(to)));
                let go = self.run.app.screens.iter().position(|s| s.name == to);
                let url = Some(&to).filter(|t| go.is_none() && t.contains(':')).cloned();
                let visit = go.is_none().then(|| self.handles.add(Handle::Visit(to)));
                json!({ "t": "link", "text": text, "go": go, "visit": visit, "url": url })
            }
            What::Switch("dark") => json!({ "t": "dark" }),
            What::Switch(_) => json!({ "t": "languages", "now": self.run.app.tongue, "all": self.run.app.tongues }),
            What::Button(e) => json!({ "t": "button", "text": self.text(e) }),
            What::Input { kind, place, hint, from } => {
                let v = self.run.eval(place);
                let options = from.as_ref().map(|f| {
                    let list = self.run.eval(f);
                    let one = |v: &Value| json!([stored(v), self.run.say(v)]);
                    list.items().iter().map(one).collect::<Vec<_>>()
                });
                let on = self.place(place);
                let hint = hint.as_ref().map(|h| self.text(h));
                let value = if let Value::Bool(b) = v { json!(b) } else { json!(stored(&v)) };
                let last = if let Expr::State(n) = place { n.rsplit('_').next().unwrap_or("") } else { "" };
                let hide = matches!(last, "password" | "senha" | "contraseña");
                json!({ "t": "input", "hide": hide, "kind": kind, "value": value, "hint": hint, "options": options, "on": on, "number": matches!(v, Value::Num(_)) })
            }
            What::Layout(kind) => json!({ "t": "layout", "kind": kind, "kids": self.nodes(&n.under) }),
            What::Grid(columns) => {
                let columns = columns.as_ref().map(|c| self.run.eval(c));
                let columns = columns.map(|c| as_num(&c).map_or_else(|| json!(stored(&c)), |n| json!(n)));
                json!({ "t": "layout", "kind": "grid", "columns": columns, "kids": self.nodes(&n.under) })
            }
            What::Dialog(open, title) => {
                if !is_true(&self.run.eval(open)) {
                    return;
                }
                let title = title.as_ref().map(|t| self.text(t));
                let on = self.place(open);
                json!({ "t": "dialog", "title": title, "on": on, "kids": self.nodes(&n.under) })
            }
            What::FormNew(d) => json!({ "t": "form", "data": d }),
            What::FormOf(e) => match self.run.eval(e) {
                Value::Rec(d, id) => json!({ "t": "form", "data": d, "id": id }),
                _ => return,
            },
            What::Number(title, e) => {
                self.run.skipped = 0;
                let v = self.run.eval(e);
                let money = crate::lang::kind_of(self.run.app, e) == Some(Kind::Money);
                let value = if let Value::Num(n) = v { json!(n) } else { json!(self.run.say(&v)) };
                let skipped = self.run.skipped;
                json!({ "t": "number", "title": self.text(title), "value": value, "skipped": skipped, "money": money })
            }
            What::Chart { value, by, title, by_name } => {
                let bars = self.run.chart(value, by);
                let options = match by {
                    Expr::Field(d, f) => match self.run.app.data(d).and_then(|d| d.field(f)).map(|f| &f.kind) {
                        Some(Kind::Choice(o)) => json!(o),
                        _ => Json::Null,
                    },
                    _ => Json::Null,
                };
                let money = crate::lang::kind_of(self.run.app, value) == Some(Kind::Money);
                json!({ "t": "chart", "title": title, "by": by_name, "bars": bars, "options": options, "money": money })
            }
            What::Records(v) => {
                let (kind, by) = match &v.shape {
                    Shape::Table => ("table", None),
                    Shape::Cards => ("cards", None),
                    Shape::Board { by } => ("board", Some(by)),
                    Shape::Calendar { by } => ("calendar", Some(by)),
                };
                json!({
                    "t": kind, "by": by, "data": v.data, "columns": v.columns, "ids": self.run.view(v), "click": v.click,
                    "search": v.search, "highlight": v.highlight, "filtered": v.cond.is_some()
                })
            }
            What::Rows { list, cards, columns } => {
                let list = self.run.eval(list);
                let mut names = columns.clone();
                if let (true, Some(Value::Map(m))) = (names.is_empty(), list.items().first()) {
                    names = m.iter().filter(|(_, v)| !matches!(v, Value::Map(_) | Value::List(_))).map(|(k, _)| k.clone()).collect();
                }
                let mut rows = Vec::new();
                for i in list.items() {
                    let cell = |c: &String| {
                        let v = self.run.member(i, c);
                        self.run.say(&v)
                    };
                    rows.push(names.iter().map(cell).collect::<Vec<_>>());
                }
                json!({ "t": "rows", "cards": cards, "columns": names, "rows": rows })
            }
        };
        self.finish(j, n, out);
    }

    fn finish(&mut self, mut j: Json, n: &'a Node, out: &mut Vec<Json>) {
        j["line"] = json!(n.line);
        j["css"] = self.look(&n.look);
        j["act"] = self.act(n);
        out.push(j);
    }
}
