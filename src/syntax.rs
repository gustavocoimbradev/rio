//! Turns text into lines, tokens and calculations. Names are not checked here.

use crate::lang::{Op, Part};

#[derive(Debug, Clone, PartialEq)]
pub struct Error {
    pub line: usize,
    pub message: String,
}

pub type Res<T> = Result<T, Error>;

pub fn fail<T>(line: usize, message: impl Into<String>) -> Res<T> {
    Err(Error { line, message: message.into() })
}

// ---------------------------------------------------------------- lines

/// A line and what is indented under it.
#[derive(Debug, Clone)]
pub struct Line {
    pub no: usize,
    pub toks: Vec<Tok>,
    pub under: Vec<Line>,
}

impl Line {
    pub fn parser(&self) -> Parser {
        Parser::new(self.toks.clone(), self.no)
    }
}

/// Joins lines while a bracket or a long text is open.
struct Joiner {
    open: i32,
    long: bool,
}

impl Joiner {
    fn feed(&mut self, text: &str) {
        let c: Vec<char> = text.chars().collect();
        let mut i = 0;
        let mut short: Option<char> = None;
        while i < c.len() {
            if c[i..].starts_with(&['"', '"', '"']) && short.is_none() {
                self.long = !self.long;
                i += 3;
                continue;
            }
            if self.long {
                i += 1;
                continue;
            }
            match c[i] {
                '\\' if short.is_some() => i += 1,
                q @ ('"' | '\'') if short.is_none() => short = Some(q),
                q if short == Some(q) => short = None,
                '(' | '[' | '{' if short.is_none() => self.open += 1,
                ')' | ']' | '}' if short.is_none() => self.open -= 1,
                _ => {}
            }
            i += 1;
        }
    }
    fn waiting(&self) -> bool {
        self.long || self.open > 0
    }
}

pub fn lines(source: &str) -> Res<Vec<Line>> {
    let mut flat: Vec<(usize, usize, Vec<Tok>)> = Vec::new();
    let mut all = source.trim_start_matches('\u{feff}').lines().enumerate();
    while let Some((i, first)) = all.next() {
        let no = i + 1;
        if first.trim().is_empty() {
            continue;
        }
        let mut text = first.to_string();
        let mut j = Joiner { open: 0, long: false };
        j.feed(first);
        while j.waiting() {
            let Some((_, more)) = all.next() else {
                let what = if j.long { "This long text is missing its closing \"\"\"." } else { "A bracket opened here is never closed." };
                return fail(no, what);
            };
            text.push('\n');
            text.push_str(more);
            j.feed(more);
        }
        if first.contains('\t') {
            return fail(no, "Use spaces instead of tabs.");
        }
        let indent = first.len() - first.trim_start_matches(' ').len();
        flat.push((no, indent, tokens(&text, no)?));
    }
    let mut at = 0;
    let out = nest(&flat, &mut at, 0, 0)?;
    Ok(out)
}

fn nest(flat: &[(usize, usize, Vec<Tok>)], at: &mut usize, indent: usize, depth: usize) -> Res<Vec<Line>> {
    let mut out: Vec<Line> = Vec::new();
    while let Some((no, i, toks)) = flat.get(*at) {
        if *i < indent {
            break;
        }
        if *i > indent {
            let Some(parent) = out.last_mut() else {
                return fail(*no, "This line is indented, but nothing above it can hold it.");
            };
            if depth > 60 {
                return fail(*no, "This is nested too deeply.");
            }
            parent.under = nest(flat, at, *i, depth + 1)?;
            if let Some((no, i, _)) = flat.get(*at) {
                if *i > indent {
                    return fail(*no, "This line doesn't line up with the ones above it.");
                }
            }
            continue;
        }
        out.push(Line { no: *no, toks: toks.clone(), under: vec![] });
        *at += 1;
    }
    Ok(out)
}

// ---------------------------------------------------------------- tokens

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Word(String),
    Num(f64),
    Str(String),
    Sym(&'static str),
}

pub fn show(tok: &Tok) -> String {
    match tok {
        Tok::Word(w) => w.clone(),
        Tok::Num(n) => n.to_string(),
        Tok::Str(s) => format!("\"{s}\""),
        Tok::Sym(s) => s.to_string(),
    }
}

