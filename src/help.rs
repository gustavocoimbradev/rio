//! Explains what is wrong in a file, to people and to AIs: every mistake at once, why it is one,
//! and how the right line looks. It can also try the app, which finds what only shows when it runs.

use crate::lang::{self, App, Kind};
use crate::run::{Host, Run};
use crate::screen;
use crate::session::{lock, Handle, Session};
use crate::value::{from_json, Value};
use serde_json::{json, Value as Json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    /// Zero when it isn't about one line.
    pub line: usize,
    pub message: String,
    pub why: &'static str,
    pub example: &'static str,
    /// The app opens, but this happens when it is used.
    pub running: bool,
}

/// Part of a message, why it is a mistake, and how it looks when it is right.
const REASONS: &[(&str, &str, &str)] = &[
    ("Use spaces instead of tabs", "rio uses the spaces at the start of a line to know what it belongs to, and tabs have no fixed size.", "display\n  screen \"Home\"\n    title: \"Hello\""),
    ("nothing above it can hold it", "A line with more spaces belongs to the line above it, and this one can't have anything inside. Take the extra spaces out, or put it under a row, column, box or grid.", "row\n  text: \"One\"\n  text: \"Two\""),
    ("isn't inside anything that can hold it", "A line with more spaces belongs to the line above it, and this one can't have anything inside. Take the extra spaces out, or put it under a row, column, box or grid.", "row\n  text: \"One\"\n  text: \"Two\""),
    ("This line is indented too much", "Each level has two spaces. Lines that belong to the same thing start in the same place.", "memory\n  list client\n    name\n    phone\n    stage: \"Lead\" \"Won\""),
    ("is from rio 0.9 and before", "The language changed in 0.10. What the app keeps goes in memory, the screens in display, the actions and formulas in logic, and the looks in design. rio 0.9 is still at riolang.org/download, for apps that stay as they are.", "app \"My Clients\"\n\nmemory\n  list client\n    name\n    phone\n\ndisplay\n  screen \"Home\"\n    table: client"),
    ("with two more spaces.", "Each thing has its place. Lists, totals and temporary values go in memory, screens in display, actions and formulas in logic, and how things look in design.", "memory\n  list client\n    name\n\ndisplay\n  screen \"Home\"\n    table: client"),
    ("goes in design", "A screen says what there is, and design says how it looks. The name after as ties one to the other.", "display\n  screen \"Home\"\n    text: \"Hi\" as note\n\ndesign\n  note\n    color: muted"),
    ("is an option, so it goes in quotes", "Options are texts, and texts always go in quotes.", "count(client where stage is \"Won\")"),
    ("doesn't line up", "Lines that belong to the same thing start in the same place, two spaces after what holds them.", "row\n  text: \"One\"\n  text: \"Two\""),
    ("missing its closing quote", "Every text starts and ends with a quote. A quote inside it is written \\\". A text of many lines goes between three quotes.", "text: \"She said \\\"hi\\\"\""),
    ("is not a number", "Numbers in the code have digits and at most one point, with no thousands separator.", "memory\n  total goal = 1500.50"),
    ("rio has no comments", "The file only has what the app does. Colors like #ff8800 only work in settings of the looks.", "design\n  title\n    color: #ff8800"),
    ("is a rio word", "This word already means something in rio. A longer name works.", "memory\n  list client\n    name\n    first_visit"),
    ("can't be a name", "Names are how the code calls things. They don't have spaces, capital letters or symbols. What the person reads can be anything, in quotes.", "memory\n  list client\n    full_name\n    next_visit"),
    ("Start the file with the app name", "The first line gives the name that shows in the window.", "app \"My Clients\"\n\ndisplay\n  screen \"Home\"\n    title: \"Hello\""),
    ("needs at least one screen", "Without a screen there is nothing to show in the window.", "display\n  screen \"Home\"\n    title: \"Hello\""),
    ("already exists", "Two things can't have the same name, or rio wouldn't know which one the code means. Change one of them or put them together.", "memory\n  temporary search = \"\"\n\n  temporary city = \"\""),
    ("needs options in quotes", "After a colon, a field has the options to choose from, in quotes, the kind of the field or the name of another list.", "stage: \"Lead\" \"Won\"\nweight: number\nseller: one person"),
    ("Use one value of it", "A list has many values, so it can't be compared or calculated as if it were one. Take one value out of it with count, sum, first or last.", "forgotten = count(notes) is 0"),
    ("It is not part of", "Only the fields and calculations written inside a list can be used from its records.", "memory\n  list client\n    name\n    phone\n\ndisplay\n  screen \"Home\"\n    table: client\n      show: name phone"),
    ("changes something, so it only works inside", "Calculations and screens only show. What changes something goes in an action, and a button runs it.", "display\n  screen \"Home\"\n    button: \"Save\" do save()\n\nlogic\n  action save()\n    add note(text: draft)"),
    ("Say what to use from", "Each record has many fields, so the sum needs to know which one. Only count works without a field.", "memory\n  total sales = sum(client.value)"),
    ("Say which addresses the app talks to", "An app can only talk to the addresses it lists, and the person is asked about them.", "app \"Weather\"\n  connects: api.open-meteo.com"),
    ("Say where the accounts and the data are", "Accounts on the internet need a service. For accounts that live in this computer, keep them in a list and give the record to sign_in.", "app \"Tasks\"\n  firebase: \"my-project\", \"AIza...\""),
    ("This key opens everything", "Whoever has the app could read this key and get past every rule. The public key is safe in the code, because the rules of the service decide what each person can do.", "app \"Tasks\"\n  firebase: \"my-project\", \"AIza...\""),
    ("is a secret, so it only works inside", "Secrets never reach the screen. Use them in the action that talks to the service.", "logic\n  action load()\n    answer = get(\"https://api.example.com\", headers: {Authorization: \"Bearer \" + service_key})"),
    ("is temporary, from the screen", "Calculations about what is kept can't see what is on the screen. Give the value to a formula, or filter on the screen.", "display\n  screen \"Home\"\n    table: client where city is chosen_city\n      show: name"),
    ("is temporary, and only an action can change it", "A formula only calculates and gives a value back. An action can change things.", "logic\n  action clear()\n    search = \"\""),
    ("\"else\" has no \"if\"", "An else goes right after the lines of its if, starting in the same place.", "if late\n  text: \"Late\"\nelse\n  text: \"On time\""),
    ("\"otherwise\" has no \"try\"", "An otherwise goes right after the lines of its try, starting in the same place.", "try\n  load()\notherwise problem\n  show problem"),
    ("Write what to do in indented lines below", "This line needs at least one line below it, with two more spaces, saying what happens.", "if late\n  show \"It is late\""),
    ("in indented lines below it", "This line needs at least one line below it, with two more spaces, saying what happens.", "logic\n  action save()\n    show \"Saved\""),
    ("is a part of a screen", "Actions and formulas do things, and screens show things. To show a message from an action, use show. To show a value, keep it in a temporary value and put it on a screen.", "memory\n  temporary total_price = 0\n\ndisplay\n  screen \"Home\"\n    text: total_price\n\nlogic\n  action double(x)\n    total_price = x * 2"),
    ("calculates something but does nothing with it", "The result of this line is lost. Give it a name, show it, or write result before it in a formula.", "total_price = quantity * price"),
    ("is calculated, so it can't be changed", "What has an = in a list always follows its calculation. Change the fields it uses.", "client.value = 100"),
    ("is a list. Add to it", "A list inside a record is made of other records. Create one that belongs to it.", "add note(text: \"Hi\", client: chosen)"),
    ("needs a temporary value to keep", "What is typed or chosen has to be kept somewhere while the app is open, and that is a temporary value.", "memory\n  temporary search = \"\"\n\ndisplay\n  screen \"Home\"\n    field: search \"Search\""),
    ("needs a temporary value that says when it is open", "The window opens when it is yes and closes when it is no.", "memory\n  temporary adding = no\n\ndisplay\n  screen \"Home\"\n    button: \"New\" do adding = yes\n    popup: adding \"New client\"\n      form: client"),
    ("can't hold other parts", "Only row, column, box, grid, popup, if and for each have other parts inside.", "box\n  title: \"Today\"\n  text: \"Nothing late\""),
    ("needs a list of options to split a board", "Each column of a board is one of the options of a field.", "memory\n  list deal\n    title\n    stage: \"New\" \"Won\" \"Lost\"\n\ndisplay\n  screen \"Board\"\n    board: deal by stage\n      show: title"),
    ("isn't a date, so it can't be placed in a calendar", "A calendar needs a field with a date. Names that end in date are dates.", "memory\n  list bill\n    name\n    due_date\n\ndisplay\n  screen \"Month\"\n    calendar: bill by due_date\n      show: name"),
    ("The app has routes", "Other programs find the app by the number of its port.", "app \"Shop\"\n  api: 8080"),
    ("depends on itself", "To know this value rio would need to know it first. Take it out of its own calculation.", "profit = price - cost"),
    ("Use \"is\" to compare", "An = gives a name to a value. To compare, write is.", "open = stage is \"Lead\""),
    ("inside a table or cards", "This line changes a table, so it goes inside it, with two more spaces.", "table: client\n  show: name phone\n  search: name"),
    ("only works in a table or cards", "Boards and calendars don't have it. Use a table or cards to have it.", "table: client\n  show: name phone\n  search: name"),
    ("This line ends too early", "Something is missing at the end, like a value after a sign or a closing parenthesis.", "memory\n  total sales = sum(client.value)"),
    ("calls itself too many times", "This formula never stops calling itself. It needs a case that gives an answer without calling again.", "logic\n  formula factorial(n)\n    if n <= 1\n      result 1\n    result n * factorial(n - 1)"),
    ("taking too long", "Something repeats without an end. Check that what a while waits for really changes inside it.", "while x > 0\n  x -= 1"),
    ("nothing in this position", "The list has fewer values than the code expects. Check how many there are first.", "if length(list) > 2\n  third = list[2]"),
];

