//! What a rio app is made of, and how a `.rio` file becomes one: names are checked,
//! kinds are deduced and mistakes are explained.

use crate::cloud::Cloud;
use crate::syntax::{fail, lines, show, unknown, Line, Parser, Raw, Res, Tok};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Mutex;

// ---------------------------------------------------------------- the app

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Text,
    Long,
    Number,
    Money,
    Date,
    Phone,
    Email,
    /// Kept only as a hash, and never shown.
    Password,
    Choice(Vec<String>),
    /// Yes or no, shown as a box to tick.
    Check,
    /// Something kept inside the data: "image", "video", "audio" or "file".
    Media(&'static str),
    /// One record of another `data`.
    One(String),
    /// Many records of another `data`.
    Many(String),
}

impl Kind {
    pub fn name(&self) -> &'static str {
        match self {
            Kind::Text => "text",
            Kind::Long => "long",
            Kind::Number => "number",
            Kind::Money => "money",
            Kind::Date => "date",
            Kind::Phone => "phone",
            Kind::Email => "email",
            Kind::Password => "password",
            Kind::Choice(_) => "choice",
            Kind::Check => "check",
            Kind::Media(m) => m,
            Kind::One(_) => "one",
            Kind::Many(_) => "many",
        }
    }
    pub fn is_number(&self) -> bool {
        matches!(self, Kind::Number | Kind::Money)
    }

    fn from_word(word: &str) -> Option<Kind> {
        Some(match word {
            "text" => Kind::Text,
            "long_text" => Kind::Long,
            "number" => Kind::Number,
            "money" => Kind::Money,
            "date" => Kind::Date,
            "phone" => Kind::Phone,
            "email" => Kind::Email,
            "password" => Kind::Password,
            "check" => Kind::Check,
            "image" | "photo" | "picture" => Kind::Media("image"),
            "video" => Kind::Media("video"),
            "audio" => Kind::Media("audio"),
            "file" => Kind::Media("file"),
            _ => return None,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    pub kind: Kind,
    pub line: usize,
    /// The file states the kind, so usage does not change it.
    fixed: bool,
}

#[derive(Debug, Clone)]
pub struct Calc {
    pub name: String,
    pub expr: Expr,
}

#[derive(Debug, Clone)]
pub struct Data {
    pub name: String,
    pub fields: Vec<Field>,
    pub calcs: Vec<Calc>,
    /// What the `allow` lines say, by what they are about: see, add, change or delete.
    pub rules: Vec<Calc>,
}

impl Data {
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.name == name)
    }
    pub fn calc(&self, name: &str) -> Option<&Calc> {
        self.calcs.iter().find(|c| c.name == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Lt,
    Gt,
    Le,
    Ge,
    Eq,
    Ne,
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Part {
    Month,
    Year,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Num(f64),
    Text(String),
    Bool(bool),
    Empty,
    Today,
    Now,
    Days(Box<Expr>),
    /// The record or value being looked at.
    This,
    /// A field of the record being looked at: the name of its data, then its own.
    Field(String, String),
    Calc(String, String),
    /// Something about the record around the one being looked at.
    Up(usize, Box<Expr>),
    /// A name inside a list whose shape is only known when it runs.
    Loose(String, Option<Box<Expr>>),
    Total(String),
    Local(String),
    State(String),
    Secret(String),
    Records(String),
    /// `value.name`, with the data it is from when that is known.
    Get(Box<Expr>, String, Option<String>),
    At(Box<Expr>, Box<Expr>),
    List(Vec<Expr>),
    Map(Vec<(String, Expr)>),
    Not(Box<Expr>),
    Neg(Box<Expr>),
    Part(Part, Box<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
    In(Box<Expr>, Vec<Expr>),
    Within(Box<Expr>, Box<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    Query { list: Box<Expr>, cond: Option<Box<Expr>>, sort: Option<(Box<Expr>, bool)>, limit: Option<Box<Expr>> },
    Agg { func: String, source: Box<Expr>, item: Option<Box<Expr>>, cond: Option<Box<Expr>> },
    /// A function or action of the app.
    Own(usize, Vec<Expr>),
    /// A function that comes with rio.
    Call(String, Vec<Expr>, Vec<(String, Expr)>),
    Add(String, Vec<(String, Expr)>),
}

#[derive(Debug, Clone)]
pub struct Stmt {
    pub line: usize,
    pub what: Do,
}

#[derive(Debug, Clone)]
pub enum Do {
    Set(Expr, Expr),
    Run(Expr),
    If(Vec<(Expr, Vec<Stmt>)>, Vec<Stmt>),
    For(String, Expr, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    Break,
    Continue,
    Return(Option<Expr>),
    Delete(Expr),
    Show(Expr),
    Log(Expr),
    Stop(Expr),
    Go(String),
    Open(Expr),
    OpenNew(String, Vec<(String, Expr)>),
    Try(Vec<Stmt>, Option<String>, Vec<Stmt>),
}

#[derive(Debug, Clone)]
pub struct Func {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Stmt>,
    /// Actions change things. Functions only calculate.
    pub action: bool,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct Route {
    pub method: String,
    pub path: Vec<String>,
    pub public: bool,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub struct Timer {
    pub seconds: u64,
    pub body: Vec<Stmt>,
}

/// How something looks: the names it takes from `design`, each with the condition that turns it on, when it has one.
#[derive(Debug, Clone, Default)]
pub struct Look(pub Vec<(Style, Option<Expr>)>);

#[derive(Debug, Clone)]
pub enum Style {
    /// One of `App::styles`.
    Named(String),
    /// One that takes values, like `bar(done)`, already with them in place.
    Made(Vec<Setting>),
}

#[derive(Debug, Clone)]
pub enum Setting {
    Is(String, Expr),
    If(Vec<(Expr, Vec<Setting>)>, Vec<Setting>),
}

#[derive(Debug, Clone)]
pub struct Node {
    /// Where it is in the file, so an editor can go from the screen to the code.
    pub line: usize,
    pub what: What,
    pub look: Look,
    /// What happens when it is used, in `App::acts`.
    pub act: Option<usize>,
    pub under: Vec<Node>,
}

#[derive(Debug, Clone)]
pub enum What {
    Text(&'static str, Expr),
    Media(&'static str, Expr),
    Link(Expr, Expr),
    /// Something of rio itself: the choice of language, or between light and dark.
    Switch(&'static str),
    Button(Expr),
    Input { kind: &'static str, place: Expr, hint: Option<Expr>, from: Option<Expr> },
    Layout(&'static str),
    Grid(Option<Expr>),
    Dialog(Expr, Option<Expr>),
    FormNew(String),
    FormOf(Expr),
    If(Vec<(Expr, Vec<Node>)>, Vec<Node>),
    For(String, Expr),
    Number(Expr, Expr),
    Chart { value: Expr, by: Expr, title: String, by_name: String },
    Records(View),
    /// Records that aren't stored here, such as what another service answered.
    Rows { list: Expr, cards: bool, columns: Vec<String> },
}

/// How a part of a screen shows records.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Table,
    Cards,
    Board { by: String },
    Calendar { by: String },
}

#[derive(Debug, Clone)]
pub struct View {
    pub shape: Shape,
    pub data: String,
    pub columns: Vec<String>,
    pub cond: Option<Expr>,
    pub search: Vec<String>,
    pub highlight: Vec<String>,
    /// What to order by, and whether the greatest comes first.
    pub sort: Option<(String, bool)>,
    /// The action that runs instead of opening the record.
    pub click: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct Screen {
    pub name: String,
    pub hidden: bool,
    /// Who can open it.
    pub when: Option<Expr>,
    /// What the page of this screen says and shows in search engines and shared links.
    pub about: Option<String>,
    pub picture: Option<String>,
    pub look: Look,
    pub nodes: Vec<Node>,
}

#[derive(Debug, Clone, Default)]
pub struct Options {
    pub currency: Option<String>,
    /// The only places on the internet the app can talk to.
    pub connects: Vec<String>,
    pub secrets: Vec<String>,
    pub cloud: Option<Cloud>,
    /// The records of `data` live in the service too, and not in this computer.
    pub database: bool,
    /// The code has no sign in with email, so rio asks for the account itself.
    pub asks: bool,
    pub api: Option<u16>,
    /// Other computers can reach the API, not only this one.
    pub network: bool,
    /// The language the app is written in.
    pub language: Option<String>,
    /// Where it will be on the web, for the addresses that have to be whole.
    pub site: Option<String>,
    /// What search engines and shared links say about it, and show.
    pub about: Option<String>,
    pub picture: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct App {
    pub name: String,
    /// The languages it has, when there is more than one, and the one it is in now.
    pub tongues: Vec<String>,
    pub tongue: String,
    pub options: Options,
    pub theme: Vec<(String, Expr)>,
    pub styles: Vec<(String, Vec<Setting>)>,
    pub data: Vec<Data>,
    pub totals: Vec<Calc>,
    pub states: Vec<Calc>,
    pub funcs: Vec<Func>,
    pub routes: Vec<Route>,
    pub timers: Vec<Timer>,
    /// What happens when the app opens.
    pub start: Vec<Stmt>,
    pub screens: Vec<Screen>,
    pub acts: Vec<Vec<Stmt>>,
    /// Images, videos and sounds that sit next to the file.
    pub assets: BTreeSet<String>,
}

impl App {
    pub fn data(&self, name: &str) -> Option<&Data> {
        self.data.iter().find(|d| d.name == name)
    }

    /// Where who is signed in to the service is remembered.
    pub fn who(&self) -> &'static str {
        if self.options.asks { crate::cloud::ACCOUNT } else { crate::cloud::ME }
    }

    /// The field of `child` that points to `owner`, when the relation is kept there.
    pub fn link(&self, owner: &str, child: &str) -> Option<&str> {
        let fields = &self.data(child)?.fields;
        fields.iter().find(|f| f.kind == Kind::One(owner.to_string())).map(|f| f.name.as_str())
    }
}

// ---------------------------------------------------------------- names

pub const FUNCS: [&str; 7] = ["sum", "count", "average", "min", "max", "first", "last"];

/// The functions that come with rio: name, fewest and most values, and whether it needs an action.
pub const BUILTINS: &[(&str, usize, usize, bool)] = &[
    ("text", 1, 1, false), ("number", 1, 1, false), ("date", 1, 1, false), ("round", 1, 2, false),
    ("floor", 1, 1, false), ("ceil", 1, 1, false), ("abs", 1, 1, false), ("sqrt", 1, 1, false),
    ("power", 2, 2, false), ("min", 2, 99, false), ("max", 2, 99, false), ("random", 0, 2, false),
    ("upper", 1, 1, false), ("lower", 1, 1, false), ("trim", 1, 1, false), ("length", 1, 1, false),
    ("contains", 2, 2, false), ("starts_with", 2, 2, false), ("ends_with", 2, 2, false),
    ("replace", 3, 3, false), ("split", 2, 2, false), ("join", 1, 2, false), ("slice", 2, 3, false),
    ("range", 1, 3, false), ("append", 2, 2, false), ("reverse", 1, 1, false), ("unique", 1, 1, false),
    ("keys", 1, 1, false), ("values", 1, 1, false), ("find", 2, 2, false), ("day", 1, 1, false),
    ("weekday", 1, 1, false), ("month", 1, 1, false), ("year", 1, 1, false), ("days", 1, 1, false),
    ("minutes_between", 2, 2, false), ("format", 2, 2, false), ("money", 1, 1, false),
    ("json", 1, 1, false), ("parse_json", 1, 1, false), ("csv", 1, 1, false), ("parse_csv", 1, 1, false),
    ("url_encode", 1, 1, false), ("base64", 1, 1, false), ("from_base64", 1, 1, false),
    ("sha256", 1, 1, false), ("hmac_sha256", 2, 2, false), ("uuid", 0, 0, false), ("language", 0, 0, false),
    ("hash_password", 1, 1, false), ("check_password", 2, 2, false),
    ("reply", 1, 3, true), ("get", 1, 1, true), ("post", 1, 1, true), ("put", 1, 1, true),
    ("patch", 1, 1, true), ("remove", 1, 1, true), ("save_file", 2, 2, true), ("read_file", 1, 1, true),
    ("copy", 1, 1, true), ("wait", 1, 1, true),
    ("me", 0, 0, false), ("sign_in", 1, 2, true), ("sign_up", 2, 2, true), ("sign_out", 0, 0, true),
    ("reset_password", 1, 1, true), ("cloud_list", 1, 1, true), ("cloud_get", 2, 2, true),
    ("cloud_add", 2, 2, true), ("cloud_change", 3, 3, true), ("cloud_delete", 2, 2, true),
];
const LIST_NAMES: [&str; 4] = ["filter", "sort", "down", "limit"];
const ALLOW: [&str; 4] = ["see", "add", "change", "delete"];
const NETWORK: [&str; 5] = ["get", "post", "put", "patch", "remove"];
const NETWORK_NAMES: [&str; 6] = ["headers", "query", "body", "form", "timeout", "full"];

/// The only words that can't be names: the ones that join a calculation, the fixed values, and what every record has.
/// All the others mean something only in their place, so an app can have a data called table.
const RESERVED: [&str; 14] =
    ["id", "in", "and", "or", "not", "empty", "yes", "no", "true", "false", "if", "then", "else", "this"];

fn check_name(name: &str, line: usize) -> Res<()> {
    let letter = |c: char| c.is_alphabetic() && !c.is_uppercase();
    let ok = name.starts_with(letter) && name.chars().all(|c| letter(c) || c.is_ascii_digit() || c == '_');
    if !ok {
        return fail(
            line,
            format!("\"{name}\" can't be a name. Use lowercase letters, numbers and \"_\"."),
        );
    }
    if RESERVED.contains(&name) {
        return fail(line, format!("\"{name}\" is a rio word. Choose another name."));
    }
    Ok(())
}

fn is_plural(many: &str, one: &str) -> bool {
    const ODD: [(&str, &str); 6] =
        [("person", "people"), ("child", "children"), ("man", "men"), ("woman", "women"), ("foot", "feet"), ("tooth", "teeth")];
    ODD.contains(&(one, many))
        || many == format!("{one}s")
        || many == format!("{one}es")
        || one.strip_suffix('y').is_some_and(|stem| many == format!("{stem}ies"))
        || one.strip_suffix("ão").is_some_and(|stem| many == format!("{stem}ões"))
}

fn plural(one: &str) -> String {
    match one.strip_suffix('y') {
        Some(stem) if !stem.ends_with(['a', 'e', 'i', 'o', 'u']) => format!("{stem}ies"),
        _ if one.ends_with(['s', 'x']) || one.ends_with("ch") || one.ends_with("sh") => format!("{one}es"),
        _ => format!("{one}s"),
    }
}

pub fn label(name: &str) -> String {
    let mut c = name.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default().replace('_', " ")
}

fn kind_from_name(name: &str) -> Kind {
    match name.rsplit('_').next().unwrap_or(name) {
        "phone" | "mobile" | "whatsapp" | "telefone" | "celular" => Kind::Phone,
        "email" => Kind::Email,
        "date" | "birthday" | "deadline" | "data" | "nascimento" | "vencimento" | "prazo" => Kind::Date,
        "text" | "description" | "details" | "comments" | "texto" | "descrição" | "detalhes" => Kind::Long,
        "photo" | "image" | "picture" | "logo" | "foto" | "imagem" => Kind::Media("image"),
        "video" => Kind::Media("video"),
        "audio" => Kind::Media("audio"),
        "file" | "attachment" | "document" | "arquivo" | "anexo" | "documento" => Kind::Media("file"),
        _ => Kind::Text,
    }
}

const MONEY: [&str; 17] = [
    "preço", "valor", "custo", "salário", "orçamento", "price", "cost", "amount", "salary", "budget", "fee", "rate", "discount", "value", "balance", "payment", "paid_amount",
];

// ---------------------------------------------------------------- file, first look

/// What the file declares, before anything inside is resolved.
#[derive(Default)]
struct Draft {
    app: App,
    calcs: Vec<(Option<usize>, String, Raw, usize)>,
    bodies: Vec<Vec<Line>>,
    screens: Vec<(Parser, Vec<Line>)>,
    routes: Vec<Vec<Line>>,
    timers: Vec<Vec<Line>>,
    start: Vec<Line>,
    /// Who can run each action.
    whens: Vec<Option<Raw>>,
    rules: Vec<(usize, String, Raw, usize)>,
    states: Vec<(Raw, usize)>,
    theme: Vec<(String, Raw, usize)>,
    styles: Vec<Vec<Line>>,
    /// The styles that take values: name, names of the values and what is in it.
    made: Vec<(String, Vec<String>, Vec<Line>)>,
}

const TOP: [&str; 6] = ["app", "memory", "display", "logic", "design", "words"];

/// What goes in each block.
const INSIDE: [(&str, &[&str]); 3] = [
    ("memory", &["list", "total", "temporary"]),
    ("display", &["screen"]),
    ("logic", &["formula", "action", "start", "every", "route"]),
];

/// Takes everything out of `memory`, `display`, `logic` and `design`, checking that it is in the right one.
fn unpack(all: Vec<Line>) -> Res<Vec<Line>> {
    let first = |l: &Line| if let Some(Tok::Word(w)) = l.toks.first() { w.clone() } else { String::new() };
    let mut out = Vec::new();
    for l in all {
        let word = first(&l);
        if matches!(word.as_str(), "app" | "words") {
            out.push(l);
            continue;
        }
        if let Some((block, _)) = INSIDE.iter().find(|(_, list)| list.contains(&word.as_str())) {
            return fail(l.no, format!("\"{word}\" goes inside \"{block}\", with two more spaces."));
        }
        if ["data", "state", "function", "theme", "style"].contains(&word.as_str()) {
            return fail(l.no, format!("\"{word}\" is from rio 0.9 and before. This version has other names, and each thing has its place."));
        }
        if !TOP.contains(&word.as_str()) {
            return fail(l.no, unknown(&word, TOP.into_iter()));
        }
        if alone(&l).is_none() {
            return fail(l.no, format!("Nothing goes after \"{word}\". Write what is in it in indented lines below."));
        }
        let list = INSIDE.iter().find(|(b, _)| *b == word).map(|(_, list)| *list);
        for mut u in l.under {
            let own = first(&u);
            match list {
                Some(list) if !list.contains(&own.as_str()) => {
                    return fail(u.no, match INSIDE.iter().find(|(_, l)| l.contains(&own.as_str())) {
                        Some((right, _)) => format!("\"{own}\" goes inside \"{right}\", not \"{word}\"."),
                        None => unknown(&own, list.iter().copied()),
                    });
                }
                Some(_) => {}
                None if alone(&u) == Some("app") => u.toks = vec![Tok::Word("colors of the app".into())],
                None => u.toks.insert(0, Tok::Word("style".into())),
            }
            out.push(u);
        }
    }
    Ok(out)
}

/// The name of a setting as in CSS: `space_inside` is the padding.
fn setting_name(name: &str) -> String {
    let (time, rest) = TIMES.iter().find_map(|t| name.strip_prefix(t)?.strip_prefix('_')).map_or(("", name), |rest| name.split_at(name.len() - rest.len()));
    let rest = match rest {
        "round" => "radius".into(),
        x => x.replacen("space_inside", "padding", 1).replacen("space_outside", "margin", 1),
    };
    format!("{time}{rest}")
}

/// The language to show apps in, when they have more than one.
static TONGUE: Mutex<String> = Mutex::new(String::new());

pub fn set_tongue(tag: &str) {
    *TONGUE.lock().unwrap_or_else(|e| e.into_inner()) = tag.split(['-', '_']).next().unwrap_or("").to_lowercase();
}

pub fn parse(source: &str) -> Res<App> {
    let tongue = TONGUE.lock().unwrap_or_else(|e| e.into_inner()).clone();
    parse_in(source, &tongue)
}

/// Reads an app in one of its languages. When it doesn't have that one, it stays as it was written.
pub fn parse_in(source: &str, tongue: &str) -> Res<App> {
    let mut all = unpack(lines(source)?)?;
    let mut tongues = Vec::new();
    translate(&mut all, tongue, &mut tongues)?;
    let mut d = Draft::default();
    d.app.tongues = tongues;
    for l in &all {
        first_look(&mut d, l)?;
    }
    if d.app.name.is_empty() {
        return fail(1, "Start the file with the app name, like: app \"My Clients\"");
    }
    if d.screens.is_empty() && d.app.routes.is_empty() {
        return fail(source.lines().count().max(1), "The app needs at least one screen.");
    }
    if let (false, Some(line)) = (d.app.tongues.is_empty(), all.iter().find(|l| matches!(l.toks.first(), Some(Tok::Word(w)) if w == "words")).map(|l| l.no)) {
        let Some(own) = d.app.options.language.clone() else {
            return fail(line, "Say which language the app is written in, under \"app\", like: language: en");
        };
        if d.app.tongues.contains(&own) {
            return fail(line, format!("The app is already written in \"{own}\". Write \"words\" only for the other languages."));
        }
        let now = Some(tongue.to_string()).filter(|t| d.app.tongues.contains(t));
        d.app.tongue = now.unwrap_or_else(|| own.clone());
        d.app.tongues.insert(0, own);
    }
    d.app.options.asks = d.app.options.database && !all.iter().any(signs_in);
    relate(&mut d.app)?;
    resolve_all(d)
}

/// Whether the code has a sign in with email of its own: sign_up, or sign_in with two values.
fn signs_in(l: &Line) -> bool {
    let sym = |i: usize, s: &str| matches!(l.toks.get(i), Some(Tok::Sym(x)) if *x == s);
    let one = |i: usize| match &l.toks[i] {
        Tok::Word(w) if w == "sign_up" => sym(i + 1, "("),
        Tok::Word(w) if w == "sign_in" && sym(i + 1, "(") => {
            let mut open = 0;
            for t in &l.toks[i + 1..] {
                match t {
                    Tok::Sym("(" | "[" | "{") => open += 1,
                    Tok::Sym(")" | "]" | "}") => open -= 1,
                    Tok::Sym(",") if open == 1 => return true,
                    _ => {}
                }
                if open == 0 {
                    break;
                }
            }
            false
        }
        _ => false,
    };
    (0..l.toks.len()).any(one) || l.under.iter().any(signs_in)
}

/// Puts the texts of a language in the place of the ones in the code. They are whole texts between quotes, so a
/// name of a screen changes in every place that uses it.
fn translate(all: &mut [Line], tongue: &str, tongues: &mut Vec<String>) -> Res<()> {
    fn texts(l: &Line, out: &mut HashSet<String>) {
        out.extend(l.toks.iter().filter_map(|t| if let Tok::Str(s) = t { Some(s.clone()) } else { None }));
        l.under.iter().for_each(|u| texts(u, out));
    }
    fn change(l: &mut Line, to: &HashMap<String, String>) {
        for t in &mut l.toks {
            if let Tok::Str(s) = t {
                if let Some(new) = to.get(s) {
                    *s = new.clone();
                }
            }
        }
        l.under.iter_mut().for_each(|u| change(u, to));
    }
    let is_words = |l: &Line| matches!(l.toks.first(), Some(Tok::Word(w)) if w == "words");
    if !all.iter().any(is_words) {
        return Ok(());
    }
    let mut used = HashSet::new();
    all.iter().filter(|l| !is_words(l)).for_each(|l| texts(l, &mut used));
    let mut to = HashMap::new();
    for l in all.iter().filter(|l| is_words(l)) {
        let mut p = l.parser();
        p.next();
        let tag = p.word("a language, like pt")?;
        p.end()?;
        if tag.len() != 2 || !tag.chars().all(|c| c.is_ascii_lowercase()) {
            return fail(l.no, "Write the language with its two letters, like en, pt or es.");
        }
        if tongues.contains(&tag) {
            return fail(l.no, format!("There is already a \"words {tag}\"."));
        }
        for u in &l.under {
            let mut p = u.parser();
            let old = p.text("the text as it is in the app")?;
            p.expect(":")?;
            let new = p.text("the same text in the other language")?;
            p.end()?;
            if !used.contains(&old) {
                return fail(u.no, format!("The text \"{old}\" isn't in the app. Write it exactly as it is there."));
            }
            if tag == tongue && to.insert(old.clone(), new).is_some() {
                return fail(u.no, format!("\"{old}\" is repeated."));
            }
        }
        tongues.push(tag);
    }
    if !to.is_empty() {
        all.iter_mut().filter(|l| !is_words(l)).for_each(|l| change(l, &to));
    }
    Ok(())
}

fn settings(under: &[Line]) -> Res<Vec<(String, Raw, usize)>> {
    under.iter().map(|l| one_setting(l).map(|(name, value)| (name, value, l.no))).collect()
}

/// A line like `color: red`.
fn one_setting(l: &Line) -> Res<(String, Raw)> {
    let mut p = l.parser();
    let name = setting_name(&p.word("a setting, like color")?);
    p.expect(":")?;
    let mut value = p.setting(&name)?;
    // Several values, as in a list of fonts or shadows.
    while p.eat(",") {
        let (Raw::Str(a) | Raw::Name(a)) = value else { return fail(l.no, "Write this value in quotes.") };
        let (Raw::Str(b) | Raw::Name(b)) = p.setting(&name)? else { return fail(l.no, "Write this value in quotes.") };
        value = Raw::Str(format!("{a}, {b}"));
    }
    p.end()?;
    if let Some(u) = l.under.first() {
        return fail(u.no, "This line is indented, but it isn't inside anything that can hold it.");
    }
    Ok((name, value))
}

/// The word of a line that has only it, like `style`. A colon after it is not worth an error.
fn alone(l: &Line) -> Option<&str> {
    match l.toks.as_slice() {
        [Tok::Word(w)] | [Tok::Word(w), Tok::Sym(":")] => Some(w),
        _ => None,
    }
}

/// When the settings of a block inside `style` count.
const TIMES: [&str; 5] = ["hover", "focus", "active", "phone", "dark"];

fn first_look(d: &mut Draft, l: &Line) -> Res<()> {
    let line = l.no;
    let mut p = l.parser();
    let word = p.word("app, memory, display, logic or design")?;
    let no_children = |l: &Line| match l.under.first() {
        Some(u) => fail(u.no, "This line is indented, but it isn't inside anything that can hold it."),
        None => Ok(()),
    };
    match word.as_str() {
        "app" => {
            if !d.app.name.is_empty() {
                return fail(line, "The app already has a name.");
            }
            d.app.name = p.text("the app name")?;
            p.end()?;
            for u in &l.under {
                option(&mut d.app.options, u)?;
            }
        }
        "list" => {
            let n = p.word("a name")?;
            check_name(&n, line)?;
            p.end()?;
            if d.app.data(&n).is_some() {
                return fail(line, format!("\"{n}\" already exists."));
            }
            d.app.data.push(Data { name: n, fields: vec![], calcs: vec![], rules: vec![] });
            for u in &l.under {
                data_line(d, u)?;
            }
        }
        "total" => {
            if matches!(p.peek(), Some(Tok::Sym("="))) {
                return fail(line, "A total needs a name, which is what the screen uses. Write it like: total sales = sum(client.value)");
            }
            let n = p.word("a name")?;
            check_name(&n, line)?;
            if d.calcs.iter().any(|(of, x, ..)| of.is_none() && *x == n) {
                return fail(line, format!("\"{n}\" already exists."));
            }
            p.expect("=")?;
            let raw = p.full()?;
            p.end()?;
            no_children(l)?;
            d.calcs.push((None, n, raw, line));
        }
        "temporary" => {
            let n = p.word("a name")?;
            check_name(&n, line)?;
            if d.app.states.iter().any(|s| s.name == n) {
                return fail(line, format!("\"{n}\" already exists."));
            }
            let raw = if p.eat("=") { p.full()? } else { Raw::Name("empty".into()) };
            p.end()?;
            no_children(l)?;
            d.app.states.push(Calc { name: n, expr: Expr::Empty });
            d.states.push((raw, line));
        }
        "formula" | "action" => {
            let n = p.word("a name")?;
            check_name(&n, line)?;
            if d.app.funcs.iter().any(|f| f.name == n) || BUILTINS.iter().any(|b| b.0 == n) || FUNCS.contains(&n.as_str()) {
                return fail(line, format!("\"{n}\" already exists. Choose another name."));
            }
            let mut params = Vec::new();
            if p.eat("(") && !p.eat(")") {
                params = p.words("a name")?;
                p.expect(")")?;
            }
            let when = if word == "action" && p.eat_word("when") { Some(p.expr()?) } else { None };
            p.end()?;
            d.whens.push(when);
            for (i, x) in params.iter().enumerate() {
                check_name(x, line)?;
                if params[..i].contains(x) {
                    return fail(line, format!("\"{x}\" is repeated."));
                }
            }
            if l.under.is_empty() {
                return fail(line, format!("Write what \"{n}\" does in indented lines below it."));
            }
            d.app.funcs.push(Func { name: n, params, body: vec![], action: word == "action", line });
            d.bodies.push(l.under.clone());
        }
        "start" => {
            p.end()?;
            if !d.start.is_empty() || l.under.is_empty() {
                return fail(line, "Write what happens when the app opens in indented lines below one \"start\".");
            }
            d.start = l.under.clone();
        }
        "every" => {
            let n = match p.peek() {
                Some(Tok::Num(n)) => {
                    let n = *n;
                    p.next();
                    n
                }
                _ => 1.0,
            };
            let unit = match p.word("seconds, minutes or hours")?.as_str() {
                "second" | "seconds" => 1.0,
                "minute" | "minutes" => 60.0,
                "hour" | "hours" => 3600.0,
                "day" | "days" => 86400.0,
                other => return fail(line, unknown(other, ["seconds", "minutes", "hours", "days"].into_iter())),
            };
            p.end()?;
            d.app.timers.push(Timer { seconds: ((n * unit) as u64).max(5), body: vec![] });
            d.timers.push(l.under.clone());
        }
        "route" => {
            let method = p.word("get, post, put, patch or delete")?.to_lowercase();
            if !["get", "post", "put", "patch", "delete"].contains(&method.as_str()) {
                return fail(line, unknown(&method, ["get", "post", "put", "patch", "delete"].into_iter()));
            }
            let path = match p.peek() {
                Some(Tok::Str(_)) => p.text("the address, like /clients")?,
                _ => {
                    // Without quotes, as in /clients/:id. Two words in a row end it.
                    let mut path = String::new();
                    while let Some(t) = p.peek() {
                        if !matches!(t, Tok::Sym(_)) && !path.ends_with(|c: char| "/:-.{".contains(c)) {
                            break;
                        }
                        path.push_str(&show(t));
                        p.next();
                    }
                    path
                }
            };
            let public = p.eat_word("public");
            p.end()?;
            if !path.starts_with('/') {
                return fail(line, "The address of a route starts with \"/\".");
            }
            let path: Vec<String> = path.split('/').filter(|s| !s.is_empty()).map(String::from).collect();
            let path: Vec<String> = path
                .into_iter()
                .map(|s| s.strip_prefix('{').and_then(|s| s.strip_suffix('}')).map(|n| format!(":{n}")).unwrap_or(s))
                .collect();
            for part in path.iter().filter_map(|s| s.strip_prefix(':')) {
                check_name(part, line).or_else(|e| if part == "id" { Ok(()) } else { Err(e) })?;
            }
            d.app.routes.push(Route { method: method.to_uppercase(), path, public, body: vec![] });
            d.routes.push(l.under.clone());
        }
        "colors of the app" => {
            p.end()?;
            d.theme.extend(settings(&l.under)?);
        }
        "style" => {
            let mut n = p.word("a name")?;
            if n == "long" && p.eat_word("field") {
                n.push_str(" field");
            }
            let kind = PARTS.contains(&n.as_str()) || n == "screen";
            if !kind {
                check_name(&n, line)?;
            }
            let mut names = Vec::new();
            if !kind && p.eat("(") {
                names = p.words("a name")?;
                p.expect(")")?;
                names.iter().try_for_each(|n| check_name(n, line))?;
            }
            p.eat(":");
            p.end()?;
            if d.app.styles.iter().any(|s| s.0 == n) || d.made.iter().any(|m| m.0 == n) {
                return fail(line, format!("\"{n}\" already exists."));
            }
            if l.under.is_empty() {
                return fail(line, format!("Write how it looks in indented lines below {n}, like: color: red"));
            }
            if names.is_empty() {
                d.app.styles.push((n, vec![]));
                d.styles.push(l.under.clone());
            } else {
                d.made.push((n, names, l.under.clone()));
            }
        }
        "screen" => {
            let n = p.text("the screen name")?;
            if d.app.screens.iter().any(|s| s.name == n) {
                return fail(line, format!("There is already a screen \"{n}\"."));
            }
            let hidden = p.eat_word("hidden");
            d.app.screens.push(Screen { name: n, hidden, when: None, about: None, picture: None, look: Look::default(), nodes: vec![] });
            let mut under = l.under.clone();
            let mut wrong = Ok(());
            under.retain(|u| {
                let mine = matches!((u.toks.first(), u.toks.get(1)), (Some(Tok::Word(w)), Some(Tok::Sym(":"))) if w == "about" || w == "picture");
                if mine && wrong.is_ok() {
                    let mut p = u.parser();
                    let what = p.next();
                    p.next();
                    let s = d.app.screens.last_mut().expect("just added");
                    let place = if what == Some(Tok::Word("about".into())) { &mut s.about } else { &mut s.picture };
                    wrong = p.text("a text between quotes").and_then(|t| p.end().map(|_| *place = Some(t)));
                }
                !mine
            });
            wrong?;
            d.screens.push((p, under));
        }
        // Already read, by translate.
        "words" => {}
        other => return fail(line, unknown(other, TOP.into_iter())),
    }
    Ok(())
}

fn option(o: &mut Options, l: &Line) -> Res<()> {
    let mut p = l.parser();
    let name = p.word("a setting, like currency")?;
    p.expect(":")?;
    match name.as_str() {
        "currency" => {
            let c = p.word("a currency, like USD or BRL")?;
            if c.len() != 3 || !c.chars().all(|c| c.is_ascii_uppercase()) {
                return fail(l.no, "Write the currency with its three letters, like USD, EUR or BRL.");
            }
            o.currency = Some(c);
        }
        "secrets" => {
            for s in p.words("a name")? {
                check_name(&s, l.no)?;
                o.secrets.push(s);
            }
        }
        "connects" => loop {
            let mut host = String::new();
            while let Some(t) = p.peek().filter(|t| !matches!(t, Tok::Sym(","))) {
                host.push_str(show(t).trim_matches('"'));
                p.next();
            }
            let host = host.trim_start_matches("https://").trim_end_matches('/').to_lowercase();
            let fine = |c: char| c.is_ascii_alphanumeric() || "-.:*".contains(c);
            if host.is_empty() || !host.chars().all(fine) || host.contains("..") || (host.contains('*') && !host.starts_with("*.")) {
                return fail(l.no, "Write the addresses the app talks to, like: connects: api.example.com");
            }
            o.connects.push(host);
            if !p.eat(",") {
                break;
            }
        },
        "firebase" | "database" => {
            let database = name == "database";
            if database && p.eat_word("local") {
                return p.end();
            }
            if o.cloud.is_some() {
                return fail(l.no, "Say where the data is only once: \"database\" already connects to Firebase.");
            }
            let right = if database { "Write it like: database: firebase \"my-project\", \"AIza...\"" } else { "Write it like: firebase: \"my-project\", \"AIza...\"" };
            if database && !p.eat_word("firebase") {
                return fail(l.no, right);
            }
            let part = |p: &mut Parser| p.text("the project and the key").or_else(|_| fail(l.no, right));
            let place = part(&mut p)?;
            p.eat(",");
            let key = part(&mut p)?;
            let cloud = Cloud::new(&place, &key).or_else(|e| fail(l.no, e))?;
            o.connects.extend(cloud.hosts());
            o.cloud = Some(cloud);
            o.database = database;
        }
        "api" => {
            let Some(Tok::Num(n)) = p.next().filter(|t| matches!(t, Tok::Num(n) if *n >= 1.0 && *n <= 65535.0)) else {
                return fail(l.no, "Say the port of the API, like: api: 8080");
            };
            o.api = Some(n as u16);
            if p.eat_word("open") {
                o.network = p.eat_word("to") && p.eat_word("network");
                if !o.network {
                    return fail(l.no, "Write it like: api: 8080 open to network");
                }
            }
        }
        "language" => {
            let tag = p.word("a language, like en")?;
            if tag.len() != 2 || !tag.chars().all(|c| c.is_ascii_lowercase()) {
                return fail(l.no, "Write the language with its two letters, like en, pt or es.");
            }
            o.language = Some(tag);
        }
        "site" => {
            let at = p.text("the address of the site")?;
            if !at.starts_with("https://") || at.contains(['?', '#', '"', '<', ' ']) {
                return fail(l.no, "Write the address where the site will be, like: site: \"https://example.com\"");
            }
            o.site = Some(format!("{}/", at.trim_end_matches('/')));
        }
        "about" => o.about = Some(p.text("what the app is, in one or two sentences")?),
        "picture" => o.picture = Some(p.text("the name of a picture next to the app")?),
        other => return fail(l.no, unknown(other, ["currency", "connects", "secrets", "database", "firebase", "api", "language", "site", "about", "picture"].into_iter())),
    }
    p.end()
}

fn data_line(d: &mut Draft, l: &Line) -> Res<()> {
    let line = l.no;
    if let Some(u) = l.under.first() {
        return fail(u.no, "This line is indented too much.");
    }
    let mut p = l.parser();
    let at = d.app.data.len() - 1;
    let first = p.word("a name")?;
    if first == "allow" && matches!(p.peek(), Some(Tok::Word(_))) {
        let list = p.words("see, add, change or delete")?;
        p.expect(":")?;
        let raw = p.expr()?;
        p.end()?;
        for what in list {
            if !ALLOW.contains(&what.as_str()) {
                return fail(line, unknown(&what, ALLOW.into_iter()));
            }
            if d.rules.iter().any(|r| r.0 == at && r.1 == what) {
                return fail(line, format!("There is already a rule for \"{what}\"."));
            }
            d.rules.push((at, what, raw.clone(), line));
        }
        return Ok(());
    }
    let mut names = vec![first.clone()];
    let taken = |d: &Draft, n: &str| {
        d.app.data[at].field(n).is_some() || d.calcs.iter().any(|(of, x, ..)| *of == Some(at) && x == n)
    };
    if p.eat("=") {
        check_name(&first, line)?;
        if taken(d, &first) {
            return fail(line, format!("\"{first}\" already exists."));
        }
        let raw = p.full()?;
        p.end()?;
        d.calcs.push((Some(at), first, raw, line));
        return Ok(());
    }
    let mut stated = None;
    if p.eat(":") {
        let mut options: Vec<String> = Vec::new();
        let quoted = matches!(p.peek(), Some(Tok::Str(_)));
        loop {
            let mut words = Vec::new();
            while let Some(t @ (Tok::Word(_) | Tok::Num(_) | Tok::Str(_))) = p.peek() {
                // Quotes say where each option starts and ends.
                if quoted && !words.is_empty() {
                    break;
                }
                words.push(match t {
                    Tok::Str(s) => s.clone(),
                    t => show(t),
                });
                p.next();
            }
            if words.is_empty() {
                return fail(line, format!("Write the options of \"{first}\", in quotes, like: \"One\" \"Two\"."));
            }
            let option = words.join(" ");
            if options.contains(&option) {
                return fail(line, format!("The option \"{option}\" is repeated."));
            }
            options.push(option);
            if !p.eat(",") && !(quoted && matches!(p.peek(), Some(Tok::Str(_)))) {
                break;
            }
        }
        stated = Some(match options.as_slice() {
            [_, _, ..] if !quoted => return fail(line, format!("Write the options of \"{first}\" in quotes, like: {first}: \"{}\" \"{}\"", options[0], options[1])),
            // The list it points to may be further down, so this is checked later.
            _ if quoted => Kind::Choice(options),
            [one] if one == "yes or no" => Kind::Check,
            [one] => match (Kind::from_word(one), one.strip_prefix("many "), one.strip_prefix("one ")) {
                (Some(k), ..) => k,
                (_, Some(t), _) => Kind::Many(t.into()),
                (_, _, Some(t)) => Kind::One(t.into()),
                _ => Kind::One(one.clone()),
            },
            _ => unreachable!("each turn adds one, and two without quotes were refused"),
        });
    } else {
        while p.eat(",") {
            names.push(p.word("a name")?);
        }
    }
    p.end()?;
    for n in names {
        check_name(&n, line)?;
        // A field can be listed first and described on a later line.
        if let (Some(kind), Some(f)) = (&stated, d.app.data[at].fields.iter_mut().find(|f| f.name == n && !f.fixed)) {
            f.kind = kind.clone();
            f.fixed = true;
            continue;
        }
        if taken(d, &n) {
            return fail(line, format!("\"{n}\" already exists."));
        }
        let kind = stated.clone().unwrap_or_else(|| kind_from_name(&n));
        d.app.data[at].fields.push(Field { name: n, kind, line, fixed: stated.is_some() });
    }
    Ok(())
}

/// A field named after another data points to one of its records. Its plural is a list of them.
fn relate(app: &mut App) -> Res<()> {
    let all: Vec<String> = app.data.iter().map(|d| d.name.clone()).collect();
    for d in &mut app.data {
        for f in &mut d.fields {
            if let (true, Kind::One(target) | Kind::Many(target)) = (f.fixed, &f.kind) {
                if !all.contains(target) {
                    return fail(f.line, format!("\"{}\" needs options in quotes, or the name of another list. There is no list called \"{target}\".", f.name));
                }
            }
            if !f.fixed {
                if all.contains(&f.name) {
                    f.kind = Kind::One(f.name.clone());
                    f.fixed = true;
                } else if let Some(target) = all.iter().find(|one| is_plural(&f.name, one)) {
                    f.kind = Kind::Many(target.clone());
                    f.fixed = true;
                }
            }
        }
        if !d.fields.iter().any(|f| !matches!(f.kind, Kind::Many(_))) {
            return fail(d.fields.first().map_or(1, |f| f.line), format!("\"{}\" has nothing to fill in.", d.name));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- names, second look

type Usage = Vec<(String, String, Kind)>;

/// What is known about a value before running: a record, or a list of them.
#[derive(Debug, Clone, PartialEq)]
struct Ty {
    data: String,
    list: bool,
}

enum Layer {
    Here(String),
    Loose,
    Locals(Vec<(String, Option<Ty>)>),
}

/// What can be used in a place.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    /// Only calculations about the data.
    Calc,
    Function,
    Screen,
    Action,
}

struct Scope<'a> {
    app: &'a App,
    calcs: &'a [(Option<usize>, String)],
    line: usize,
    place: Place,
    layers: Vec<Layer>,
    usage: Usage,
    acts: Vec<Vec<Stmt>>,
    assets: BTreeSet<String>,
    /// The styles that take values, for the screens.
    made: &'a [(String, Vec<String>, Vec<Line>)],
}

impl<'a> Scope<'a> {
    fn new(app: &'a App, calcs: &'a [(Option<usize>, String)], line: usize, place: Place) -> Self {
        Scope { app, calcs, line, place, layers: vec![], usage: vec![], acts: vec![], assets: BTreeSet::new(), made: &[] }
    }

    fn has_calc(&self, data: Option<&str>, name: &str) -> bool {
        self.calcs.iter().any(|(d, n)| d.map(|d| self.app.data[d].name.as_str()) == data && n == name)
    }

    fn local(&self, name: &str) -> Option<&Option<Ty>> {
        self.layers.iter().rev().find_map(|l| match l {
            Layer::Locals(v) => v.iter().rev().find(|(n, _)| n == name).map(|(_, t)| t),
            _ => None,
        })
    }

    fn declare(&mut self, name: &str, ty: Option<Ty>) {
        if let Some(Layer::Locals(v)) = self.layers.iter_mut().rev().find(|l| matches!(l, Layer::Locals(_))) {
            match v.iter_mut().find(|(n, _)| n == name) {
                Some((_, old)) => {
                    if *old != ty {
                        *old = None
                    }
                }
                None => v.push((name.to_string(), ty)),
            }
        }
    }

    fn type_of(&self, e: &Expr) -> Option<Ty> {
        let rec = |data: &str| Some(Ty { data: data.to_string(), list: false });
        let list = |data: String| Some(Ty { data, list: true });
        let member = |data: &str, name: &str| match self.app.data(data).and_then(|d| d.field(name)).map(|f| &f.kind) {
            Some(Kind::One(t)) => rec(t),
            Some(Kind::Many(t)) => list(t.clone()),
            None if name != "id" && !self.has_calc(Some(data), name) && self.app.data(name).is_some() => rec(name),
            _ => None,
        };
        match e {
            Expr::Records(d) => list(d.clone()),
            Expr::Field(d, n) => member(d, n),
            Expr::Up(_, e) => self.type_of(e),
            Expr::Local(n) => self.local(n).cloned().flatten(),
            Expr::Query { list, .. } => self.type_of(list),
            Expr::Get(_, n, Some(d)) => member(d, n),
            Expr::At(l, _) => self.type_of(l).filter(|t| t.list).map(|t| Ty { list: false, ..t }),
            Expr::Add(d, _) => rec(d),
            Expr::Agg { func, source, item: None, .. } if func == "first" || func == "last" => {
                self.type_of(source).map(|t| Ty { list: false, ..t })
            }
            Expr::Call(f, args, _) if f == "find" => self.type_of(args.first()?).map(|t| Ty { list: false, ..t }),
            Expr::This => match self.layers.last() {
                Some(Layer::Here(d)) => rec(d),
                _ => None,
            },
            _ => None,
        }
    }

    fn many_exprs(&mut self, raws: &[Raw]) -> Res<Vec<Expr>> {
        raws.iter().map(|r| self.expr(r)).collect()
    }
    fn named(&mut self, raws: &[(String, Raw)]) -> Res<Vec<(String, Expr)>> {
        raws.iter().map(|(n, r)| Ok((n.clone(), self.expr(r)?))).collect()
    }
    fn boxed(&mut self, raw: &Raw) -> Res<Box<Expr>> {
        Ok(Box::new(self.expr(raw)?))
    }

    /// Resolves something about each item of a list.
    fn inside<T>(&mut self, ty: &Option<Ty>, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<T> {
        self.layers.push(match ty {
            Some(t) => Layer::Here(t.data.clone()),
            None => Layer::Loose,
        });
        let out = f(self);
        self.layers.pop();
        out
    }

    fn expr(&mut self, raw: &Raw) -> Res<Expr> {
        Ok(match raw {
            Raw::Num(n) => Expr::Num(*n),
            Raw::Str(s) => Expr::Text(s.clone()),
            Raw::Days(e) => Expr::Days(self.boxed(e)?),
            Raw::Not(e) => Expr::Not(self.boxed(e)?),
            Raw::Neg(e) => Expr::Neg(self.boxed(e)?),
            Raw::Name(n) => self.name(n)?,
            Raw::List(items) => Expr::List(self.many_exprs(items)?),
            Raw::Map(items) => Expr::Map(self.named(items)?),
            Raw::If(c, a, b) => Expr::If(self.boxed(c)?, self.boxed(a)?, self.boxed(b)?),
            Raw::In(left, items) => Expr::In(self.boxed(left)?, self.many_exprs(items)?),
            Raw::Within(a, b) => Expr::Within(self.boxed(a)?, self.boxed(b)?),
            Raw::At(a, b) => Expr::At(self.boxed(a)?, self.boxed(b)?),
            Raw::Part(part, inner) => {
                let inner = self.expr(inner)?;
                if let Expr::Field(d, f) = &inner {
                    self.usage.push((d.clone(), f.clone(), Kind::Date));
                }
                Expr::Part(*part, Box::new(inner))
            }
            Raw::Bin(op, a, b) => {
                let shown = [a, b].map(|r| if let Raw::Name(n) = &**r { n.clone() } else { "this".into() });
                let (a, b) = (self.expr(a)?, self.expr(b)?);
                if matches!(op, Op::Lt | Op::Gt | Op::Le | Op::Ge | Op::Sub | Op::Mul | Op::Div | Op::Rem) {
                    for (e, n) in [&a, &b].into_iter().zip(&shown) {
                        if self.type_of(e).is_some_and(|t| t.list) {
                            return fail(self.line, format!("\"{n}\" is a list. Use one value of it, like count({n})."));
                        }
                    }
                }
                for (side, other) in [(&a, &b), (&b, &a)] {
                    if let Expr::Field(d, f) = side {
                        if has_date(other) {
                            self.usage.push((d.clone(), f.clone(), Kind::Date));
                        } else if matches!(op, Op::Mul | Op::Div | Op::Rem)
                            || (!matches!(op, Op::And | Op::Or) && matches!(other, Expr::Num(_)))
                        {
                            self.usage.push((d.clone(), f.clone(), Kind::Number));
                        }
                    }
                }
                Expr::Bin(*op, Box::new(a), Box::new(b))
            }
            Raw::Get(of, name) => {
                let of = self.expr(of)?;
                let ty = self.type_of(&of);
                if let Some(t) = &ty {
                    self.member(&t.data, name)?;
                }
                Expr::Get(Box::new(of), name.clone(), ty.map(|t| t.data))
            }
            Raw::Query { list, cond, sort, limit } => {
                let list = self.expr(list)?;
                let ty = self.type_of(&list);
                let (cond, sort) = self.inside(&ty, |s| {
                    let cond = cond.as_ref().map(|c| s.boxed(c)).transpose()?;
                    let sort = match sort {
                        Some((by, down)) => Some((Box::new(s.name(by)?), *down)),
                        None => None,
                    };
                    Ok((cond, sort))
                })?;
                let limit = limit.as_ref().map(|l| self.boxed(l)).transpose()?;
                Expr::Query { list: Box::new(list), cond, sort, limit }
            }
            Raw::Add(data, values) => {
                self.needs_action("add")?;
                Expr::Add(data.clone(), self.new_values(data, values)?)
            }
            Raw::Call(f, plain, named) => return self.call(f, plain, named),
        })
    }

    fn new_values(&mut self, data: &str, values: &[(String, Raw)]) -> Res<Vec<(String, Expr)>> {
        let Some(d) = self.app.data(data) else {
            return fail(self.line, unknown(data, self.app.data.iter().map(|d| d.name.as_str())));
        };
        for (n, _) in values {
            let owner = self.many_owner(data, n);
            if !owner && !d.field(n).is_some_and(|f| !matches!(f.kind, Kind::Many(_))) {
                return fail(self.line, unknown(n, d.fields.iter().map(|f| f.name.as_str())));
            }
        }
        self.named(values)
    }

    /// Whether `owner` keeps a list of `data`.
    fn many_owner(&self, data: &str, owner: &str) -> bool {
        self.app.data(owner).is_some_and(|o| o.fields.iter().any(|f| f.kind == Kind::Many(data.to_string())))
    }

    fn member(&self, data: &str, name: &str) -> Res<()> {
        let d = self.app.data(data).expect("data exists");
        if name == "id" || d.field(name).is_some() || self.has_calc(Some(data), name) || self.many_owner(data, name) {
            return Ok(());
        }
        let calcs = self.calcs.iter().filter(|(of, _)| of.is_some_and(|i| self.app.data[i].name == data));
        let known = d.fields.iter().map(|f| f.name.as_str()).chain(calcs.map(|(_, n)| n.as_str()));
        fail(self.line, format!("{} It is not part of \"{data}\".", unknown(name, known)))
    }

    fn needs_action(&self, what: &str) -> Res<()> {
        if self.place == Place::Action {
            return Ok(());
        }
        fail(self.line, format!("\"{what}\" changes something, so it only works inside an action, a button, a route or every."))
    }

    fn call(&mut self, f: &str, plain: &[Raw], named: &[(String, Raw)]) -> Res<Expr> {
        if FUNCS.contains(&f) && plain.len() == 1 && named.is_empty() {
            return self.aggregate(f, &plain[0]);
        }
        if let Some(i) = self.app.funcs.iter().position(|x| x.name == f) {
            let func = &self.app.funcs[i];
            if func.action {
                self.needs_action(f)?;
            }
            if plain.len() + named.len() > func.params.len() {
                return fail(self.line, format!("\"{f}\" takes {} values, not {}.", func.params.len(), plain.len() + named.len()));
            }
            let mut args = self.many_exprs(plain)?;
            args.resize(func.params.len(), Expr::Empty);
            for (n, r) in named {
                match func.params.iter().position(|p| p == n) {
                    Some(at) => args[at] = self.expr(r)?,
                    None => return fail(self.line, unknown(n, func.params.iter().map(String::as_str))),
                }
            }
            return Ok(Expr::Own(i, args));
        }
        let Some((_, least, most, acts)) = BUILTINS.iter().find(|b| b.0 == f) else {
            let known = BUILTINS.iter().map(|b| b.0).chain(FUNCS).chain(self.app.funcs.iter().map(|f| f.name.as_str()));
            return fail(self.line, unknown(f, known));
        };
        if *acts {
            self.needs_action(f)?;
        }
        if plain.len() < *least || plain.len() > *most {
            return fail(self.line, format!("\"{f}\" takes {} here, not {}.", span(*least, *most), plain.len()));
        }
        for (n, _) in named {
            let known = match f {
                "cloud_list" => &LIST_NAMES[..],
                f if NETWORK.contains(&f) => &NETWORK_NAMES[..],
                _ => &[],
            };
            if !known.contains(&n.as_str()) {
                return fail(self.line, unknown(n, known.iter().copied()));
            }
        }
        if NETWORK.contains(&f) && self.app.options.connects.is_empty() {
            return fail(self.line, "Say which addresses the app talks to, in a line under app, like: connects: api.example.com");
        }
        let online = f.starts_with("cloud_") || matches!(f, "sign_up" | "reset_password") || (f == "sign_in" && plain.len() == 2);
        if online && self.app.options.cloud.is_none() {
            return fail(self.line, "Say where the accounts and the data are, in a line under app, like: firebase: \"my-project\", \"AIza...\"");
        }
        Ok(Expr::Call(f.to_string(), self.many_exprs(plain)?, self.named(named)?))
    }

    fn aggregate(&mut self, func: &str, raw: &Raw) -> Res<Expr> {
        let (list, cond, rest) = match raw {
            Raw::Query { list, cond, sort, limit } => (&**list, cond.as_deref(), sort.is_some() || limit.is_some()),
            other => (other, None, false),
        };
        // `sum(client.value where open)`: the filter is about the client, not about the value.
        let (base, item) = match list {
            Raw::Get(of, name) if !rest => (&**of, Some(name)),
            _ => (list, None),
        };
        let source = self.expr(base)?;
        let ty = self.type_of(&source);
        // `sum(order.lines)`, where the order is one and its lines are the list.
        if let (Some(Ty { list: false, .. }), Some(_)) = (&ty, item) {
            let source = self.expr(list)?;
            let ty = self.type_of(&source);
            let cond = match cond {
                Some(c) => Some(self.inside(&ty, |s| s.boxed(c))?),
                None => None,
            };
            return Ok(Expr::Agg { func: func.into(), source: Box::new(source), item: None, cond });
        }
        if rest {
            let source = self.expr(raw)?;
            return Ok(Expr::Agg { func: func.into(), source: Box::new(source), item: None, cond: None });
        }
        if let (Some(t), None, "sum" | "average" | "min" | "max") = (&ty, item, func) {
            let first = &self.app.data(&t.data).expect("data exists").fields[0].name;
            let shown = match base {
                Raw::Name(n) => n.as_str(),
                _ => "it",
            };
            return fail(self.line, format!("Say what to use from \"{shown}\", like: {func}({shown}.{first})"));
        }
        if let (Some(t), Some(name)) = (&ty, item) {
            self.member(&t.data, name)?;
        }
        let (item, cond) = self.inside(&ty, |s| {
            let item = item.map(|n| s.name(n).map(Box::new)).transpose()?;
            let cond = cond.map(|c| s.boxed(c)).transpose()?;
            Ok((item, cond))
        })?;
        if let (Some(Expr::Field(d, f)), "sum" | "average") = (item.as_deref(), func) {
            self.usage.push((d.clone(), f.clone(), Kind::Number));
        }
        Ok(Expr::Agg { func: func.into(), source: Box::new(source), item, cond })
    }

    fn name(&mut self, n: &str) -> Res<Expr> {
        match n {
            "empty" => return Ok(Expr::Empty),
            "yes" | "true" | "True" => return Ok(Expr::Bool(true)),
            "no" | "false" | "False" => return Ok(Expr::Bool(false)),
            "this" if self.layers.iter().any(|l| !matches!(l, Layer::Locals(_))) => return Ok(Expr::This),
            _ => {}
        }
        // From the inside out: each `where` looks first at the record it is about.
        let mut up = 0;
        let mut loose = 0;
        let lift = |up: usize, e: Expr| if up == 0 { e } else { Expr::Up(up, Box::new(e)) };
        let mut found = None;
        for l in self.layers.iter().rev() {
            match l {
                Layer::Locals(v) => {
                    if v.iter().any(|(x, _)| x == n) {
                        found = Some(Expr::Local(n.into()));
                    }
                }
                Layer::Here(d) => {
                    let field = self.app.data(d).is_some_and(|d| d.field(n).is_some());
                    if field {
                        found = Some(lift(up, Expr::Field(d.clone(), n.into())));
                    } else if n == "id" {
                        found = Some(lift(up, Expr::Get(Box::new(Expr::This), n.into(), Some(d.clone()))));
                    } else if self.has_calc(Some(d), n) {
                        found = Some(lift(up, Expr::Calc(d.clone(), n.into())));
                    } else if self.many_owner(d, n) {
                        found = Some(lift(up, Expr::Get(Box::new(Expr::This), n.into(), Some(d.clone()))));
                    }
                    up += 1;
                }
                Layer::Loose => {
                    loose += 1;
                    up += 1;
                }
            }
            if found.is_some() {
                break;
            }
        }
        let found = found.or_else(|| self.outside(n));
        if loose > 0 {
            return Ok(Expr::Loose(n.into(), found.map(Box::new)));
        }
        if let Some(e) = found {
            return Ok(e);
        }
        // What the app calls that way comes first.
        match n {
            "today" => return Ok(Expr::Today),
            "now" => return Ok(Expr::Now),
            _ => {}
        }
        if self.app.options.secrets.iter().any(|s| s == n) {
            return fail(self.line, format!("\"{n}\" is a secret, so it only works inside an action, a route or every."));
        }
        if self.app.states.iter().any(|s| s.name == n) {
            return fail(self.line, format!("\"{n}\" is temporary, from the screen. Pass it as a value to use it here."));
        }
        if self.options().any(|o| o == n) {
            return fail(self.line, format!("\"{n}\" is an option, so it goes in quotes."));
        }
        let mut known: BTreeSet<&str> = BTreeSet::new();
        known.extend(["today", "now", "empty", "yes", "no"]);
        for l in &self.layers {
            match l {
                Layer::Here(d) => {
                    known.extend(self.app.data(d).expect("data exists").fields.iter().map(|f| f.name.as_str()));
                    let of = |i: &usize| self.app.data[*i].name == *d;
                    known.extend(self.calcs.iter().filter(|(x, _)| x.as_ref().is_some_and(of)).map(|(_, n)| n.as_str()));
                }
                Layer::Locals(v) => known.extend(v.iter().map(|(n, _)| n.as_str())),
                Layer::Loose => {}
            }
        }
        known.extend(self.calcs.iter().filter(|(d, _)| d.is_none()).map(|(_, n)| n.as_str()));
        known.extend(self.app.data.iter().map(|d| d.name.as_str()));
        if self.place != Place::Calc {
            known.extend(self.app.states.iter().map(|s| s.name.as_str()));
        }
        fail(self.line, unknown(n, known.into_iter()))
    }

    fn options(&self) -> impl Iterator<Item = &'a String> {
        self.app.data.iter().flat_map(|d| &d.fields).filter_map(|f| match &f.kind {
            Kind::Choice(o) => Some(o),
            _ => None,
        }).flatten()
    }

    /// Names that don't depend on a record.
    fn outside(&self, n: &str) -> Option<Expr> {
        if self.place != Place::Calc && self.app.states.iter().any(|s| s.name == n) {
            return Some(Expr::State(n.into()));
        }
        if self.has_calc(None, n) {
            return Some(Expr::Total(n.into()));
        }
        if self.place == Place::Action && self.app.options.secrets.iter().any(|s| s == n) {
            return Some(Expr::Secret(n.into()));
        }
        if self.app.data(n).is_some() {
            return Some(Expr::Records(n.into()));
        }
        None
    }

    // ------------------------------------------------------------ statements

    fn block(&mut self, under: &[Line]) -> Res<Vec<Stmt>> {
        let mut out: Vec<Stmt> = Vec::new();
        for l in under {
            self.line = l.no;
            let mut p = l.parser();
            let elif = p.eat_word("elif");
            if elif || p.eat_word("else") {
                let last = out.last_mut().map(|s| &mut s.what);
                let Some(Do::If(branches, other)) = last.filter(|w| matches!(w, Do::If(_, o) if o.is_empty())) else {
                    return fail(l.no, "This \"else\" has no \"if\" above it.");
                };
                if elif || p.eat_word("if") {
                    let cond = p.expr()?;
                    p.end()?;
                    let cond = self.expr(&cond)?;
                    branches.push((cond, self.block(&l.under)?));
                } else {
                    p.end()?;
                    *other = self.block(&l.under)?;
                    if other.is_empty() {
                        return fail(l.no, "Write what to do in indented lines below.");
                    }
                }
                continue;
            }
            if p.is_word("otherwise") {
                p.next();
                let Some(Do::Try(_, name, other)) = out.last_mut().map(|s| &mut s.what) else {
                    return fail(l.no, "This \"otherwise\" has no \"try\" above it.");
                };
                if !p.done() {
                    let n = p.word("a name for the problem")?;
                    check_name(&n, l.no)?;
                    self.declare(&n, None);
                    *name = Some(n);
                }
                p.end()?;
                *other = self.block(&l.under)?;
                continue;
            }
            let what = self.statement(&mut p, l)?;
            out.push(Stmt { line: l.no, what });
        }
        Ok(out)
    }

    fn statement(&mut self, p: &mut Parser, l: &Line) -> Res<Do> {
        let line = l.no;
        let body = |s: &mut Self| {
            if l.under.is_empty() {
                return fail(line, "Write what to do in indented lines below.");
            }
            s.block(&l.under)
        };
        let next_is = |p: &Parser, syms: &[&str]| matches!(p.peek_at(1), Some(Tok::Sym(s)) if syms.contains(s));
        let word = match p.peek() {
            // `show = 1` and `open.name = 2` are about something called that way.
            Some(Tok::Word(w)) if !next_is(p, &["=", ".", "["]) => w.clone(),
            _ => String::new(),
        };
        if matches!(p.peek(), Some(Tok::Word(w)) if w == "result") && !p.gives()
            && !(next_is(p, &["("]) && self.app.funcs.iter().any(|f| f.name == "result"))
        {
            p.next();
            let what = Do::Return(if p.done() { None } else { Some(self.full(p)?) });
            p.end()?;
            if let Some(u) = l.under.first() {
                return fail(u.no, "This line is indented, but nothing above it can hold it.");
            }
            return Ok(what);
        }
        if PARTS.contains(&word.as_str()) && (next_is(p, &[":"]) || p.peek_at(1).is_none()) {
            return fail(line, format!("\"{word}\" is a part of a screen, so it can't be inside an action or a formula. Put it under a screen."));
        }
        let what = match word.as_str() {
            "if" => {
                p.next();
                let cond = p.expr()?;
                p.end()?;
                let cond = self.expr(&cond)?;
                return Ok(Do::If(vec![(cond, body(self)?)], vec![]));
            }
            "while" => {
                p.next();
                let cond = p.expr()?;
                p.end()?;
                let cond = self.expr(&cond)?;
                return Ok(Do::While(cond, body(self)?));
            }
            "for" => {
                let (name, list) = self.for_each(p)?;
                return Ok(Do::For(name, list, body(self)?));
            }
            "try" => {
                p.next();
                p.end()?;
                return Ok(Do::Try(body(self)?, None, vec![]));
            }
            "break" => {
                p.next();
                Do::Break
            }
            "continue" => {
                p.next();
                Do::Continue
            }
            "return" => return fail(line, "What a formula gives comes after result, like: result price * 2"),
            "delete" | "show" | "log" | "stop" | "open" | "go" => {
                p.next();
                self.needs_action(&word)?;
                match word.as_str() {
                    "delete" => Do::Delete(self.full(p)?),
                    "show" => Do::Show(self.full(p)?),
                    "log" => Do::Log(self.full(p)?),
                    "stop" => Do::Stop(self.full(p)?),
                    "go" => {
                        let name = p.text("the name of a screen")?;
                        if !self.app.screens.iter().any(|s| s.name == name) {
                            return fail(line, unknown(&name, self.app.screens.iter().map(|s| s.name.as_str())));
                        }
                        Do::Go(name)
                    }
                    _ if p.eat_word("new") => match p.postfix()? {
                        Raw::Name(d) => {
                            let named = p.with()?;
                            Do::OpenNew(d.clone(), self.new_values(&d, &named)?)
                        }
                        Raw::Call(d, plain, named) if plain.is_empty() => Do::OpenNew(d.clone(), self.new_values(&d, &named)?),
                        _ => return fail(line, "Write it like: open new client"),
                    },
                    _ => Do::Open(self.full(p)?),
                }
            }
            _ => {
                let gives = p.gives();
                let left = if gives { p.postfix()? } else { p.full()? };
                if gives {
                    let op = [("+", Op::Add), ("-", Op::Sub), ("*", Op::Mul), ("/", Op::Div)].into_iter().find(|(s, _)| p.eat(s));
                    p.expect("=")?;
                    let value = match op {
                        Some((_, op)) => {
                            let more = Raw::Bin(op, Box::new(left.clone()), Box::new(p.full()?));
                            self.expr(&more)?
                        }
                        None => self.full(p)?,
                    };
                    let place = match &left {
                        Raw::Name(n) => self.target(n, &value)?,
                        Raw::Get(..) | Raw::At(..) => self.expr(&left)?,
                        _ => return fail(line, "Only a name can receive a value."),
                    };
                    self.can_change(&place)?;
                    Do::Set(place, value)
                } else {
                    let e = self.expr(&left)?;
                    if !matches!(e, Expr::Own(..) | Expr::Call(..) | Expr::Add(..)) {
                        return fail(line, "This line calculates something but does nothing with it.");
                    }
                    Do::Run(e)
                }
            }
        };
        p.end()?;
        if let Some(u) = l.under.first() {
            return fail(u.no, "This line is indented, but nothing above it can hold it.");
        }
        Ok(what)
    }

    fn full(&mut self, p: &mut Parser) -> Res<Expr> {
        let raw = p.full()?;
        self.expr(&raw)
    }

    fn for_each(&mut self, p: &mut Parser) -> Res<(String, Expr)> {
        p.next();
        // `for each client in clients`. Without the word it works too.
        if p.is_word("each") && !matches!(p.peek_at(1), Some(Tok::Word(w)) if w == "in") {
            p.next();
        }
        let name = p.word("a name for each item")?;
        check_name(&name, self.line)?;
        if !p.eat_word("in") {
            return fail(self.line, "Write it like: for each item in items");
        }
        let list = self.full(p)?;
        p.end()?;
        let ty = self.type_of(&list).filter(|t| t.list).map(|t| Ty { list: false, ..t });
        self.declare(&name, ty);
        Ok((name, list))
    }

    /// Where `name = value` goes: a state of the screen, or a name of its own.
    fn target(&mut self, n: &str, value: &Expr) -> Res<Expr> {
        let stateful = matches!(self.place, Place::Action | Place::Screen);
        if self.local(n).is_none() && stateful && self.app.states.iter().any(|s| s.name == n) {
            return Ok(Expr::State(n.into()));
        }
        if self.local(n).is_none() && self.app.states.iter().any(|s| s.name == n) {
            return fail(self.line, format!("\"{n}\" is temporary, and only an action can change it. Write \"action\" instead of \"formula\"."));
        }
        check_name(n, self.line)?;
        let ty = self.type_of(value);
        self.declare(n, ty);
        Ok(Expr::Local(n.into()))
    }

    fn can_change(&self, place: &Expr) -> Res<()> {
        match place {
            Expr::Local(_) | Expr::State(_) => Ok(()),
            Expr::Get(of, name, Some(data)) => {
                self.needs_action("=")?;
                match self.app.data(data).and_then(|d| d.field(name)) {
                    Some(Field { kind: Kind::Many(_), .. }) => {
                        fail(self.line, format!("\"{name}\" is a list. Add to it with add, or remove with delete."))
                    }
                    None => fail(self.line, format!("\"{name}\" is calculated, so it can't be changed.")),
                    _ => match self.type_of(of) {
                        Some(Ty { list: true, .. }) => fail(self.line, "Change one record at a time, with for each."),
                        _ => Ok(()),
                    },
                }
            }
            Expr::Get(of, _, None) | Expr::At(of, _) => match **of {
                Expr::Own(..) | Expr::Call(..) => fail(self.line, "Only a name can receive a value."),
                _ => Ok(()),
            },
            _ => fail(self.line, "Only a name can receive a value."),
        }
    }

    // ------------------------------------------------------------ screens

    /// `as big, red with gap: 10 do save()`, in the end of a part of a screen.
    /// `as card, chosen if x == y`: names from `design`. What `design` says about every part of this kind comes first.
    fn look(&mut self, p: &mut Parser, kind: &str) -> Res<Look> {
        let mut look = Look::default();
        if self.app.styles.iter().any(|s| s.0 == kind) {
            look.0.push((Style::Named(kind.into()), None));
        }
        if p.is_word("with") {
            return fail(self.line, "How it looks goes in design. Give it a name there, and write it here with as, like: text: \"Hi\" as note");
        }
        if !p.eat_word("as") {
            return Ok(look);
        }
        loop {
            let style = self.named_style(p)?;
            // `as mine if sent else theirs`
            if p.eat_word("if") {
                let raw = p.expr()?;
                let cond = self.expr(&raw)?;
                if p.eat_word("else") {
                    look.0.push((self.named_style(p)?, Some(Expr::Not(Box::new(cond.clone())))));
                }
                look.0.push((style, Some(cond)));
            } else {
                look.0.push((style, None));
            }
            if !p.eat(",") && !matches!(p.peek(), Some(Tok::Word(w)) if w != "do" && w != "with") {
                return Ok(look);
            }
        }
    }

    fn named_style(&mut self, p: &mut Parser) -> Res<Style> {
        let line = self.line;
        let n = p.word("a name from design")?;
        let given = p.pieces()?;
        if let Some((_, names, inside)) = self.made.iter().find(|m| m.0 == n) {
            if names.len() != given.len() {
                return fail(line, format!("\"{n}\" takes {}, not {}.", span(names.len(), names.len()), given.len()));
            }
            // Each name gives its place to what was written here.
            fn put(l: &Line, names: &[String], given: &[Vec<Tok>]) -> Line {
                let mut toks = Vec::new();
                for (i, t) in l.toks.iter().enumerate() {
                    let setting = matches!(l.toks.get(i + 1), Some(Tok::Sym(":"))) || (i > 0 && matches!(l.toks[i - 1], Tok::Sym(".")));
                    match names.iter().position(|n| matches!(t, Tok::Word(w) if w == n)) {
                        Some(at) if !setting => {
                            toks.push(Tok::Sym("("));
                            toks.extend(given[at].iter().cloned());
                            toks.push(Tok::Sym(")"));
                        }
                        _ => toks.push(t.clone()),
                    }
                }
                Line { no: l.no, toks, under: l.under.iter().map(|u| put(u, names, given)).collect() }
            }
            let inside: Vec<Line> = inside.iter().map(|l| put(l, names, &given)).collect();
            let made = self.own_settings(&inside, "")?;
            self.line = line;
            return Ok(Style::Made(made));
        }
        let known = || self.app.styles.iter().map(|x| x.0.as_str()).filter(|n| !PARTS.contains(n) && *n != "screen").chain(self.made.iter().map(|m| m.0.as_str()));
        if !known().any(|x| x == n) {
            return fail(line, unknown(&n, known()));
        }
        if !given.is_empty() {
            return fail(line, format!("\"{n}\" takes no values. In design, write the names of the values after it, like: {n}(size)"));
        }
        Ok(Style::Named(n))
    }

    fn own_settings(&mut self, under: &[Line], time: &str) -> Res<Vec<Setting>> {
        let mut out = Vec::new();
        for l in under {
            self.line = l.no;
            let mut p = l.parser();
            if let Some(w) = alone(l).filter(|w| TIMES.contains(w)) {
                if !time.is_empty() {
                    return fail(l.no, format!("\"{w}\" can't be inside \"{}\". Put it outside of it.", time.trim_end_matches('_')));
                }
                if l.under.is_empty() {
                    return fail(l.no, format!("Write how it looks in indented lines below {w}, like: color: red"));
                }
                out.append(&mut self.own_settings(&l.under, &format!("{w}_"))?);
            } else if p.eat_word("if") {
                let raw = p.expr()?;
                p.end()?;
                out.push(Setting::If(vec![(self.expr(&raw)?, self.own_settings(&l.under, time)?)], vec![]));
            } else if p.eat_word("else") {
                let cond = if p.eat_word("if") { Some(p.expr()?) } else { None };
                p.end()?;
                let cond = cond.map(|raw| self.expr(&raw)).transpose()?;
                let inner = self.own_settings(&l.under, time)?;
                let Some(Setting::If(branches, other)) = out.last_mut().filter(|s| matches!(s, Setting::If(_, o) if o.is_empty())) else {
                    return fail(l.no, "This \"else\" has no \"if\" above it.");
                };
                match cond {
                    Some(c) => branches.push((c, inner)),
                    None => *other = inner,
                }
            } else {
                let (name, raw) = one_setting(l)?;
                out.push(Setting::Is(format!("{time}{name}"), self.setting(&raw)?));
            }
        }
        Ok(out)
    }

    /// The value of a setting. Words like `red` and `center` don't need quotes.
    fn setting(&mut self, raw: &Raw) -> Res<Expr> {
        let e = match raw {
            Raw::Name(n) => self.name(n).unwrap_or_else(|_| Expr::Text(n.replace('_', "-"))),
            Raw::If(c, a, b) => Expr::If(self.boxed(c)?, Box::new(self.setting(a)?), Box::new(self.setting(b)?)),
            raw => self.expr(raw)?,
        };
        if let Expr::Text(t) = &e {
            self.asset(t);
        }
        Ok(e)
    }

    /// Remembers files that sit next to the app, so they can go with it.
    fn asset(&mut self, text: &str) {
        const KNOWN: [&str; 20] = [
            "png", "jpg", "jpeg", "gif", "webp", "avif", "svg", "ico", "mp4", "webm", "mov", "mp3", "wav", "ogg", "m4a",
            "flac", "woff", "woff2", "ttf", "otf",
        ];
        let kind = text.rsplit_once('.').map(|(_, k)| k.to_lowercase());
        let safe = !text.contains("..") && !text.contains(':') && !text.contains('\\') && !text.starts_with('/');
        if safe && kind.is_some_and(|k| KNOWN.contains(&k.as_str())) {
            self.assets.insert(text.to_string());
        }
    }

    fn act(&mut self, body: Vec<Stmt>) -> Option<usize> {
        self.acts.push(body);
        Some(self.acts.len() - 1)
    }

    /// Runs `f` where things can be changed, as inside a button.
    fn acting<T>(&mut self, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<T> {
        let before = std::mem::replace(&mut self.place, Place::Action);
        self.layers.push(Layer::Locals(vec![]));
        let out = f(self);
        self.layers.pop();
        self.place = before;
        out
    }

    fn nodes(&mut self, under: &[Line]) -> Res<Vec<Node>> {
        let mut out: Vec<Node> = Vec::new();
        for l in under {
            self.line = l.no;
            let mut p = l.parser();
            if p.is_word("else") {
                p.next();
                let last = out.last_mut().map(|n| &mut n.what);
                let Some(What::If(branches, other)) = last.filter(|w| matches!(w, What::If(_, o) if o.is_empty())) else {
                    return fail(l.no, "This \"else\" has no \"if\" above it.");
                };
                if p.eat_word("if") {
                    let raw = p.expr()?;
                    p.end()?;
                    let cond = self.expr(&raw)?;
                    branches.push((cond, self.nodes(&l.under)?));
                } else {
                    p.end()?;
                    *other = self.nodes(&l.under)?;
                }
                continue;
            }
            if let Some(Tok::Word(w)) = p.peek().filter(|t| matches!(t, Tok::Word(w) if ["show", "search", "highlight", "sort", "click"].contains(&w.as_str()))) {
                return fail(l.no, format!("Put \"{w}\" inside a table or cards, with two more spaces."));
            }
            out.push(self.node(p, l)?);
        }
        Ok(out)
    }

    fn node(&mut self, mut p: Parser, l: &Line) -> Res<Node> {
        let line = l.no;
        let mut word = p.word("a part of the screen, like text or table")?;
        if word == "long" && p.eat_word("field") {
            word.push_str(" field");
        }
        let mut under = Vec::new();
        let mut holds = false;
        let colon = matches!(word.as_str(), "if" | "for") || p.eat(":");
        // The colon is how it is written, but leaving it out is not worth an error.
        let needs = |p: &Parser| -> Res<()> {
            if !p.done() {
                return Ok(());
            }
            fail(line, format!("Write what goes in it after a colon, like: {word}: ..."))
        };
        let what = match word.as_str() {
            "if" => {
                let raw = p.expr()?;
                p.end()?;
                let cond = self.expr(&raw)?;
                let inner = self.nodes(&l.under)?;
                return Ok(Node { line, what: What::If(vec![(cond, inner)], vec![]), look: Look::default(), act: None, under });
            }
            "for" => {
                p = l.parser();
                self.layers.push(Layer::Locals(vec![]));
                let made = self.for_each(&mut p).and_then(|(n, list)| Ok((n, list, self.nodes(&l.under)?)));
                self.layers.pop();
                let (name, list, under) = made?;
                return Ok(Node { line, what: What::For(name, list), look: Look::default(), act: None, under });
            }
            "text" | "title" | "subtitle" | "code" | "markdown" => {
                needs(&p)?;
                let tag = match word.as_str() {
                    "title" => "title",
                    "subtitle" => "subtitle",
                    "code" => "code",
                    "markdown" => "markdown",
                    _ => "text",
                };
                What::Text(tag, self.full(&mut p)?)
            }
            "frame" => {
                needs(&p)?;
                What::Media("frame", self.full(&mut p)?)
            }
            "languages" => What::Switch("languages"),
            "dark_switch" => What::Switch("dark"),
            "image" | "video" | "audio" => {
                needs(&p)?;
                let e = self.full(&mut p)?;
                if let Expr::Text(t) = &e {
                    self.asset(t);
                }
                What::Media(Kind::from_word(&word).map_or("image", |k| k.name()), e)
            }
            "link" => {
                needs(&p)?;
                let text = self.full(&mut p)?;
                let to = if p.eat_word("to") { self.full(&mut p)? } else { text.clone() };
                What::Link(text, to)
            }
            "button" => {
                needs(&p)?;
                What::Button(self.full(&mut p)?)
            }
            "field" | "long field" | "checkbox" | "choice" | "upload" => {
                needs(&p)?;
                let kind = match word.as_str() {
                    "long field" => "area",
                    "checkbox" => "check",
                    "choice" => "select",
                    "upload" => "upload",
                    _ => "input",
                };
                let raw = p.postfix()?;
                let place = self.expr(&raw)?;
                if !is_state(&place) {
                    return fail(line, format!("\"{word}\" needs a temporary value to keep what is filled in. Create it at the start of a line, like: temporary search = \"\""));
                }
                let from = if p.eat_word("from") { Some(self.full(&mut p)?) } else { None };
                let hint = if p.eat(",") || p.eat_word("hint") || matches!(p.peek(), Some(Tok::Str(_))) { Some(self.full(&mut p)?) } else { None };
                if kind == "select" && from.is_none() {
                    return fail(line, "Say what can be chosen, like: choice: size from [\"Small\", \"Large\"]");
                }
                What::Input { kind, place, hint, from }
            }
            "row" | "column" | "box" | "divider" | "space" => {
                holds = !matches!(word.as_str(), "divider" | "space");
                What::Layout(match word.as_str() {
                    "row" => "row",
                    "column" => "column",
                    "box" => "box",
                    "divider" => "divider",
                    _ => "space",
                })
            }
            "grid" => {
                holds = true;
                What::Grid(if colon || matches!(p.peek(), Some(Tok::Num(_) | Tok::Str(_))) { Some(self.full(&mut p)?) } else { None })
            }
            "popup" => {
                needs(&p)?;
                holds = true;
                let raw = p.postfix()?;
                let place = self.expr(&raw)?;
                if !is_state(&place) {
                    return fail(line, "\"popup\" needs a temporary value that says when it is open, like: temporary adding = no");
                }
                What::Dialog(place, if p.eat(",") || matches!(p.peek(), Some(Tok::Str(_))) { Some(self.full(&mut p)?) } else { None })
            }
            "form" => {
                needs(&p)?;
                match p.peek() {
                    Some(Tok::Word(w)) if self.local(w).is_none() && self.app.data(w).is_some() => {
                        What::FormNew(p.word("a list")?)
                    }
                    _ => What::FormOf(self.full(&mut p)?),
                }
            }
            "number" => {
                needs(&p)?;
                let first = p.full()?;
                if p.eat(",") || p.eat(":") || (matches!(first, Raw::Str(_)) && !p.done() && !p.is_word("as") && !p.is_word("do")) {
                    What::Number(self.expr(&first)?, self.full(&mut p)?)
                } else if let Raw::Name(n) = &first {
                    if !self.has_calc(None, n) && self.outside(n).is_none() && self.local(n).is_none() {
                        let known = self.calcs.iter().filter(|(d, _)| d.is_none()).map(|(_, n)| n.as_str());
                        return fail(line, unknown(n, known));
                    }
                    What::Number(Expr::Text(label(n)), self.name(n)?)
                } else {
                    return fail(line, "Say what the number is, like: number: \"Open orders\", count(order where open)");
                }
            }
            "chart" => {
                needs(&p)?;
                self.chart(&mut p)?
            }
            "table" | "cards" | "board" | "calendar" => {
                needs(&p)?;
                self.records(&word, &mut p)?
            }
            other => return fail(line, unknown(other, PARTS.into_iter())),
        };
        let look = self.look(&mut p, &word)?;
        let inside = &l.under;
        let mut act = None;
        if p.eat_word("do") {
            let bare = Line { no: line, toks: vec![], under: vec![] };
            let body = self.acting(|s| Ok(vec![Stmt { line, what: s.statement(&mut p, &bare)? }]))?;
            act = self.act(body);
        }
        p.end()?;
        if matches!(what, What::Button(_)) {
            if !inside.is_empty() {
                let body = self.acting(|s| s.block(&inside))?;
                act = self.act(body);
            }
            if act.is_none() {
                return fail(line, "Say what the button does, in indented lines below it or with do, like: button: \"Save\" do save()");
            }
        } else if holds {
            under = self.nodes(inside)?;
        } else if matches!(what, What::Records(_) | What::Rows { .. }) {
            // What is said about a table goes inside it.
            let mut n = Node { line, what, look, act, under };
            for u in inside {
                self.line = u.no;
                let mut p = u.parser();
                let w = p.word("show, search, sort, highlight or click")?;
                if !["show", "search", "sort", "highlight", "click"].contains(&w.as_str()) {
                    return fail(u.no, unknown(&w, ["show", "search", "sort", "highlight", "click"].into_iter()));
                }
                if let Some(x) = u.under.first() {
                    return fail(x.no, "This line is indented too much.");
                }
                self.view_line(&w, p, Some(&mut n))?;
            }
            return Ok(n);
        } else if let Some(u) = inside.first() {
            return fail(u.no, format!("\"{word}\" can't hold other parts. Use row, column, box or grid."));
        }
        Ok(Node { line, what, look, act, under })
    }

    fn chart(&mut self, p: &mut Parser) -> Res<What> {
        let example = "Write a chart like: chart: sum(expense.amount) by category";
        let line = self.line;
        let raw = p.expr()?;
        if !p.eat_word("by") {
            return fail(line, example);
        }
        let by = p.expr()?;
        let value = self.expr(&raw)?;
        let Expr::Agg { func, source, item, .. } = &value else { return fail(line, example) };
        let ty = self.type_of(source);
        let group = self.inside(&ty, |s| s.expr(&by))?;
        let by_name = match (&by, &group) {
            (_, Expr::Part(Part::Month, _)) => "month".into(),
            (_, Expr::Part(Part::Year, _)) => "year".into(),
            (Raw::Name(n), _) | (Raw::Get(_, n), _) => n.clone(),
            _ => return fail(line, "Split a chart by a name, a month or a year."),
        };
        let what = item.as_deref().map(|i| match i {
            Expr::Field(_, n) | Expr::Calc(_, n) | Expr::Loose(n, _) => n.clone(),
            _ => "value".into(),
        });
        let title = match what {
            Some(what) if func == "sum" => what,
            Some(what) => format!("{func} {what}"),
            None => plural(ty.as_ref().map_or("item", |t| &t.data)),
        };
        Ok(What::Chart { value, by: group, title, by_name })
    }

    fn records(&mut self, word: &str, p: &mut Parser) -> Res<What> {
        let line = self.line;
        // `table: next_days()`: a list made by a function.
        let own = matches!(p.peek(), Some(Tok::Word(w)) if self.app.data(w).is_some() || self.local(w).is_some() || self.app.states.iter().any(|s| s.name == *w));
        let made = !own
            && matches!(p.peek_at(1), Some(Tok::Sym("(")))
            && matches!(p.peek(), Some(Tok::Word(w)) if self.app.funcs.iter().any(|f| f.name == *w) || BUILTINS.iter().any(|b| b.0 == w));
        let n = if made { String::new() } else { p.word("the name of a list")? };
        let columns = |s: &mut Self, p: &mut Parser, data: Option<&str>| -> Res<Vec<String>> {
            if matches!(p.peek(), Some(Tok::Sym("("))) {
                return fail(s.line, "Say what shows in a line inside it, like: show: name phone");
            }
            let shown = |f: &&Field| !matches!(f.kind, Kind::Many(_));
            let all = data.and_then(|d| s.app.data(d)).map(|d| d.fields.iter().filter(shown).map(|f| f.name.clone()).collect());
            Ok(all.unwrap_or_default())
        };
        if made {
            if !matches!(word, "table" | "cards") {
                return fail(line, format!("\"{word}\" only shows records of a list. Use table or cards."));
            }
            let raw = p.postfix()?;
            let list = self.expr(&raw)?;
            return Ok(What::Rows { list, cards: word == "cards", columns: columns(self, p, None)? });
        }
        if self.app.data(&n).is_none() || self.local(&n).is_some() {
            // Not stored here: a list that came from somewhere else.
            if self.local(&n).is_none() && !self.app.states.iter().any(|s| s.name == n) {
                let known = self.app.data.iter().map(|d| d.name.as_str()).chain(self.app.states.iter().map(|s| s.name.as_str()));
                return fail(line, unknown(&n, known));
            }
            let mut list = self.name(&n)?;
            while p.eat(".") {
                list = Expr::Get(Box::new(list), p.word("a name after \".\"")?, None);
            }
            if !matches!(word, "table" | "cards") {
                return fail(line, format!("\"{word}\" only shows records of a list. Use table or cards."));
            }
            return Ok(What::Rows { list, cards: word == "cards", columns: columns(self, p, None)? });
        }
        let columns = columns(self, p, Some(&n))?;
        let d = self.app.data(&n).expect("data exists");
        let shape = match word {
            "table" => Shape::Table,
            "cards" => Shape::Cards,
            _ => {
                let example = if word == "board" { "stage" } else { "date" };
                if !p.eat_word("by") {
                    return fail(line, format!("Say how to split it, like: {word}: {n} by {example}"));
                }
                let by = p.word("a name")?;
                self.shown(&n, &by)?;
                let field = d.field(&by);
                if word == "board" {
                    if !field.is_some_and(|f| matches!(f.kind, Kind::Choice(_))) {
                        return fail(line, format!("\"{by}\" needs a list of options to split a board."));
                    }
                    Shape::Board { by }
                } else {
                    match field {
                        Some(f) if !f.fixed => self.usage.push((n.clone(), by.clone(), Kind::Date)),
                        Some(f) if f.kind != Kind::Date => {
                            return fail(line, format!("\"{by}\" isn't a date, so it can't be placed in a calendar."))
                        }
                        _ => {}
                    }
                    Shape::Calendar { by }
                }
            }
        };
        let cond = if p.eat_word("where") {
            let raw = p.expr()?;
            Some(self.inside(&Some(Ty { data: n.clone(), list: true }), |s| s.expr(&raw))?)
        } else {
            None
        };
        Ok(What::Records(View { shape, data: n, columns, cond, search: vec![], highlight: vec![], sort: None, click: None }))
    }

    /// Checks something that will be shown about each record.
    fn shown(&self, data: &str, name: &str) -> Res<()> {
        match self.app.data(data).and_then(|d| d.field(name)) {
            Some(Field { kind: Kind::Many(_), .. }) => fail(
                self.line,
                format!("\"{name}\" is a list and can't be used here. Its items appear when the record is opened."),
            ),
            _ => self.member(data, name),
        }
    }

    fn view_line(&mut self, word: &str, mut p: Parser, last: Option<&mut Node>) -> Res<()> {
        let line = self.line;
        p.expect(":")?;
        let names = if word == "sort" { vec![p.word("a name")?] } else { p.names("a name")? };
        let down = word == "sort" && p.eat_word("down");
        p.end()?;
        let view = match last {
            Some(Node { what: What::Records(view), .. }) => view,
            Some(Node { what: What::Rows { columns, .. }, .. }) if word == "show" => {
                *columns = names;
                return Ok(());
            }
            _ => return fail(line, format!("Put \"{word}\" inside a table or cards, with two more spaces.")),
        };
        if matches!(word, "search" | "highlight") && !matches!(view.shape, Shape::Table | Shape::Cards) {
            return fail(line, format!("\"{word}\" only works in a table or cards."));
        }
        let owner = self.app.data(&view.data).expect("data exists");
        let calcs = self.calcs.iter().filter(|(d, _)| d.is_some_and(|d| self.app.data[d].name == view.data));
        let calcs: Vec<&str> = calcs.map(|(_, n)| n.as_str()).collect();
        for n in &names {
            match word {
                "highlight" if !calcs.contains(&n.as_str()) && !owner.field(n).is_some_and(|f| f.kind == Kind::Check) => {
                    return fail(line, unknown(n, calcs.into_iter()))
                }
                "search" if owner.field(n).is_none() => {
                    return fail(line, unknown(n, owner.fields.iter().map(|f| f.name.as_str())))
                }
                "click" => {}
                _ => self.shown(&view.data, n)?,
            }
        }
        match word {
            "show" => view.columns = names,
            "search" => view.search.extend(names),
            "highlight" => view.highlight.extend(names),
            _ if names.len() > 1 => return fail(line, "Use one name only."),
            "sort" => view.sort = names.into_iter().next().map(|n| (n, down)),
            _ => {
                let actions = || self.app.funcs.iter().enumerate().filter(|(_, f)| f.action);
                match actions().find(|(_, f)| f.name == names[0]) {
                    Some((i, f)) if f.params.len() == 1 => view.click = Some(i),
                    Some(_) => return fail(line, format!("\"{}\" has to take one value: the record.", names[0])),
                    None => return fail(line, unknown(&names[0], actions().map(|(_, f)| f.name.as_str()))),
                }
            }
        }
        Ok(())
    }
}

const PARTS: [&str; 33] = [
    "frame", "languages", "dark_switch",
    "text", "title", "subtitle", "code", "markdown", "image", "video", "audio", "link", "button", "field", "long field", "checkbox", "choice", "upload",
    "row", "column", "box", "grid", "divider", "space", "popup", "form", "number", "chart", "table", "cards", "board",
    "calendar", "for",
];

fn is_state(e: &Expr) -> bool {
    match e {
        Expr::State(_) => true,
        Expr::Get(of, _, None) | Expr::At(of, _) => is_state(of),
        _ => false,
    }
}

fn span(least: usize, most: usize) -> String {
    match (least, most) {
        (a, b) if a == b => format!("{a} {}", if a == 1 { "value" } else { "values" }),
        (a, 99) => format!("at least {a} values"),
        (a, b) => format!("{a} to {b} values"),
    }
}

fn has_date(e: &Expr) -> bool {
    match e {
        Expr::Today => true,
        Expr::Bin(Op::Add | Op::Sub, a, b) => has_date(a) || has_date(b),
        _ => false,
    }
}

// ---------------------------------------------------------------- putting it together

fn apply(data: &mut [Data], usage: Usage) {
    for (d, f, kind) in usage {
        let field = data.iter_mut().find(|x| x.name == d).and_then(|x| x.fields.iter_mut().find(|x| x.name == f));
        if let Some(field) = field.filter(|x| !x.fixed) {
            field.kind = kind;
        }
    }
}

fn resolve_all(d: Draft) -> Res<App> {
    let mut app = d.app;
    let calc_names: Vec<(Option<usize>, String)> = d.calcs.iter().map(|(of, n, ..)| (*of, n.clone())).collect();
    let mut usage = Usage::new();
    let mut places: HashMap<Node_, usize> = HashMap::new();
    let mut resolved = Vec::new();
    for (of, name, raw, line) in &d.calcs {
        let mut s = Scope::new(&app, &calc_names, *line, Place::Calc);
        if let Some(i) = of {
            s.layers.push(Layer::Here(app.data[*i].name.clone()));
        }
        let expr = s.expr(raw)?;
        usage.append(&mut s.usage);
        places.insert((of.map(|i| app.data[i].name.clone()), name.clone()), *line);
        resolved.push((*of, Calc { name: name.clone(), expr }));
    }
    let mut rules = Vec::new();
    for (of, name, raw, line) in &d.rules {
        let mut s = Scope::new(&app, &calc_names, *line, Place::Calc);
        s.layers.push(Layer::Here(app.data[*of].name.clone()));
        let expr = s.expr(raw)?;
        usage.append(&mut s.usage);
        rules.push((*of, Calc { name: name.clone(), expr }));
    }
    let mut funcs = Vec::new();
    for ((f, body), when) in app.funcs.iter().zip(&d.bodies).zip(&d.whens) {
        let place = if f.action { Place::Action } else { Place::Function };
        let mut s = Scope::new(&app, &calc_names, f.line, place);
        s.layers.push(Layer::Locals(f.params.iter().map(|p| (p.clone(), None)).collect()));
        let guard = when.as_ref().map(|w| s.expr(w)).transpose()?;
        let mut body = s.block(body)?;
        if let Some(cond) = guard {
            let stop = Stmt { line: f.line, what: Do::Stop(Expr::Text("You don't have permission to do this.".into())) };
            body.insert(0, Stmt { line: f.line, what: Do::If(vec![(Expr::Not(Box::new(cond)), vec![stop])], vec![]) });
        }
        funcs.push(body);
        usage.append(&mut s.usage);
    }
    let mut routes = Vec::new();
    for (r, body) in app.routes.iter().zip(&d.routes) {
        let mut s = Scope::new(&app, &calc_names, 0, Place::Action);
        let mut names = vec![("request".to_string(), None)];
        names.extend(r.path.iter().filter_map(|p| p.strip_prefix(':')).map(|p| (p.to_string(), None)));
        s.layers.push(Layer::Locals(names));
        routes.push(s.block(body)?);
        usage.append(&mut s.usage);
    }
    let mut timers = Vec::new();
    for body in &d.timers {
        let mut s = Scope::new(&app, &calc_names, 0, Place::Action);
        s.layers.push(Layer::Locals(vec![]));
        timers.push(s.block(body)?);
        usage.append(&mut s.usage);
    }
    let mut s = Scope::new(&app, &calc_names, 0, Place::Action);
    s.layers.push(Layer::Locals(vec![]));
    let start = s.block(&d.start)?;
    usage.append(&mut s.usage);
    let mut states = Vec::new();
    for (raw, line) in &d.states {
        states.push(Scope::new(&app, &calc_names, *line, Place::Calc).expr(raw)?);
    }
    let mut assets = BTreeSet::new();
    let mut looks = |raws: &[(String, Raw, usize)]| -> Res<Vec<(String, Expr)>> {
        let mut out = Vec::new();
        for (n, raw, line) in raws {
            let mut s = Scope::new(&app, &calc_names, *line, Place::Calc);
            out.push((n.clone(), s.setting(raw)?));
            assets.append(&mut s.assets);
        }
        Ok(out)
    };
    let theme = looks(&d.theme)?;
    let mut styles = Vec::new();
    for inside in &d.styles {
        let mut s = Scope::new(&app, &calc_names, 0, Place::Screen);
        styles.push(s.own_settings(inside, "")?);
        usage.append(&mut s.usage);
        assets.append(&mut s.assets);
    }
    let mut screens = Vec::new();
    let mut acts = Vec::new();
    for (mut p, under) in d.screens {
        let mut s = Scope::new(&app, &calc_names, p.line, Place::Screen);
        s.acts = std::mem::take(&mut acts);
        s.made = &d.made;
        let when = if p.eat_word("when") {
            let raw = p.expr()?;
            Some(s.expr(&raw)?)
        } else {
            None
        };
        let look = s.look(&mut p, "screen")?;
        p.end()?;
        screens.push((when, look, s.nodes(&under)?));
        acts = s.acts;
        usage.append(&mut s.usage);
        assets.append(&mut s.assets);
    }

    for (of, calc) in resolved {
        match of {
            Some(i) => app.data[i].calcs.push(calc),
            None => app.totals.push(calc),
        }
    }
    for (of, rule) in rules {
        app.data[of].rules.push(rule);
    }
    assets.extend(app.options.picture.clone());
    assets.extend(app.screens.iter().filter_map(|s| s.picture.clone()));
    app.start = start;
    app.funcs.iter_mut().zip(funcs).for_each(|(f, body)| f.body = body);
    app.routes.iter_mut().zip(routes).for_each(|(r, body)| r.body = body);
    app.timers.iter_mut().zip(timers).for_each(|(t, body)| t.body = body);
    app.states.iter_mut().zip(states).for_each(|(s, e)| s.expr = e);
    app.styles.iter_mut().zip(styles).for_each(|(s, p)| s.1 = p);
    app.screens.iter_mut().zip(screens).for_each(|(s, (when, look, nodes))| {
        s.when = when;
        s.look = look;
        s.nodes = nodes;
    });
    app.theme = theme;
    app.acts = acts;
    app.assets = assets;
    apply(&mut app.data, usage);
    check_cycles(&app, &places)?;
    deduce(&mut app);
    if app.options.currency.is_some() {
        for f in app.data.iter_mut().flat_map(|d| &mut d.fields).filter(|f| !f.fixed && f.kind == Kind::Number) {
            if MONEY.contains(&f.name.rsplit('_').next().unwrap_or("")) {
                f.kind = Kind::Money;
            }
        }
    }
    if !app.routes.is_empty() && app.options.api.is_none() {
        return fail(1, "The app has routes, so say the port of its API in a line under app, like: api: 8080");
    }
    Ok(app)
}

/// Reads one calculation alone, with the same rules as the file. The tests ask with it.
#[cfg(test)]
pub fn expression(app: &App, text: &str) -> Res<Expr> {
    let mut p = Parser::new(crate::syntax::tokens(text, 1)?, 1);
    let raw = p.full()?;
    p.end()?;
    let of_data = app.data.iter().enumerate().flat_map(|(i, d)| d.calcs.iter().map(move |c| (Some(i), c.name.clone())));
    let calcs: Vec<_> = of_data.chain(app.totals.iter().map(|t| (None, t.name.clone()))).collect();
    Scope::new(app, &calcs, 1, Place::Function).expr(&raw)
}

/// The same, for something that only an action can do.
#[cfg(any(test, target_arch = "wasm32"))]
pub fn action(app: &App, text: &str) -> Res<Expr> {
    let mut p = Parser::new(crate::syntax::tokens(text, 1)?, 1);
    let raw = p.full()?;
    let mut s = Scope::new(app, &[], 1, Place::Action);
    s.layers.push(Layer::Locals(vec![]));
    s.expr(&raw)
}

type Node_ = (Option<String>, String);

/// The calculations directly inside another one.
fn kids(e: &Expr) -> Vec<&Expr> {
    match e {
        Expr::Days(a) | Expr::Up(_, a) | Expr::Get(a, ..) | Expr::Not(a) | Expr::Neg(a) | Expr::Part(_, a) => vec![a],
        Expr::Loose(_, a) => a.iter().map(|a| &**a).collect(),
        Expr::At(a, b) | Expr::Bin(_, a, b) | Expr::Within(a, b) => vec![a, b],
        Expr::If(a, b, c) => vec![a, b, c],
        Expr::List(v) | Expr::Own(_, v) => v.iter().collect(),
        Expr::Map(v) | Expr::Add(_, v) => v.iter().map(|(_, e)| e).collect(),
        Expr::Call(_, v, n) => v.iter().chain(n.iter().map(|(_, e)| e)).collect(),
        Expr::In(a, v) => std::iter::once(&**a).chain(v).collect(),
        Expr::Query { list, cond, sort, limit } => {
            let mut out = vec![&**list];
            out.extend(cond.as_deref());
            out.extend(sort.as_ref().map(|s| &*s.0));
            out.extend(limit.as_deref());
            out
        }
        Expr::Agg { source, item, cond, .. } => {
            let mut out = vec![&**source];
            out.extend(item.as_deref());
            out.extend(cond.as_deref());
            out
        }
        _ => vec![],
    }
}

/// Whether an answer depends on the record it is about.
pub fn about_record(e: &Expr) -> bool {
    matches!(e, Expr::Field(..) | Expr::Calc(..) | Expr::This) || kids(e).into_iter().any(about_record)
}

fn check_cycles(app: &App, lines: &HashMap<Node_, usize>) -> Res<()> {
    fn deps(app: &App, e: &Expr, out: &mut Vec<Node_>) {
        match e {
            Expr::Calc(d, n) => out.push((Some(d.clone()), n.clone())),
            Expr::Get(_, n, Some(d)) if app.data(d).is_some_and(|d| d.calc(n).is_some()) => {
                out.push((Some(d.clone()), n.clone()))
            }
            Expr::Total(n) => out.push((None, n.clone())),
            _ => {}
        }
        kids(e).into_iter().for_each(|k| deps(app, k, out));
    }
    let mut graph: HashMap<Node_, Vec<Node_>> = HashMap::new();
    let calcs = app.data.iter().flat_map(|d| d.calcs.iter().map(move |c| (Some(d.name.clone()), c)));
    for (here, c) in calcs.chain(app.totals.iter().map(|c| (None, c))) {
        let mut out = Vec::new();
        deps(app, &c.expr, &mut out);
        graph.insert((here, c.name.clone()), out);
    }
    for start in graph.keys() {
        let mut seen = BTreeSet::new();
        let mut todo = graph[start].clone();
        while let Some(n) = todo.pop() {
            if n == *start {
                return fail(lines[start], format!("\"{}\" depends on itself.", start.1));
            }
            if seen.insert(n.clone()) {
                todo.extend(graph.get(&n).into_iter().flatten().cloned());
            }
        }
    }
    Ok(())
}

/// Whether a calculation gives a number, an amount of money or a date, when that is clear.
pub fn kind_of(app: &App, e: &Expr) -> Option<Kind> {
    let member = |d: &str, n: &str| {
        let d = app.data(d)?;
        match d.calc(n) {
            Some(c) => kind_of(app, &c.expr),
            None => d.field(n).map(|f| f.kind.clone()).filter(|k| k.is_number() || *k == Kind::Date),
        }
    };
    let both = |a: &Expr, b: &Expr| (kind_of(app, a), kind_of(app, b));
    match e {
        Expr::Num(_) => Some(Kind::Number),
        Expr::Today => Some(Kind::Date),
        Expr::Field(d, n) | Expr::Calc(d, n) | Expr::Get(_, n, Some(d)) => member(d, n),
        Expr::Up(_, e) | Expr::Neg(e) => kind_of(app, e),
        Expr::Total(t) => kind_of(app, &app.totals.iter().find(|x| x.name == *t)?.expr),
        Expr::If(_, a, b) => kind_of(app, a).or_else(|| kind_of(app, b)),
        Expr::Bin(Op::Div, a, b) => match both(a, b) {
            (Some(Kind::Money), Some(Kind::Money)) => Some(Kind::Number),
            (Some(Kind::Money), _) => Some(Kind::Money),
            _ => Some(Kind::Number),
        },
        Expr::Bin(Op::Mul | Op::Rem, a, b) => match both(a, b) {
            (Some(Kind::Money), _) | (_, Some(Kind::Money)) => Some(Kind::Money),
            _ => Some(Kind::Number),
        },
        Expr::Bin(op @ (Op::Add | Op::Sub), a, b) => match both(a, b) {
            (Some(Kind::Date), Some(Kind::Date)) if *op == Op::Sub => Some(Kind::Number),
            (Some(Kind::Date), _) => Some(Kind::Date),
            (Some(a), Some(b)) if a.is_number() && b.is_number() => {
                Some(if a == Kind::Money || b == Kind::Money { Kind::Money } else { Kind::Number })
            }
            _ => None,
        },
        Expr::Agg { func, item, .. } => match func.as_str() {
            "count" => Some(Kind::Number),
            "sum" | "average" => {
                Some(item.as_deref().and_then(|i| kind_of(app, i)).filter(|k| *k == Kind::Money).unwrap_or(Kind::Number))
            }
            _ => kind_of(app, item.as_deref()?),
        },
        Expr::Call(f, args, _) => match f.as_str() {
            "round" | "abs" | "min" | "max" => kind_of(app, args.first()?),
            "number" | "length" | "floor" | "ceil" => Some(Kind::Number),
            "date" => Some(Kind::Date),
            _ => None,
        },
        _ => None,
    }
}

/// A field compared with a number, or added to one, is a number too. The same goes for dates.
fn deduce(app: &mut App) {
    fn walk(app: &App, e: &Expr, out: &mut Usage) {
        if let Expr::Bin(op, a, b) = e {
            for (side, other) in [(a, b), (b, a)] {
                let Expr::Field(d, f) = &**side else { continue };
                let plain = app.data(d).and_then(|d| d.field(f)).is_some_and(|f| !f.fixed && f.kind == Kind::Text);
                let kind = match (op, kind_of(app, other)) {
                    (Op::And | Op::Or, _) | (Op::Add, Some(Kind::Date)) => None,
                    (_, Some(Kind::Money)) => Some(Kind::Number),
                    (_, kind) => kind,
                };
                if let Some(kind) = kind.filter(|_| plain) {
                    out.push((d.clone(), f.clone(), kind));
                }
            }
        }
        kids(e).into_iter().for_each(|k| walk(app, k, out));
    }
    // Each round can reveal more, and every round settles at least one field.
    loop {
        let mut found = Vec::new();
        for c in app.data.iter().flat_map(|d| &d.calcs).chain(&app.totals) {
            walk(app, &c.expr, &mut found);
        }
        if found.is_empty() {
            return;
        }
        apply(&mut app.data, found);
    }
}