/// Takes away the indentation a long text has only because of where it is written.
fn dedent(text: &str) -> String {
    let text = text.strip_prefix('\n').unwrap_or(text);
    let lines: Vec<&str> = text.split('\n').collect();
    let margin = lines.iter().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start_matches(' ').len()).min();
    let cut: Vec<&str> = lines.iter().map(|l| l.get(margin.unwrap_or(0)..).unwrap_or("")).collect();
    cut.join("\n").trim_end().to_string()
}

/// `#1e90ff`, only right after something that waits for a value. Elsewhere it is a comment.
fn color(rest: &[char], before: Option<&Tok>) -> Option<String> {
    let waiting = match before {
        Some(Tok::Sym(s)) => matches!(*s, ":" | "," | "=" | "["),
        Some(Tok::Word(w)) => matches!(w.as_str(), "then" | "else" | "solid" | "dashed" | "dotted"),
        _ => false,
    };
    if !waiting || rest.first() != Some(&'#') {
        return None;
    }
    let size = rest[1..].iter().take_while(|c| c.is_alphanumeric()).count();
    let fine = matches!(size, 3 | 4 | 6 | 8) && rest[1..=size].iter().all(char::is_ascii_hexdigit);
    fine.then(|| rest[..=size].iter().collect())
}

pub fn tokens(text: &str, line: usize) -> Res<Vec<Tok>> {
    const SYMS: [&str; 21] = [
        "<=", ">=", "==", "!=", "<", ">", "=", "+", "-", "*", "/", "%", "(", ")", "[", "]", "{", "}", ",", ":", ".",
    ];
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == ' ' || c == '\n' {
            i += 1;
        } else if chars[i..].starts_with(&['"', '"', '"']) {
            let start = i + 3;
            i = start;
            while i < chars.len() && !chars[i..].starts_with(&['"', '"', '"']) {
                i += 1;
            }
            out.push(Tok::Str(dedent(&chars[start..i.min(chars.len())].iter().collect::<String>())));
            i += 3;
        } else if c == '"' || c == '\'' {
            let mut s = String::new();
            i += 1;
            loop {
                match chars.get(i) {
                    None | Some('\n') => return fail(line, "This text is missing its closing quote."),
                    Some(q) if *q == c => break,
                    Some('\\') => {
                        i += 1;
                        match chars.get(i) {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some(c @ ('"' | '\'' | '\\')) => s.push(*c),
                            Some(c) => s.extend(['\\', *c]),
                            None => return fail(line, "This text is missing its closing quote."),
                        }
                    }
                    Some(c) => s.push(*c),
                }
                i += 1;
            }
            i += 1;
            out.push(Tok::Str(s));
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
        } else if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            out.push(Tok::Word(chars[start..i].iter().collect()));
        } else if let Some(hex) = color(&chars[i..], out.last()) {
            i += hex.len();
            out.push(Tok::Str(hex));
        } else if c == '#' {
            return fail(line, "rio has no comments. Remove everything from \"#\" on.");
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

// ---------------------------------------------------------------- calculations, before names are checked

#[derive(Debug, Clone)]
pub enum Raw {
    Num(f64),
    Str(String),
    Name(String),
    Days(Box<Raw>),
    Not(Box<Raw>),
    Neg(Box<Raw>),
    Part(Part, Box<Raw>),
    Bin(Op, Box<Raw>, Box<Raw>),
    In(Box<Raw>, Vec<Raw>),
    Within(Box<Raw>, Box<Raw>),
    If(Box<Raw>, Box<Raw>, Box<Raw>),
    List(Vec<Raw>),
    Map(Vec<(String, Raw)>),
    Get(Box<Raw>, String),
    At(Box<Raw>, Box<Raw>),
    Query { list: Box<Raw>, cond: Option<Box<Raw>>, sort: Option<(String, bool)>, limit: Option<Box<Raw>> },
    Call(String, Vec<Raw>, Vec<(String, Raw)>),
    Add(String, Vec<(String, Raw)>),
}

#[derive(Debug, Clone)]
pub struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    pub line: usize,
    depth: usize,
}