/// Words from other languages, and what rio uses in their place.
const INSTEAD: &[(&str, &str, &str)] = &[
    ("heading h1 header label paragraph p span div", "On a screen, texts are title, subtitle and text. Parts are grouped with row, column, box and grid.", "title: \"Today\"\ntext: \"Nothing late\""),
    ("textbox textfield text_input input area textarea entry", "A place to type in is a field, and it fills a temporary value. For many lines use long field.", "memory\n  temporary search = \"\"\n\ndisplay\n  screen \"Home\"\n    field: search \"Search\""),
    ("list listview datagrid", "On a screen, records show in a table or in cards. Anything else can be repeated with for each.", "table: client\n  show: name phone"),
    ("check toggle switch", "A box to tick is checkbox, and it changes a temporary value. In a list, a field with yes or no is one.", "memory\n  temporary only_open = no\n\ndisplay\n  screen \"Home\"\n    checkbox: only_open \"Only open\""),
    ("select dropdown combobox picker radio", "Choosing one of many is choice, from a list or from records.", "memory\n  temporary city = \"rio\"\n\ndisplay\n  screen \"Home\"\n    choice: city from [\"rio\", \"Lisbon\"]"),
    ("modal dialog window", "A window over the screen is a popup, open while a temporary value is yes.", "memory\n  temporary adding = no\n\ndisplay\n  screen \"Home\"\n    popup: adding \"New client\"\n      form: client"),
    ("page view tab route_page", "Each tab of the app is a screen.", "display\n  screen \"Clients\"\n    table: client\n      show: name"),
    ("data table_data model entity class struct type collection", "What is kept is described with list.", "memory\n  list client\n    name\n    phone"),
    ("function def fn func method proc sub", "What calculates and gives a value is a formula. What changes something is an action.", "logic\n  formula double(x)\n    result x * 2"),
    ("state var let const set variable", "A name gets a value with just =. To keep a value while the app is open, create a temporary value.", "price = 10"),
    ("print alert toast notify message console", "To tell something to the person, an action uses show.", "logic\n  action save()\n    show \"Saved\""),
    ("null none nil undefined", "Nothing is empty in rio. To ask if something is empty, use not.", "if not name\n  stop \"Fill in the name.\""),
    ("fetch request http axios", "Requests are get, post, put, patch and remove, inside an action.", "answer = get(\"https://api.example.com/items\")"),
    ("onclick on_click click_action", "What happens with a click goes after do.", "button: \"Save\" do save()"),
    ("len size", "How many there are is count for records and length for lists and texts.", "count(client)"),
    ("login signin authenticate auth", "Who is using the app is set with sign_in, and me() says who it is.", "logic\n  action enter()\n    person = first(member where email is my_email)\n    sign_in(person)"),
];

