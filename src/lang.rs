//! Reads a `.nyx` file and turns it into an `App`: parsing, name checks and kind deduction.

use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Text,
    Long,
    Number,
    Date,
    Phone,
    Email,
    Choice(Vec<String>),
    /// Yes or no, shown as a box to tick.
    Check,
    /// Many records of another `data`.
    Many(String),
}

impl Kind {
    pub fn name(&self) -> &'static str {
        match self {
            Kind::Text => "text",
            Kind::Long => "long",
            Kind::Number => "number",
            Kind::Date => "date",
            Kind::Phone => "phone",
            Kind::Email => "email",
            Kind::Choice(_) => "choice",
            Kind::Check => "check",
            Kind::Many(_) => "many",
        }
    }

    fn from_word(word: &str) -> Option<Kind> {
        Some(match word {
            "text" => Kind::Text,
            "number" | "money" => Kind::Number,
            "date" => Kind::Date,
            "phone" => Kind::Phone,
            "email" => Kind::Email,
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
}

impl Data {
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.name == name)
    }
    pub fn calc(&self, name: &str) -> Option<&Calc> {
        self.calcs.iter().find(|c| c.name == name)
    }
}

#[derive(Debug, Clone)]
pub enum Block {
    Number(String),
    Chart { value: Expr, by: Expr, title: String, by_name: String },
    Records(View),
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
}

#[derive(Debug, Clone)]
pub struct Screen {
    pub name: String,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone)]
pub struct App {
    pub name: String,
    pub data: Vec<Data>,
    pub totals: Vec<Calc>,
    pub screens: Vec<Screen>,
}