impl Parser {
    pub fn new(toks: Vec<Tok>, line: usize) -> Self {
        Parser { toks, pos: 0, line, depth: 0 }
    }
    pub fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    pub fn peek_at(&self, ahead: usize) -> Option<&Tok> {
        self.toks.get(self.pos + ahead)
    }
    pub fn next(&mut self) -> Option<Tok> {
        self.pos += 1;
        self.toks.get(self.pos - 1).cloned()
    }
    pub fn eat(&mut self, sym: &str) -> bool {
        let hit = matches!(self.peek(), Some(Tok::Sym(s)) if *s == sym);
        self.pos += hit as usize;
        hit
    }
    pub fn is_word(&self, word: &str) -> bool {
        matches!(self.peek(), Some(Tok::Word(w)) if w == word)
    }
    pub fn eat_word(&mut self, word: &str) -> bool {
        let hit = self.is_word(word);
        self.pos += hit as usize;
        hit
    }
    /// Whether this line gives a value to a name: it has a "=" outside any brackets.
    pub fn gives(&self) -> bool {
        let mut depth = 0;
        self.toks[self.pos.min(self.toks.len())..].iter().any(|t| {
            match t {
                Tok::Sym("(" | "[" | "{") => depth += 1,
                Tok::Sym(")" | "]" | "}") => depth -= 1,
                _ => {}
            }
            depth == 0 && matches!(t, Tok::Sym("="))
        })
    }
    /// Takes `(a, b)` without reading it: the pieces of each value.
    pub fn pieces(&mut self) -> Res<Vec<Vec<Tok>>> {
        let mut out = vec![Vec::new()];
        let mut depth = 0;
        if !self.eat("(") {
            return Ok(vec![]);
        }
        loop {
            match self.next() {
                None => return fail(self.line, "Expected \")\" at the end of the line."),
                Some(Tok::Sym(")")) if depth == 0 => break,
                Some(Tok::Sym(",")) if depth == 0 => out.push(Vec::new()),
                Some(t) => {
                    depth += matches!(t, Tok::Sym("(" | "[" | "{")) as i32 - matches!(t, Tok::Sym(")" | "]" | "}")) as i32;
                    out.last_mut().expect("starts with one").push(t);
                }
            }
        }
        out.retain(|v| !v.is_empty());
        Ok(out)
    }
    pub fn done(&self) -> bool {
        self.peek().is_none()
    }
    pub fn expect(&mut self, sym: &str) -> Res<()> {
        if self.eat(sym) {
            return Ok(());
        }
        match self.peek() {
            Some(t) => fail(self.line, format!("Expected \"{sym}\" but found \"{}\".", show(t))),
            None => fail(self.line, format!("Expected \"{sym}\" at the end of the line.")),
        }
    }
    pub fn word(&mut self, what: &str) -> Res<String> {
        match self.peek().cloned() {
            Some(Tok::Word(w)) => {
                self.pos += 1;
                Ok(w)
            }
            Some(t) => fail(self.line, format!("Expected {what} but found \"{}\".", show(&t))),
            None => fail(self.line, format!("Expected {what} at the end of the line.")),
        }
    }
    pub fn text(&mut self, what: &str) -> Res<String> {
        match self.peek().cloned() {
            Some(Tok::Str(s)) if !s.trim().is_empty() => {
                self.pos += 1;
                Ok(s)
            }
            _ => fail(self.line, format!("Expected {what} in quotes.")),
        }
    }
    pub fn end(&self) -> Res<()> {
        match self.peek() {
            None => Ok(()),
            Some(t) => fail(self.line, format!("I don't understand \"{}\" here.", show(t))),
        }
    }
    pub fn words(&mut self, what: &str) -> Res<Vec<String>> {
        let mut out = vec![self.word(what)?];
        while self.eat(",") {
            out.push(self.word(what)?);
        }
        Ok(out)
    }

    /// The same, where a space is enough between them.
    pub fn names(&mut self, what: &str) -> Res<Vec<String>> {
        let mut out = vec![self.word(what)?];
        while self.eat(",") || matches!(self.peek(), Some(Tok::Word(_))) {
            out.push(self.word(what)?);
        }
        Ok(out)
    }