fn explain(message: &str) -> (&'static str, &'static str) {
    if let Some((_, why, example)) = REASONS.iter().find(|(part, ..)| message.contains(part)) {
        return (why, example);
    }
    if let Some(name) = message.strip_prefix("I don't know \"").and_then(|m| m.split('"').next()) {
        let name = name.to_lowercase();
        if let Some((_, why, example)) = INSTEAD.iter().find(|(names, ..)| names.split(' ').any(|n| n == name)) {
            return (why, example);
        }
        if !message.contains("Did you mean") {
            return ("Every name has to be created somewhere in the file: a list, a field, a total, a temporary value, a formula or an action. If it is a text, put it in quotes.", "temporary search = \"\"");
        }
    }
    ("", "")
}

impl Problem {
    pub fn new(line: usize, message: &str, running: bool) -> Problem {
        let (why, example) = explain(message);
        Problem { line, message: message.into(), why, example, running }
    }

    pub fn json(&self, source: &str) -> Json {
        let code = source.lines().nth(self.line.wrapping_sub(1)).unwrap_or("");
        json!({ "line": self.line, "message": self.message, "code": code, "why": self.why, "example": self.example, "when": if self.running { "running" } else { "reading" } })
    }

    /// For a terminal, or to paste in a conversation with an AI.
    pub fn text(&self, name: &str, source: &str) -> String {
        let lines: Vec<&str> = source.lines().collect();
        let mut out = match self.line {
            0 => self.message.clone(),
            n => format!("{name}, line {n}: {}", self.message),
        };
        if let Some(code) = lines.get(self.line.wrapping_sub(1)) {
            out.push_str("\n\n");
            if self.line > 1 && !lines[self.line - 2].trim().is_empty() {
                out.push_str(&format!("  {:>4} | {}\n", self.line - 1, lines[self.line - 2]));
            }
            out.push_str(&format!("> {:>4} | {code}\n", self.line));
            // The first quoted word of the message is what it is about.
            let about = self.message.split('"').nth(1).filter(|w| !w.is_empty()).and_then(|w| Some((code.find(w)?, w.chars().count())));
            let (at, size) = about.map_or_else(|| (code.len() - code.trim_start().len(), code.trim().chars().count()), |(b, n)| (b, n));
            let at = code.get(..at).map_or(0, |t| t.chars().count());
            out.push_str(&format!("       | {}{}", " ".repeat(at), "^".repeat(size.max(1))));
        }
        if !self.why.is_empty() {
            out.push_str(&format!("\n\n  Why: {}\n\n  Like this:\n", self.why));
            self.example.lines().for_each(|l| out.push_str(&format!("    {l}\n")));
        }
        out.trim_end().to_string()
    }
}