impl App {
    pub fn data(&self, name: &str) -> Option<&Data> {
        self.data.iter().find(|d| d.name == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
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
pub enum Source {
    /// Every record of a `data`.
    All(String),
    /// The records of a `data` that belong to the current record.
    Linked(String),
}

#[derive(Debug, Clone)]
pub enum Expr {
    Num(f64),
    Text(String),
    Today,
    Days(Box<Expr>),
    Field(String),
    Calc(String),
    Total(String),
    Not(Box<Expr>),
    /// The month of a date, like "2026-12", or its year.
    Part(Part, Box<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
    In(Box<Expr>, Vec<Expr>),
    Agg { func: String, source: Source, item: Option<Box<Expr>>, cond: Option<Box<Expr>> },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Error {
    pub line: usize,
    pub message: String,
}

type Res<T> = Result<T, Error>;

fn fail<T>(line: usize, message: impl Into<String>) -> Res<T> {
    Err(Error { line, message: message.into() })
}

const FUNCS: [&str; 7] = ["sum", "count", "average", "min", "max", "first", "last"];
const RESERVED: [&str; 11] =
    ["id", "today", "days", "in", "and", "or", "not", "where", "by", "app", "screen"];

// ---------------------------------------------------------------- tokens

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Word(String),
    Num(f64),
    Str(String),
    Sym(&'static str),
}

fn show(tok: &Tok) -> String {
    match tok {
        Tok::Word(w) => w.clone(),
        Tok::Num(n) => n.to_string(),
        Tok::Str(s) => format!("\"{s}\""),
        Tok::Sym(s) => s.to_string(),
    }
}

fn tokens(text: &str, line: usize) -> Res<Vec<Tok>> {
    const SYMS: [&str; 16] =
        ["<=", ">=", "==", "!=", "<", ">", "=", "+", "-", "*", "/", "(", ")", ",", ":", "."];
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == ' ' {
            i += 1;
        } else if c == '"' {
            let start = i + 1;
            i = start;
            while i < chars.len() && chars[i] != '"' {
                i += 1;
            }
            if i == chars.len() {
                return fail(line, "This text is missing its closing quote.");
            }
            out.push(Tok::Str(chars[start..i].iter().collect()));
            i += 1;
        } else if c.is_ascii_digit() {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_digit()
                    || (chars[i] == '.' && chars.get(i + 1).is_some_and(|n| n.is_ascii_digit())))
            {
                i += 1;
            }
            let raw: String = chars[start..i].iter().collect();
            match raw.parse() {
                Ok(n) => out.push(Tok::Num(n)),
                Err(_) => return fail(line, format!("\"{raw}\" is not a number.")),
            }
        } else if c.is_alphabetic() {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            out.push(Tok::Word(chars[start..i].iter().collect()));
        } else if c == '#' {
            return fail(line, "Nyx has no comments. Remove everything from \"#\" on.");
        } else {
            let rest: String = chars[i..chars.len().min(i + 2)].iter().collect();
            match SYMS.iter().find(|s| rest.starts_with(**s)) {
                Some(s) => {
                    out.push(Tok::Sym(s));
                    i += s.len();
                }
                None => return fail(line, format!("I don't know the symbol \"{c}\".")),
            }
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------- expressions, before names are checked

#[derive(Debug, Clone)]
enum Raw {
    Num(f64),
    Str(String),
    Name(Vec<String>),
    Days(Box<Raw>),
    Not(Box<Raw>),
    Part(Part, Box<Raw>),
    Bin(Op, Box<Raw>, Box<Raw>),
    In(Box<Raw>, Vec<Raw>),
    Agg(String, Vec<String>, Option<Box<Raw>>),
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    line: usize,
    depth: usize,
}

impl Parser {
    fn new(toks: Vec<Tok>, line: usize) -> Self {
        Parser { toks, pos: 0, line, depth: 0 }
    }
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn eat(&mut self, sym: &str) -> bool {
        let hit = matches!(self.peek(), Some(Tok::Sym(s)) if *s == sym);
        self.pos += hit as usize;
        hit
    }
    fn eat_word(&mut self, word: &str) -> bool {
        let hit = matches!(self.peek(), Some(Tok::Word(w)) if w == word);
        self.pos += hit as usize;
        hit
    }
    fn expect(&mut self, sym: &str) -> Res<()> {
        if self.eat(sym) {
            return Ok(());
        }
        match self.peek() {
            Some(t) => fail(self.line, format!("Expected \"{sym}\" but found \"{}\".", show(t))),
            None => fail(self.line, format!("Expected \"{sym}\" at the end of the line.")),
        }
    }
    fn word(&mut self, what: &str) -> Res<String> {
        match self.peek().cloned() {
            Some(Tok::Word(w)) => {
                self.pos += 1;
                Ok(w)
            }
            Some(t) => fail(self.line, format!("Expected {what} but found \"{}\".", show(&t))),
            None => fail(self.line, format!("Expected {what} at the end of the line.")),
        }
    }
    fn text(&mut self, what: &str) -> Res<String> {
        match self.peek().cloned() {
            Some(Tok::Str(s)) if !s.trim().is_empty() => {
                self.pos += 1;
                Ok(s)
            }
            _ => fail(self.line, format!("Expected {what} in quotes.")),
        }
    }
    fn end(&self) -> Res<()> {
        match self.peek() {
            None => Ok(()),
            Some(t) => fail(self.line, format!("I don't understand \"{}\" here.", show(t))),
        }
    }
    fn words(&mut self, what: &str) -> Res<Vec<String>> {
        let mut out = vec![self.word(what)?];
        while self.eat(",") {
            out.push(self.word(what)?);
        }
        Ok(out)
    }

    fn expr(&mut self) -> Res<Raw> {
        self.depth += 1;
        if self.depth > 50 {
            return fail(self.line, "This calculation is nested too deeply.");
        }
        let mut left = self.and()?;
        while self.eat_word("or") {
            left = Raw::Bin(Op::Or, Box::new(left), Box::new(self.and()?));
        }
        self.depth -= 1;
        Ok(left)
    }
    fn and(&mut self) -> Res<Raw> {
        let mut left = self.not()?;
        while self.eat_word("and") {
            left = Raw::Bin(Op::And, Box::new(left), Box::new(self.not()?));
        }
        Ok(left)
    }
    fn not(&mut self) -> Res<Raw> {
        if self.eat_word("not") {
            return Ok(Raw::Not(Box::new(self.compare()?)));
        }
        self.compare()
    }
    fn compare(&mut self) -> Res<Raw> {
        let left = self.add()?;
        if self.eat_word("in") {
            self.expect("(")?;
            let mut items = vec![self.add()?];
            while self.eat(",") {
                items.push(self.add()?);
            }
            self.expect(")")?;
            return Ok(Raw::In(Box::new(left), items));
        }
        if self.eat("=") {
            return fail(self.line, "Use \"==\" to compare. \"=\" only names a calculation.");
        }
        let ops = [
            ("<=", Op::Le),
            (">=", Op::Ge),
            ("==", Op::Eq),
            ("!=", Op::Ne),
            ("<", Op::Lt),
            (">", Op::Gt),
        ];
        for (sym, op) in ops {
            if self.eat(sym) {
                return Ok(Raw::Bin(op, Box::new(left), Box::new(self.add()?)));
            }
        }
        Ok(left)
    }
    fn add(&mut self) -> Res<Raw> {
        let mut left = self.mul()?;
        loop {
            let op = if self.eat("+") {
                Op::Add
            } else if self.eat("-") {
                Op::Sub
            } else {
                return Ok(left);
            };
            left = Raw::Bin(op, Box::new(left), Box::new(self.mul()?));
        }
    }
    fn mul(&mut self) -> Res<Raw> {
        let mut left = self.atom()?;
        loop {
            let op = if self.eat("*") {
                Op::Mul
            } else if self.eat("/") {
                Op::Div
            } else {
                return Ok(left);
            };
            left = Raw::Bin(op, Box::new(left), Box::new(self.atom()?));
        }
    }
    fn path(&mut self, first: String) -> Res<Vec<String>> {
        let mut path = vec![first];
        while self.eat(".") {
            path.push(self.word("a name after \".\"")?);
        }
        Ok(path)
    }
    fn atom(&mut self) -> Res<Raw> {
        if self.eat("(") {
            let inner = self.expr()?;
            self.expect(")")?;
            return Ok(inner);
        }
        match self.peek().cloned() {
            Some(Tok::Num(n)) => {
                self.pos += 1;
                let num = Raw::Num(n);
                if self.eat_word("days") || self.eat_word("day") {
                    return Ok(Raw::Days(Box::new(num)));
                }
                Ok(num)
            }
            Some(Tok::Str(s)) => {
                self.pos += 1;
                Ok(Raw::Str(s))
            }
            Some(Tok::Word(w)) => {
                self.pos += 1;
                if self.eat("(") {
                    let part = match w.as_str() {
                        "month" => Some(Part::Month),
                        "year" => Some(Part::Year),
                        _ => None,
                    };
                    if let Some(part) = part {
                        let date = self.expr()?;
                        self.expect(")")?;
                        return Ok(Raw::Part(part, Box::new(date)));
                    }
                    if !FUNCS.contains(&w.as_str()) {
                        return fail(self.line, unknown(&w, FUNCS.iter().copied().chain(["month", "year"])));
                    }
                    let first = self.word("what to look at")?;
                    let path = self.path(first)?;
                    let cond = match self.eat_word("where") {
                        true => Some(Box::new(self.expr()?)),
                        false => None,
                    };
                    self.expect(")")?;
                    return Ok(Raw::Agg(w, path, cond));
                }
                Ok(Raw::Name(self.path(w)?))
            }
            Some(t) => fail(self.line, format!("I don't understand \"{}\" here.", show(&t))),
            None => fail(self.line, "This line ends too early."),
        }
    }
}

// ---------------------------------------------------------------- helpers

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let next = (prev + (ca != *cb) as usize).min(row[j] + 1).min(row[j + 1] + 1);
            prev = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}

fn unknown<'a>(name: &str, known: impl Iterator<Item = &'a str>) -> String {
    let best = known.map(|k| (distance(name, k), k)).min();
    match best {
        Some((d, k)) if d <= 2 && d < name.chars().count() => {
            format!("I don't know \"{name}\". Did you mean \"{k}\"?")
        }
        _ => format!("I don't know \"{name}\"."),
    }
}

fn check_name(name: &str, line: usize) -> Res<()> {
    let ok = name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !ok {
        return fail(
            line,
            format!("\"{name}\" can't be a name. Use lowercase letters without accents, numbers and \"_\"."),
        );
    }
    if RESERVED.contains(&name) || FUNCS.contains(&name) {
        return fail(line, format!("\"{name}\" is a Nyx word. Choose another name."));
    }
    Ok(())
}

fn is_plural(many: &str, one: &str) -> bool {
    many == format!("{one}s")
        || many == format!("{one}es")
        || one.strip_suffix('y').is_some_and(|stem| many == format!("{stem}ies"))
}

fn plural(one: &str) -> String {
    match one.strip_suffix('y') {
        Some(stem) if !stem.ends_with(['a', 'e', 'i', 'o', 'u']) => format!("{stem}ies"),
        _ if one.ends_with(['s', 'x']) || one.ends_with("ch") || one.ends_with("sh") => format!("{one}es"),
        _ => format!("{one}s"),
    }
}

fn kind_from_name(name: &str) -> Kind {
    match name.rsplit('_').next().unwrap_or(name) {
        "phone" | "mobile" | "whatsapp" => Kind::Phone,
        "email" => Kind::Email,
        "date" | "birthday" | "deadline" => Kind::Date,
        "text" | "description" | "details" | "comments" => Kind::Long,
        _ => Kind::Text,
    }
}

// ---------------------------------------------------------------- file

struct Pending {
    data: Option<usize>,
    name: String,
    raw: Raw,
    line: usize,
}

struct RawBlock {
    screen: usize,
    word: String,
    parser: Parser,
}

pub fn parse(source: &str) -> Res<App> {
    let mut name = None;
    let mut data: Vec<Data> = Vec::new();
    let mut screens: Vec<Screen> = Vec::new();
    let mut pending: Vec<Pending> = Vec::new();
    let mut blocks: Vec<RawBlock> = Vec::new();

    #[derive(Clone, Copy)]
    enum Inside {
        Nothing,
        Data(usize),
        Screen(usize),
    }
    let mut inside = Inside::Nothing;

    for (i, full) in source.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = i + 1;
        if full.trim().is_empty() {
            continue;
        }
        if full.contains('\t') {
            return fail(line, "Use spaces instead of tabs.");
        }
        let indented = full.starts_with(' ');
        let mut p = Parser::new(tokens(full, line)?, line);

        if !indented {
            let word = p.word("app, data, total or screen")?;
            inside = Inside::Nothing;
            match word.as_str() {
                "app" => {
                    if name.is_some() {
                        return fail(line, "The app already has a name.");
                    }
                    name = Some(p.text("the app name")?);
                }
                "data" => {
                    let n = p.word("a name")?;
                    check_name(&n, line)?;
                    if data.iter().any(|d| d.name == n) {
                        return fail(line, format!("\"{n}\" already exists."));
                    }
                    inside = Inside::Data(data.len());
                    data.push(Data { name: n, fields: vec![], calcs: vec![] });
                }
                "total" => {
                    let n = p.word("a name")?;
                    check_name(&n, line)?;
                    if pending.iter().any(|x| x.data.is_none() && x.name == n) {
                        return fail(line, format!("\"{n}\" already exists."));
                    }
                    p.expect("=")?;
                    let raw = p.expr()?;
                    pending.push(Pending { data: None, name: n, raw, line });
                }
                "screen" => {
                    let n = p.text("the screen name")?;
                    inside = Inside::Screen(screens.len());
                    screens.push(Screen { name: n, blocks: vec![] });
                }
                other => {
                    return fail(line, unknown(other, ["app", "data", "total", "screen"].into_iter()))
                }
            }
            p.end()?;
            continue;
        }

        match inside {
            Inside::Nothing => {
                return fail(line, "This line is indented, but it isn't inside a data or a screen.")
            }
            Inside::Screen(screen) => {
                let word = p.word("a part of the screen, like table or number")?;
                p.expect(":")?;
                blocks.push(RawBlock { screen, word, parser: p });
            }
            Inside::Data(d) => {
                let first = p.word("a name")?;
                let mut names = vec![first.clone()];
                let taken = |n: &str, data: &Vec<Data>, pending: &Vec<Pending>| {
                    data[d].field(n).is_some()
                        || pending.iter().any(|x| x.data == Some(d) && x.name == n)
                };
                if p.eat("=") {
                    check_name(&first, line)?;
                    if taken(&first, &data, &pending) {
                        return fail(line, format!("\"{first}\" already exists."));
                    }
                    let raw = p.expr()?;
                    p.end()?;
                    pending.push(Pending { data: Some(d), name: first, raw, line });
                    continue;
                }
                let mut stated = None;
                if p.eat(":") {
                    let mut options: Vec<String> = Vec::new();
                    loop {
                        let mut words = Vec::new();
                        while let Some(Tok::Word(_) | Tok::Num(_) | Tok::Str(_)) = p.peek() {
                            words.push(match &p.toks[p.pos] {
                                Tok::Str(s) => s.clone(),
                                t => show(t),
                            });
                            p.pos += 1;
                        }
                        if words.is_empty() {
                            return fail(line, format!("Write the options of \"{first}\", separated by commas."));
                        }
                        let option = words.join(" ");
                        if options.contains(&option) {
                            return fail(line, format!("The option \"{option}\" is repeated."));
                        }
                        options.push(option);
                        if !p.eat(",") {
                            break;
                        }
                    }
                    stated = Some(match options.as_slice() {
                        [one] => match Kind::from_word(one) {
                            Some(kind) => kind,
                            None => return fail(line, format!("\"{first}\" needs at least two options.")),
                        },
                        [a, b] if (a == "no" && b == "yes") || (a == "yes" && b == "no") => Kind::Check,
                        _ => Kind::Choice(options),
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
                    if let (Some(kind), Some(f)) = (&stated, data[d].fields.iter_mut().find(|f| f.name == n && !f.fixed)) {
                        f.kind = kind.clone();
                        f.fixed = true;
                        continue;
                    }
                    if taken(&n, &data, &pending) {
                        return fail(line, format!("\"{n}\" already exists."));
                    }
                    let kind = stated.clone().unwrap_or_else(|| kind_from_name(&n));
                    data[d].fields.push(Field { name: n, kind, line, fixed: stated.is_some() });
                }
            }
        }
    }

    let Some(name) = name else {
        return fail(1, "Start the file with the app name, like: app \"My Clients\"");
    };
    if screens.is_empty() {
        return fail(source.lines().count().max(1), "The app needs at least one screen.");
    }

    // A field named after another data is a list of its records.
    let all: Vec<String> = data.iter().map(|d| d.name.clone()).collect();
    for d in &mut data {
        for f in d.fields.iter_mut().filter(|f| !f.fixed) {
            if let Some(target) = all.iter().find(|one| is_plural(&f.name, one)) {
                f.kind = Kind::Many(target.clone());
                f.fixed = true;
            }
        }
        if !d.fields.iter().any(|f| !matches!(f.kind, Kind::Many(_))) {
            return fail(d.fields.first().map_or(1, |f| f.line), format!("\"{}\" has nothing to fill in.", d.name));
        }
    }

    // Names exist before any calculation is resolved, so order in the file doesn't matter.
    let calc_names: Vec<(Option<usize>, String)> =
        pending.iter().map(|p| (p.data, p.name.clone())).collect();
    let mut usage: Vec<(String, String, Kind)> = Vec::new();
    let mut totals = Vec::new();
    let mut lines: HashMap<(Option<String>, String), usize> = HashMap::new();
    let mut resolved: Vec<(Option<usize>, Calc)> = Vec::new();
    for p in &pending {
        let scope = Scope { data: &data, calcs: &calc_names, line: p.line };
        let expr = scope.resolve(&p.raw, p.data, &mut usage)?;
        lines.insert((p.data.map(|d| data[d].name.clone()), p.name.clone()), p.line);
        resolved.push((p.data, Calc { name: p.name.clone(), expr }));
    }
    for (d, calc) in resolved {
        match d {
            Some(d) => data[d].calcs.push(calc),
            None => totals.push(calc),
        }
    }
    apply(&mut data, usage);

    let mut app = App { name, data, totals, screens };
    check_cycles(&app, &lines)?;
    deduce(&mut app);
    for b in blocks {
        add_block(&mut app, b, &calc_names)?;
    }
    Ok(app)
}

/// Reads one calculation typed in the console, with the same rules as the file.
pub fn expression(app: &App, text: &str) -> Res<Expr> {
    let mut p = Parser::new(tokens(text, 1)?, 1);
    let raw = p.expr()?;
    p.end()?;
    let of_data = app.data.iter().enumerate().flat_map(|(i, d)| d.calcs.iter().map(move |c| (Some(i), c.name.clone())));
    let calcs: Vec<_> = of_data.chain(app.totals.iter().map(|t| (None, t.name.clone()))).collect();
    Scope { data: &app.data, calcs: &calcs, line: 1 }.resolve(&raw, None, &mut Vec::new())
}

struct Scope<'a> {
    data: &'a [Data],
    calcs: &'a [(Option<usize>, String)],
    line: usize,
}

impl Scope<'_> {
    fn has_calc(&self, data: Option<usize>, name: &str) -> bool {
        self.calcs.iter().any(|(d, n)| *d == data && n == name)
    }

    /// `here` is the data whose record the calculation is about, if any.
    fn resolve(&self, raw: &Raw, here: Option<usize>, usage: &mut Vec<(String, String, Kind)>) -> Res<Expr> {
        Ok(match raw {
            Raw::Num(n) => Expr::Num(*n),
            Raw::Str(s) => Expr::Text(s.clone()),
            Raw::Days(inner) => Expr::Days(Box::new(self.resolve(inner, here, usage)?)),
            Raw::Not(inner) => Expr::Not(Box::new(self.resolve(inner, here, usage)?)),
            Raw::Part(part, inner) => {
                let inner = self.resolve(inner, here, usage)?;
                if let (Expr::Field(f), Some(d)) = (&inner, here) {
                    usage.push((self.data[d].name.clone(), f.clone(), Kind::Date));
                }
                Expr::Part(*part, Box::new(inner))
            }
            Raw::Name(path) => self.name(path, here)?,
            Raw::In(left, items) => {
                let left = Box::new(self.resolve(left, here, usage)?);
                let items = items.iter().map(|i| self.resolve(i, here, usage)).collect::<Res<Vec<_>>>()?;
                Expr::In(left, items)
            }
            Raw::Bin(op, a, b) => {
                let a = self.resolve(a, here, usage)?;
                let b = self.resolve(b, here, usage)?;
                if let Some(d) = here {
                    let owner = &self.data[d].name;
                    for (side, other) in [(&a, &b), (&b, &a)] {
                        if let Expr::Field(f) = side {
                            if has_date(other) {
                                usage.push((owner.clone(), f.clone(), Kind::Date));
                            } else if matches!(op, Op::Mul | Op::Div)
                                || (!matches!(op, Op::And | Op::Or) && matches!(other, Expr::Num(_)))
                            {
                                usage.push((owner.clone(), f.clone(), Kind::Number));
                            }
                        }
                    }
                }
                Expr::Bin(*op, Box::new(a), Box::new(b))
            }
            Raw::Agg(func, path, cond) => {
                let (source, target) = self.source(&path[0], here)?;
                let item = match path.len() {
                    1 => None,
                    2 => Some(Box::new(self.name(&path[1..], Some(target))?)),
                    _ => return fail(self.line, "Use at most one \".\" here."),
                };
                if item.is_none() && func != "count" {
                    return fail(
                        self.line,
                        format!("Say what to use from \"{0}\", like: {func}({0}.{1})", path[0], self.data[target].fields[0].name),
                    );
                }
                if let (Some(Expr::Field(f)), "sum" | "average") = (item.as_deref(), func.as_str()) {
                    usage.push((self.data[target].name.clone(), f.clone(), Kind::Number));
                }
                let cond = match cond {
                    Some(c) => Some(Box::new(self.resolve(c, Some(target), usage)?)),
                    None => None,
                };
                Expr::Agg { func: func.clone(), source, item, cond }
            }
        })
    }

    fn source(&self, name: &str, here: Option<usize>) -> Res<(Source, usize)> {
        let index = |n: &str| self.data.iter().position(|d| d.name == n);
        if let Some(Kind::Many(target)) = here.and_then(|d| self.data[d].field(name)).map(|f| &f.kind) {
            return Ok((Source::Linked(target.clone()), index(target).expect("target exists")));
        }
        if let Some(i) = index(name) {
            return Ok((Source::All(name.to_string()), i));
        }
        let mut known: Vec<&str> = self.data.iter().map(|d| d.name.as_str()).collect();
        if let Some(d) = here {
            known.extend(
                self.data[d].fields.iter().filter(|f| matches!(f.kind, Kind::Many(_))).map(|f| f.name.as_str()),
            );
        }
        fail(self.line, unknown(name, known.into_iter()))
    }

    fn name(&self, path: &[String], here: Option<usize>) -> Res<Expr> {
        if path.len() > 1 {
            return fail(
                self.line,
                format!("\"{}\" is a list. Use a function, like: count({})", path.join("."), path[0]),
            );
        }
        let n = path[0].as_str();
        if n == "today" {
            return Ok(Expr::Today);
        }
        if let Some(d) = here {
            if let Some(f) = self.data[d].field(n) {
                if matches!(f.kind, Kind::Many(_)) {
                    return fail(self.line, format!("\"{n}\" is a list. Use a function, like: count({n})"));
                }
                return Ok(Expr::Field(n.to_string()));
            }
            if self.has_calc(Some(d), n) {
                return Ok(Expr::Calc(n.to_string()));
            }
        }
        if self.has_calc(None, n) {
            return Ok(Expr::Total(n.to_string()));
        }
        let options = || {
            self.data.iter().flat_map(|d| &d.fields).filter_map(|f| match &f.kind {
                Kind::Choice(o) => Some(o),
                _ => None,
            })
        };
        let checks = self.data.iter().flat_map(|d| &d.fields).any(|f| f.kind == Kind::Check);
        if options().flatten().any(|o| o == n) || (checks && (n == "yes" || n == "no")) {
            return Ok(Expr::Text(n.to_string()));
        }
        let mut known: BTreeSet<&str> = options().flatten().map(|o| o.as_str()).collect();
        known.insert("today");
        if let Some(d) = here {
            known.extend(self.data[d].fields.iter().map(|f| f.name.as_str()));
        }
        known.extend(self.calcs.iter().filter(|(d, _)| d.is_none() || *d == here).map(|(_, n)| n.as_str()));
        fail(self.line, unknown(n, known.into_iter()))
    }
}

fn has_date(e: &Expr) -> bool {
    match e {
        Expr::Today => true,
        Expr::Bin(Op::Add | Op::Sub, a, b) => has_date(a) || has_date(b),
        _ => false,
    }
}

/// Whether a calculation gives a number or a date, when that is clear.
fn kind_of(app: &App, here: Option<&Data>, e: &Expr) -> Option<Kind> {
    match e {
        Expr::Num(_) => Some(Kind::Number),
        Expr::Today => Some(Kind::Date),
        Expr::Field(f) => here?.field(f).map(|f| f.kind.clone()).filter(|k| matches!(k, Kind::Number | Kind::Date)),
        Expr::Calc(c) => kind_of(app, here, &here?.calc(c)?.expr),
        Expr::Total(t) => kind_of(app, None, &app.totals.iter().find(|x| x.name == *t)?.expr),
        Expr::Bin(Op::Mul | Op::Div, ..) => Some(Kind::Number),
        Expr::Bin(op @ (Op::Add | Op::Sub), a, b) => match (kind_of(app, here, a), kind_of(app, here, b)) {
            (Some(Kind::Date), Some(Kind::Date)) if *op == Op::Sub => Some(Kind::Number),
            (Some(Kind::Date), _) => Some(Kind::Date),
            (Some(Kind::Number), Some(Kind::Number)) => Some(Kind::Number),
            _ => None,
        },
        Expr::Agg { func, source: Source::All(d) | Source::Linked(d), item, .. } => match func.as_str() {
            "sum" | "count" | "average" => Some(Kind::Number),
            _ => kind_of(app, app.data(d), item.as_deref()?),
        },
        _ => None,
    }
}

/// A field compared with a number, or added to one, is a number too. The same goes for dates.
fn deduce(app: &mut App) {
    fn walk(app: &App, here: Option<&Data>, e: &Expr, out: &mut Vec<(String, String, Kind)>) {
        match e {
            Expr::Bin(op, a, b) => {
                for (side, other) in [(a, b), (b, a)] {
                    let (Expr::Field(f), Some(d)) = (&**side, here) else { continue };
                    let plain = d.field(f).is_some_and(|f| !f.fixed && f.kind == Kind::Text);
                    let kind = match (op, kind_of(app, here, other)) {
                        (Op::And | Op::Or, _) | (Op::Add, Some(Kind::Date)) => None,
                        (_, kind) => kind,
                    };
                    if let Some(kind) = kind.filter(|_| plain) {
                        out.push((d.name.clone(), f.clone(), kind));
                    }
                }
                walk(app, here, a, out);
                walk(app, here, b, out);
            }
            Expr::Not(a) | Expr::Part(_, a) | Expr::Days(a) => walk(app, here, a, out),
            Expr::In(a, items) => {
                walk(app, here, a, out);
                items.iter().for_each(|i| walk(app, here, i, out));
            }
            Expr::Agg { source: Source::All(d) | Source::Linked(d), item, cond, .. } => {
                for e in [item, cond].into_iter().flatten() {
                    walk(app, app.data(d), e, out);
                }
            }
            _ => {}
        }
    }
    // Each round can reveal more, and every round settles at least one field.
    loop {
        let mut found = Vec::new();
        for d in &app.data {
            d.calcs.iter().for_each(|c| walk(app, Some(d), &c.expr, &mut found));
        }
        app.totals.iter().for_each(|t| walk(app, None, &t.expr, &mut found));
        if found.is_empty() {
            return;
        }
        apply(&mut app.data, found);
    }
}

type Node = (Option<String>, String);

fn check_cycles(app: &App, lines: &HashMap<Node, usize>) -> Res<()> {
    fn deps(e: &Expr, here: &Option<String>, out: &mut Vec<Node>) {
        match e {
            Expr::Calc(n) => out.push((here.clone(), n.clone())),
            Expr::Total(n) => out.push((None, n.clone())),
            Expr::Days(a) | Expr::Not(a) | Expr::Part(_, a) => deps(a, here, out),
            Expr::Bin(_, a, b) => {
                deps(a, here, out);
                deps(b, here, out);
            }
            Expr::In(a, items) => {
                deps(a, here, out);
                items.iter().for_each(|i| deps(i, here, out));
            }
            Expr::Agg { source: Source::All(d) | Source::Linked(d), item, cond, .. } => {
                let there = Some(d.clone());
                for e in [item, cond].into_iter().flatten() {
                    deps(e, &there, out);
                }
            }
            _ => {}
        }
    }
    let mut graph: HashMap<Node, Vec<Node>> = HashMap::new();
    let calcs = app.data.iter().flat_map(|d| d.calcs.iter().map(move |c| (Some(d.name.clone()), c)));
    for (here, c) in calcs.chain(app.totals.iter().map(|c| (None, c))) {
        let mut out = Vec::new();
        deps(&c.expr, &here, &mut out);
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
                todo.extend(graph[&n].iter().cloned());
            }
        }
    }
    Ok(())
}

const PARTS: [&str; 9] = ["number", "chart", "table", "cards", "board", "calendar", "search", "highlight", "sort"];

/// The names a calculation can use, once the whole file is known.
type Calcs = [(Option<usize>, String)];

/// Resolves something written in a screen, and lets its usage tell what fields are, as in calculations.
fn in_screen(app: &mut App, calcs: &Calcs, line: usize, raw: &Raw, here: Option<usize>) -> Res<Expr> {
    let mut usage = Vec::new();
    let expr = Scope { data: &app.data, calcs, line }.resolve(raw, here, &mut usage)?;
    apply(&mut app.data, usage);
    Ok(expr)
}

fn apply(data: &mut [Data], usage: Vec<(String, String, Kind)>) {
    for (d, f, kind) in usage {
        let field = data.iter_mut().find(|x| x.name == d).and_then(|x| x.fields.iter_mut().find(|x| x.name == f));
        if let Some(field) = field.filter(|x| !x.fixed) {
            field.kind = kind;
        }
    }
}

fn names(d: &Data) -> impl Iterator<Item = &str> {
    d.fields.iter().map(|f| f.name.as_str()).chain(d.calcs.iter().map(|c| c.name.as_str()))
}

fn known(d: &Data, name: &str, line: usize) -> Res<()> {
    match d.field(name) {
        Some(Field { kind: Kind::Many(_), .. }) => {
            fail(line, format!("\"{name}\" is a list and can't be used here. Its items appear when the record is opened."))
        }
        None if d.calc(name).is_none() => fail(line, unknown(name, names(d))),
        _ => Ok(()),
    }
}

fn add_block(app: &mut App, b: RawBlock, calcs: &Calcs) -> Res<()> {
    let RawBlock { screen, word, parser: mut p } = b;
    let line = p.line;
    match word.as_str() {
        "number" => {
            let n = p.word("the name of a total")?;
            p.end()?;
            if !app.totals.iter().any(|t| t.name == n) {
                return fail(line, unknown(&n, app.totals.iter().map(|t| t.name.as_str())));
            }
            app.screens[screen].blocks.push(Block::Number(n));
        }
        "chart" => {
            let example = "Write a chart like: chart: sum(expense.amount) by category";
            let raw = p.expr()?;
            if !p.eat_word("by") {
                return fail(line, example);
            }
            let by = p.expr()?;
            p.end()?;
            let Raw::Agg(func, path, _) = &raw else { return fail(line, example) };
            let (func, path) = (func.clone(), path.clone());
            let value = in_screen(app, calcs, line, &raw, None)?;
            let here = app.data.iter().position(|d| d.name == path[0]);
            let group = in_screen(app, calcs, line, &by, here)?;
            let by_name = match (&by, &group) {
                (_, Expr::Part(Part::Month, _)) => "month".into(),
                (_, Expr::Part(Part::Year, _)) => "year".into(),
                (Raw::Name(n), _) => n.join("."),
                _ => return fail(line, "Split a chart by a name, a month or a year."),
            };
            let title = match path.get(1) {
                Some(what) if func == "sum" => what.clone(),
                Some(what) => format!("{func} {what}"),
                None => plural(&path[0]),
            };
            app.screens[screen].blocks.push(Block::Chart { value, by: group, title, by_name });
        }
        "table" | "cards" | "board" | "calendar" => {
            let n = p.word("the name of a data")?;
            let Some(at) = app.data.iter().position(|d| d.name == n) else {
                return fail(line, unknown(&n, app.data.iter().map(|d| d.name.as_str())));
            };
            let columns = match p.eat("(") {
                true => {
                    let c = p.words("a name")?;
                    p.expect(")")?;
                    c
                }
                false => {
                    let shown = |f: &&Field| !matches!(f.kind, Kind::Many(_));
                    app.data[at].fields.iter().filter(shown).map(|f| f.name.clone()).collect()
                }
            };
            for c in &columns {
                known(&app.data[at], c, line)?;
            }
            let shape = match word.as_str() {
                "table" => Shape::Table,
                "cards" => Shape::Cards,
                _ => {
                    let example = if word == "board" { "stage" } else { "date" };
                    if !p.eat_word("by") {
                        return fail(line, format!("Say how to split it, like: {word}: {n} by {example}"));
                    }
                    let by = p.word("a name")?;
                    known(&app.data[at], &by, line)?;
                    let field = app.data[at].fields.iter_mut().find(|f| f.name == by);
                    if word == "board" {
                        if !field.is_some_and(|f| matches!(f.kind, Kind::Choice(_))) {
                            return fail(line, format!("\"{by}\" needs a list of options to split a board."));
                        }
                        Shape::Board { by }
                    } else {
                        match field {
                            Some(f) if !f.fixed => f.kind = Kind::Date,
                            Some(f) if f.kind != Kind::Date => {
                                return fail(line, format!("\"{by}\" isn't a date, so it can't be placed in a calendar."))
                            }
                            _ => {}
                        }
                        Shape::Calendar { by }
                    }
                }
            };
            let cond = match p.eat_word("where") {
                true => {
                    let raw = p.expr()?;
                    Some(in_screen(app, calcs, line, &raw, Some(at))?)
                }
                false => None,
            };
            p.end()?;
            let view = View { shape, data: n, columns, cond, search: vec![], highlight: vec![], sort: None };
            app.screens[screen].blocks.push(Block::Records(view));
        }
        "search" | "highlight" | "sort" => {
            let names_ = p.words("a name")?;
            let down = word == "sort" && names_.len() == 1 && p.eat_word("down");
            p.end()?;
            let App { data, screens, .. } = app;
            let Some(Block::Records(view)) = screens[screen].blocks.last_mut() else {
                return fail(line, format!("Put \"{word}\" right after a table or cards."));
            };
            let owner = data.iter().find(|d| d.name == view.data).expect("data exists");
            if word != "sort" && !matches!(view.shape, Shape::Table | Shape::Cards) {
                return fail(line, format!("\"{word}\" only works after a table or cards."));
            }
            for n in &names_ {
                match word.as_str() {
                    "highlight" if owner.calc(n).is_none() => {
                        return fail(line, unknown(n, owner.calcs.iter().map(|c| c.name.as_str())))
                    }
                    "search" if owner.field(n).is_none() => {
                        return fail(line, unknown(n, owner.fields.iter().map(|f| f.name.as_str())))
                    }
                    _ => known(owner, n, line)?,
                }
            }
            match word.as_str() {
                "search" => view.search.extend(names_),
                "highlight" => view.highlight.extend(names_),
                _ if names_.len() > 1 => return fail(line, "Order by one name only."),
                _ => view.sort = names_.into_iter().next().map(|n| (n, down)),
            }
        }
        other => return fail(line, unknown(other, PARTS.into_iter())),
    }
    Ok(())
}