    /// A calculation, followed by `where`, `sort` and `limit` when it is a list.
    pub fn full(&mut self) -> Res<Raw> {
        let list = self.expr()?;
        let cond = if self.eat_word("where") { Some(Box::new(self.expr()?)) } else { None };
        let sort = if self.eat_word("sort") {
            let by = self.word("a name")?;
            Some((by, self.eat_word("down")))
        } else {
            None
        };
        let limit = if self.eat_word("limit") { Some(Box::new(self.add()?)) } else { None };
        if cond.is_none() && sort.is_none() && limit.is_none() {
            return Ok(list);
        }
        Ok(Raw::Query { list: Box::new(list), cond, sort, limit })
    }

    /// The value of a setting: a calculation, or words and sizes as in `1px solid red`.
    pub fn setting(&mut self, name: &str) -> Res<Raw> {
        const UNITS: [&str; 15] =
            ["px", "rem", "em", "vh", "vw", "vmin", "vmax", "fr", "s", "ms", "deg", "turn", "ch", "pt", "dvh"];
        // What comes before only says when: phone_padding is a padding.
        let name = ["phone_", "hover_", "focus_", "active_", "dark_"].iter().find_map(|p| name.strip_prefix(p)).unwrap_or(name);
        let free = ["grid_column", "grid_row", "grid_area", "aspect_ratio"].contains(&name);
        let sized = ["padding", "margin", "gap", "border_radius", "radius", "inset"].iter().any(|p| name.starts_with(p));
        let rest = &self.toks[self.pos.min(self.toks.len())..];
        let stop = |t: &Tok| matches!(t, Tok::Sym(",")) || matches!(t, Tok::Word(w) if ["as", "with", "do"].contains(&w.as_str()));
        let mine: Vec<&Tok> = rest.iter().take_while(|t| !stop(t)).collect();
        let plain = |t: &&Tok| match t {
            Tok::Word(w) => !["if", "then", "else", "and", "or", "not", "in"].contains(&w.as_str()),
            Tok::Num(_) | Tok::Str(_) | Tok::Sym("%") => true,
            Tok::Sym("-") => true,
            Tok::Sym("/") => free,
            _ => false,
        };
        let minus_first = matches!(mine.first(), Some(Tok::Sym("-")));
        // Two numbers in a row are never a calculation, so in `0 -18 14` the minus belongs to the 18.
        let listed = sized && mine.windows(2).any(|w| matches!(w, [Tok::Num(_), Tok::Num(_)]));
        let negative = |i: usize| {
            matches!(mine[i], Tok::Sym("-")) && matches!(mine.get(i + 1), Some(Tok::Num(_)))
                && i > 0 && (matches!(mine[i - 1], Tok::Sym("/")) || (listed && matches!(mine[i - 1], Tok::Num(_))))
        };
        let dangling = |i: usize| match mine[i] {
            Tok::Sym("-") if negative(i) => false,
            // A minus only belongs between words, and a percent sign only after a number.
            Tok::Sym("-") => i == 0 || !matches!((mine[i - 1], mine.get(i + 1)), (Tok::Word(_), Some(Tok::Word(_)))),
            Tok::Sym("%") => i == 0 || !matches!(mine[i - 1], Tok::Num(_)) || matches!(mine.get(i + 1), Some(Tok::Sym(_))),
            _ => false,
        };
        let modulo = mine.len() == 3 && matches!(mine[1], Tok::Sym("%"));
        if mine.len() < 2 || minus_first || modulo || !mine.iter().all(plain) || (0..mine.len()).any(dangling) {
            return self.expr();
        }
        let mut out = String::new();
        for (i, t) in mine.iter().enumerate() {
            let glue = match t {
                Tok::Word(w) => {
                    (UNITS.contains(&w.as_str()) && matches!(mine[i.max(1) - 1], Tok::Num(_)) && i > 0)
                        || (i > 0 && matches!(mine[i - 1], Tok::Sym("-")))
                }
                Tok::Sym("-") if negative(i) => false,
                Tok::Sym("%") | Tok::Sym("-") => true,
                Tok::Num(_) if i > 0 && negative(i - 1) => true,
                _ => i == 0,
            };
            if !glue && !out.is_empty() {
                out.push(' ');
            }
            match t {
                Tok::Str(s) => out.push_str(s),
                Tok::Word(w) => out.push_str(&w.replace('_', "-")),
                t => out.push_str(&show(t)),
            }
            let unit = matches!(mine.get(i + 1), Some(Tok::Sym("%")))
                || matches!(mine.get(i + 1), Some(Tok::Word(w)) if UNITS.contains(&w.as_str()));
            if sized && !unit && matches!(t, Tok::Num(n) if *n != 0.0) {
                out.push_str("px");
            }
        }
        self.pos += mine.len();
        Ok(Raw::Str(out))
    }