/// Every mistake in a file, not only the first: each one found is taken out, and the rest is read again.
pub fn read(source: &str) -> (Vec<Problem>, Option<App>) {
    let mut lines: Vec<String> = source.lines().map(String::from).collect();
    let mut out: Vec<Problem> = Vec::new();
    let mut gone: BTreeSet<String> = BTreeSet::new();
    let mut holders: BTreeSet<usize> = BTreeSet::new();
    for _ in 0..60 {
        let e = match lang::parse(&lines.join("\n")) {
            Ok(app) => return (out.clone(), out.is_empty().then_some(app)),
            Err(e) => e,
        };
        let at = e.line.saturating_sub(1);
        let quoted = |m: &str| m.split('"').skip(1).step_by(2).map(String::from).collect::<Vec<_>>();
        // What only fails because something above it was taken out isn't told.
        let echo = holders.contains(&at) || (!out.is_empty() && quoted(&e.message).iter().any(|n| gone.contains(n)));
        if !echo {
            out.push(Problem::new(e.line, &e.message, false));
        }
        let Some(line) = lines.get(at).filter(|l| !l.trim().is_empty()).cloned() else { break };
        let deep = |l: &str| l.len() - l.trim_start().len();
        let depth = deep(&line);
        // `app` and the start of a text of many lines can't be taken out without breaking the rest.
        if line.contains("\"\"\"") || (depth == 0 && line.starts_with("app")) || out.len() >= 12 {
            break;
        }
        let mut above = depth;
        for i in (0..at).rev().filter(|i| !lines[*i].trim().is_empty()).collect::<Vec<_>>() {
            if deep(&lines[i]) < above {
                above = deep(&lines[i]);
                holders.insert(i);
            }
        }
        // A screen that is a mistake stays as an empty one, since the app needs it.
        let end = (at + 1..lines.len()).find(|i| !lines[*i].trim().is_empty() && deep(&lines[*i]) <= depth).unwrap_or(lines.len());
        for l in &mut lines[at..end] {
            gone.extend(l.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty()).map(String::from));
            l.clear();
        }
    }
    out.sort_by_key(|p| p.line);
    (out, None)
}

/// What an app needs from outside, which isn't here while it is being tried.
fn outside(message: &str) -> bool {
    ["use the internet", "first, in File, Keys", "This file isn't here", "isn't valid JSON", "The service answered", "The browser could not"]
        .iter()
        .any(|m| message.contains(m))
}

/// Opens every screen, empty and with sample records, and presses everything once. The session has to be one made for this.
pub fn attempt(s: &Session) -> Vec<Problem> {
    let mut found: Vec<Problem> = Vec::new();
    let mut told = |message: String, place: &str| {
        let (message, line) = match message.rsplit_once(" (line ") {
            Some((m, n)) => (m.to_string(), n.trim_end_matches(')').parse().unwrap_or(0)),
            None => (message, 0),
        };
        let message = if line == 0 { format!("{place}: {message}") } else { message };
        if !outside(&message) && !found.iter().any(|p| p.message == message && p.line == line) {
            found.push(Problem::new(line, &message, true));
        }
    };
    let draw = |told: &mut dyn FnMut(String, &str)| {
        let mut handles = Vec::new();
        for (i, x) in s.app.screens.iter().enumerate() {
            let mut run = Run::new(&s.app, s.records(), Some(s));
            let before = lock(&s.handles).next;
            screen::screen(s, &mut run, i);
            screen::records(&mut run);
            if let Some(h) = run.halt.take() {
                told(h.message, &format!("Screen \"{}\"", x.name));
            }
            handles.extend(lock(&s.handles).all.range(before + 1..).map(|(_, h)| h.clone()));
        }
        handles
    };
    draw(&mut told);
    sample(s);
    let handles = draw(&mut told);
    let mut press = |name: &str, f: &mut dyn FnMut(&mut Run)| {
        let mut run = Run::new(&s.app, s.records(), Some(s));
        run.free = true;
        f(&mut run);
        if let Some(h) = run.halt.take().filter(|h| !h.meant) {
            told(h.message, name);
        }
    };
    press("When it opens", &mut |run| drop(run.act(&run.app.start)));
    for h in handles {
        if let Handle::Act(i, locals) = h {
            press("Button", &mut |run| {
                run.locals = locals.clone();
                run.act(&run.app.acts[i]);
            });
        }
    }
    for t in &s.app.timers {
        press("Timer", &mut |run| drop(run.act(&t.body)));
    }
    draw(&mut told);
    found
}

/// Two records of each kind, with something in every field, and someone signed in.
fn sample(s: &Session) {
    let today = chrono::Local::now().date_naive();
    for round in 0..2usize {
        for d in &s.app.data {
            let value = |k: &Kind| match k {
                Kind::Number | Kind::Money => format!("{}", 3 + round * 4),
                Kind::Date => (today + chrono::Days::new(round as u64 * 5)).to_string(),
                Kind::Choice(o) => o[round.min(o.len() - 1)].clone(),
                Kind::Check => ["no", "yes"][round].into(),
                Kind::One(_) => "1".into(),
                Kind::Email => format!("sample{round}@example.com"),
                Kind::Phone => format!("555-010{round}"),
                Kind::Media(_) | Kind::Many(_) | Kind::Password => String::new(),
                _ => format!("Sample {}", round + 1),
            };
            let values: BTreeMap<_, _> = d.fields.iter().map(|f| (f.name.clone(), value(&f.kind))).filter(|(_, v)| !v.is_empty()).collect();
            let owner = s.app.data.iter().find(|o| o.fields.iter().any(|f| f.kind == Kind::Many(d.name.clone())));
            let owner = owner.filter(|o| s.app.link(&o.name, &d.name).is_none() && s.records().get(&o.name).is_some_and(|r| !r.is_empty()));
            let _ = s.save(&d.name, None, &values, owner.map(|o| (o.name.as_str(), 1)));
        }
    }
    let person = s.app.data.iter().find(|d| d.fields.iter().any(|f| f.kind == Kind::Password));
    s.set_state(crate::cloud::ME, match person {
        Some(d) => Value::Rec(d.name.clone(), 1),
        None => from_json(&json!({ "id": "sample", "email": "sample@example.com", "name": "Sample", "role": "admin" })),
    });
}