    pub fn expr(&mut self) -> Res<Raw> {
        self.depth += 1;
        if self.depth > 50 {
            return fail(self.line, "This calculation is nested too deeply.");
        }
        let out = if self.eat_word("if") {
            let cond = self.expr()?;
            if !self.eat_word("then") {
                return fail(self.line, "Write it like: if done then \"yes\" else \"no\".");
            }
            let yes = self.expr()?;
            let no = if self.eat_word("else") { self.expr()? } else { Raw::Name("empty".into()) };
            Raw::If(Box::new(cond), Box::new(yes), Box::new(no))
        } else {
            let mut left = self.and()?;
            while self.eat_word("or") {
                left = Raw::Bin(Op::Or, Box::new(left), Box::new(self.and()?));
            }
            left
        };
        self.depth -= 1;
        Ok(out)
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
        if self.eat_word("is") {
            let not = self.eat_word("not");
            if self.is_word("in") {
                let found = self.among(left)?;
                return Ok(if not { Raw::Not(Box::new(found)) } else { found });
            }
            return Ok(Raw::Bin(if not { Op::Ne } else { Op::Eq }, Box::new(left), Box::new(self.add()?)));
        }
        if self.is_word("in") {
            return self.among(left);
        }
        if matches!(self.peek(), Some(Tok::Sym("="))) {
            return fail(self.line, "Use \"is\" to compare. \"=\" only gives a name to a value.");
        }
        if matches!(self.peek(), Some(Tok::Sym("==" | "!="))) {
            return fail(self.line, "Compare with words: is and is not, like: stage is \"Won\"");
        }
        let ops = [("<=", Op::Le), (">=", Op::Ge), ("<", Op::Lt), (">", Op::Gt)];
        for (sym, op) in ops {
            if self.eat(sym) {
                return Ok(Raw::Bin(op, Box::new(left), Box::new(self.add()?)));
            }
        }
        Ok(left)
    }
    /// `x in (a, b)` and `x in list`, from the `in` on.
    fn among(&mut self, left: Raw) -> Res<Raw> {
        self.pos += 1;
        if self.eat("(") {
            let mut items = vec![self.add()?];
            while self.eat(",") {
                items.push(self.add()?);
            }
            self.expect(")")?;
            return Ok(Raw::In(Box::new(left), items));
        }
        Ok(Raw::Within(Box::new(left), Box::new(self.add()?)))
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
        let mut left = self.postfix()?;
        loop {
            let op = if self.eat("*") {
                Op::Mul
            } else if self.eat("/") {
                Op::Div
            } else if self.eat("%") {
                Op::Rem
            } else {
                return Ok(left);
            };
            left = Raw::Bin(op, Box::new(left), Box::new(self.postfix()?));
        }
    }
    pub fn postfix(&mut self) -> Res<Raw> {
        let mut out = self.atom()?;
        loop {
            if self.eat(".") {
                out = Raw::Get(Box::new(out), self.word("a name after \".\"")?);
            } else if self.eat("[") {
                let at = self.full()?;
                self.expect("]")?;
                out = Raw::At(Box::new(out), Box::new(at));
            } else {
                return Ok(out);
            }
        }
    }
    /// What goes in the parentheses of a call: values, then named values.
    fn args(&mut self) -> Res<(Vec<Raw>, Vec<(String, Raw)>)> {
        let (mut plain, mut named) = (Vec::new(), Vec::new());
        while !self.eat(")") {
            if matches!((self.peek(), self.peek_at(1)), (Some(Tok::Word(_)), Some(Tok::Sym(":")))) {
                let name = self.word("a name")?;
                self.expect(":")?;
                named.push((name, self.full()?));
            } else if named.is_empty() {
                plain.push(self.full()?);
            } else {
                return fail(self.line, "Put the values with names after the ones without.");
            }
            if !self.eat(",") {
                self.expect(")")?;
                break;
            }
        }
        Ok((plain, named))
    }
    /// `with name: "Ana", age: 30`, the same as in parentheses.
    pub fn with(&mut self) -> Res<Vec<(String, Raw)>> {
        let mut named = Vec::new();
        if self.eat_word("with") {
            loop {
                let name = self.word("a name")?;
                self.expect(":")?;
                named.push((name, self.full()?));
                if !self.eat(",") {
                    break;
                }
            }
        }
        Ok(named)
    }
    fn atom(&mut self) -> Res<Raw> {
        self.depth += 1;
        if self.depth > 100 {
            return fail(self.line, "This calculation is nested too deeply.");
        }
        let out = self.atom_();
        self.depth -= 1;
        out
    }
    fn atom_(&mut self) -> Res<Raw> {
        if self.eat("(") {
            let inner = self.full()?;
            self.expect(")")?;
            return Ok(inner);
        }
        if self.eat("-") {
            return Ok(Raw::Neg(Box::new(self.postfix()?)));
        }
        if self.eat("[") {
            let mut items = Vec::new();
            while !self.eat("]") {
                items.push(self.full()?);
                if !self.eat(",") {
                    self.expect("]")?;
                    break;
                }
            }
            return Ok(Raw::List(items));
        }
        if self.eat("{") {
            let mut items = Vec::new();
            while !self.eat("}") {
                let key = match self.next() {
                    Some(Tok::Word(w)) => w,
                    Some(Tok::Str(s)) => s,
                    _ => return fail(self.line, "Write names and values like: {name: \"Ana\", age: 30}."),
                };
                self.expect(":")?;
                items.push((key, self.full()?));
                if !self.eat(",") {
                    self.expect("}")?;
                    break;
                }
            }
            return Ok(Raw::Map(items));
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
                // `add where open` is about something called add. `add where(name: "Ana")` creates one.
                let joins = |w: &str| ["where", "sort", "limit", "by", "as", "with", "do", "and", "or", "in", "is", "then", "else"].contains(&w);
                let creates = match (self.peek(), self.peek_at(1)) {
                    (Some(Tok::Word(n)), _) if !joins(n) => true,
                    (Some(Tok::Word(_)), Some(Tok::Sym("("))) => matches!(self.peek_at(3), Some(Tok::Sym(":"))),
                    _ => false,
                };
                if w == "add" && creates {
                    let data = self.word("the name of a list")?;
                    let named = if self.eat("(") {
                        let (plain, named) = self.args()?;
                        if !plain.is_empty() {
                            return fail(self.line, format!("Say what each value is, like: add {data}(name: \"Ana\")."));
                        }
                        named
                    } else {
                        self.with()?
                    };
                    return Ok(Raw::Add(data, named));
                }
                if self.eat("(") {
                    let (mut plain, named) = self.args()?;
                    let part = match w.as_str() {
                        "month" => Some(Part::Month),
                        "year" => Some(Part::Year),
                        "days" => {
                            if plain.len() == 1 {
                                return Ok(Raw::Days(Box::new(plain.remove(0))));
                            }
                            None
                        }
                        _ => None,
                    };
                    if let (Some(part), 1) = (part, plain.len()) {
                        return Ok(Raw::Part(part, Box::new(plain.remove(0))));
                    }
                    return Ok(Raw::Call(w, plain, named));
                }
                Ok(Raw::Name(w))
            }
            Some(t) => fail(self.line, format!("I don't understand \"{}\" here.", show(&t))),
            None => fail(self.line, "This line ends too early."),
        }
    }
}

// ---------------------------------------------------------------- suggestions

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

pub fn unknown<'a>(name: &str, known: impl Iterator<Item = &'a str>) -> String {
    let best = known.map(|k| (distance(name, k), k)).min();
    match best {
        Some((d, k)) if d <= 2 && d < name.chars().count() => {
            format!("I don't know \"{name}\". Did you mean \"{k}\"?")
        }
        _ => format!("I don't know \"{name}\"."),
    }
}