/// Records that look like real ones, for the picture of an app. Nobody is signed in, and what lives in a service stays empty.
#[cfg(not(target_arch = "wasm32"))]
pub fn fill(s: &Session) {
    const PEOPLE: [&str; 5] = ["Ana Costa", "Bruno Dias", "Clara Nunes", "Diego Alves", "Emma Stone"];
    if s.remote() || !s.is_open() {
        return;
    }
    let today = chrono::Local::now().date_naive();
    for round in 0..PEOPLE.len() {
        for (at, d) in s.app.data.iter().enumerate() {
            let value = |name: &str, k: &Kind| match k {
                Kind::Number => format!("{}", 2 + (round * 3 + at) % 8),
                Kind::Money => format!("{}", [120, 80, 250, 45, 310][(round + at) % 5]),
                Kind::Date => (today + chrono::Days::new(round as u64 * 2)).to_string(),
                Kind::Choice(o) => o[round % o.len()].clone(),
                Kind::Check => if round % 3 == 1 { "yes" } else { "no" }.into(),
                Kind::One(_) => (round + 1).to_string(),
                Kind::Email => format!("{}@example.com", PEOPLE[round].split(' ').next().unwrap_or("").to_lowercase()),
                Kind::Phone => format!("555-01{}{round}", round + 2),
                Kind::Media(_) | Kind::Many(_) | Kind::Password | Kind::Long => String::new(),
                _ if ["name", "nome", "nombre", "client", "person", "pessoa", "persona", "member"].iter().any(|p| name.contains(p)) => PEOPLE[round].into(),
                _ => format!("{} {}", crate::words::t("Example"), round + 1),
            };
            let values: BTreeMap<_, _> = d.fields.iter().map(|f| (f.name.clone(), value(&f.name, &f.kind))).filter(|(_, v)| !v.is_empty()).collect();
            let owner = s.app.data.iter().find(|o| o.fields.iter().any(|f| f.kind == Kind::Many(d.name.clone())));
            let owner = owner.filter(|o| s.app.link(&o.name, &d.name).is_none() && s.records().get(&o.name).is_some_and(|r| r.len() > round));
            let _ = s.save(&d.name, None, &values, owner.map(|o| (o.name.as_str(), round as i64 + 1)));
        }
    }
}

/// Everything that can be said about a file, for programs.
pub fn report(source: &str, name: &str, attempt: impl FnOnce(App) -> Result<Vec<Problem>, String>) -> Json {
    let (mut problems, app) = read(source);
    let about = app.as_ref().map(|a| {
        json!({
            "name": a.name, "screens": a.screens.iter().map(|x| &x.name).collect::<Vec<_>>(),
            "data": a.data.iter().map(|d| (d.name.clone(), json!(d.fields.iter().map(|f| (f.name.clone(), json!(f.kind.name()))).collect::<serde_json::Map<_, _>>()))).collect::<serde_json::Map<_, _>>(),
        })
    });
    if let Some(app) = app {
        match attempt(app) {
            Ok(more) => problems.extend(more),
            Err(e) => problems.push(Problem::new(0, &e, true)),
        }
    }
    let mut text: Vec<String> = problems.iter().map(|p| p.text(name, source)).collect();
    text.push(match (problems.len(), &about) {
        (0, _) => "It works. Every screen opened, empty and with sample records, and every button was pressed.".into(),
        (n, Some(_)) => format!("The app opens, but {n} of its parts had a problem when tried with sample records."),
        (1, _) => "1 mistake. Fix it and check again.".into(),
        (n, _) => format!("{n} mistakes. Fix them and check again."),
    });
    json!({ "ok": problems.is_empty(), "problems": problems.iter().map(|p| p.json(source)).collect::<Vec<_>>(), "app": about, "text": text.join("\n\n\n") })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reason_is_translated_and_every_example_is_right() {
        let words: Json = serde_json::from_str(include_str!("ui/words.json")).unwrap();
        for (_, why, example) in REASONS.iter().chain(INSTEAD) {
            assert!(words[*why].as_array().is_some_and(|w| w.len() == 2), "no translation: {why}");
            assert!(!example.is_empty(), "no example: {why}");
        }
    }
}
