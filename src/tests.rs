use crate::home;
use crate::lang::{expression, parse, App, Kind};
use crate::program::{build, embedded, Bundle};
use crate::run::{Host, Kept, Run};
use crate::answers::state;
use crate::server::{respond, Ask, Opened};
use crate::session::{Gate, Session};
use crate::store::Store;
use crate::value::{number, Value};
use crate::vault;
use serde_json::{json, Value as Json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const CRM: &str = include_str!("../examples/clients.rio");

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rio-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("data")).unwrap();
    dir
}

/// The program looks for its folder in the environment, which every test shares.
fn shared_home() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| std::env::set_var("RIO_HOME", temp("home")));
}

fn vals(list: &[(&str, &str)]) -> BTreeMap<String, String> {
    list.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn error(change: impl Fn(String) -> String) -> String {
    let e = parse(&change(CRM.to_string())).unwrap_err();
    format!("{}: {}", e.line, e.message)
}

/// Opens a file the way the program does, in a folder of its own.
fn open_in(root: &Path, file: &str, source: &str) -> Arc<Session> {
    let path = root.join(file);
    std::fs::write(&path, source).unwrap();
    let app = parse(source).unwrap_or_else(|e| panic!("line {}: {}", e.line, e.message));
    let tag = home::origin(&app.name, &path, source);
    Session::start(root.join("data"), app, tag).unwrap()
}
fn open(name: &str, source: &str) -> Arc<Session> {
    open_in(&temp(name), "app.rio", source)
}

fn add(s: &Session, data: &str, list: &[(&str, &str)]) -> i64 {
    s.save(data, None, &vals(list), None).unwrap()
}
fn calc(s: &Session, text: &str) -> Value {
    let e = expression(&s.app, text).unwrap_or_else(|e| panic!("{text}: {}", e.message));
    let mut run = Run::new(&s.app, s.records(), Some(s));
    let v = run.eval(&e);
    assert!(run.halt.is_none(), "{text}: {}", run.halt.unwrap().message);
    v
}
fn seen(s: &Session) -> Json {
    state(s, "", "").unwrap()
}
fn n(x: f64) -> Value {
    Value::Num(x)
}
fn t(x: &str) -> Value {
    Value::text(x)
}

/// An app with nothing but functions, to try the language itself.
fn language(name: &str, code: &str) -> Arc<Session> {
    open(name, &format!("app \"Try\"\n{code}\ndisplay\n  screen \"s\"\n    text: \"x\"\n"))
}
fn trouble(code: &str) -> String {
    match parse(&format!("app \"Try\"\n{code}\ndisplay\n  screen \"s\"\n    text: \"x\"\n")) {
        Ok(_) => panic!("this should not be accepted: {code}"),
        Err(e) => e.message,
    }
}

#[test]
fn deduces_kinds() {
    let app = parse(CRM).unwrap();
    let kind = |d: &str, f: &str| app.data(d).unwrap().field(f).unwrap().kind.clone();
    assert_eq!(kind("client", "name"), Kind::Text);
    assert_eq!(kind("client", "phone"), Kind::Phone);
    assert_eq!(kind("client", "value"), Kind::Number);
    assert_eq!(kind("client", "notes"), Kind::Many("note".into()));
    assert_eq!(kind("client", "stage"), Kind::Choice(["Lead", "Talking", "Won", "Lost"].map(String::from).to_vec()));
    assert_eq!(kind("note", "date"), Kind::Date);
}

#[test]
fn reads_numbers_as_people_type_them() {
    let cases = [
        ("1500", Some(1500.0)),
        ("1.500", Some(1500.0)),
        ("1,500", Some(1500.0)),
        ("1.500,50", Some(1500.5)),
        ("1,500.50", Some(1500.5)),
        ("1.234.567", Some(1234567.0)),
        ("10,5", Some(10.5)),
        ("10.25", Some(10.25)),
        ("0.125", Some(0.125)),
        ("1500.123", Some(1500.123)),
        ("R$ 2.000", Some(2000.0)),
        ("-30", Some(-30.0)),
        ("a combinar", None),
        ("1.5.5", None),
        ("inf", None),
        ("", None),
    ];
    for (text, want) in cases {
        assert_eq!(number(text), want, "{text}");
    }
}

#[test]
fn explains_mistakes() {
    assert_eq!(error(|s| s.replace("client by stage", "client by stagee")), "22: I don't know \"stagee\". Did you mean \"stage\"? It is not part of \"client\".");
    assert_eq!(error(|s| s.replace("(\"Lead\", \"Talking\")\n", "(\"Lead\", talkin)\n")), "10: I don't know \"talkin\".");
    assert_eq!(error(|s| s.replace("sum(", "summ(")), "17: I don't know \"summ\". Did you mean \"sum\"?");
    assert_eq!(error(|s| s.replace("  text\n", "  text # hi\n")), "14: rio has no comments. Remove everything from \"#\" on.");
    assert_eq!(error(|s| s.replace("  text\n", "  id\n")), "14: \"id\" is a rio word. Choose another name.");
    assert_eq!(error(|s| s.replace("  open = ", "  open = open or ")), "10: \"open\" depends on itself.");
    assert!(error(|s| s.replace("last(notes.date)", "notes")).contains("is a list"));
    assert!(error(|s| s.replace("app \"My Clients\"", "")).contains("app name"));
}

#[test]
fn a_rio_word_can_be_a_name() {
    let words = [
        "table", "text", "date", "number", "form", "list", "screen", "app", "data", "state", "action", "function", "formula", "temporary", "memory", "display", "logic", "design", "is", "result", "each", "field", "choice", "popup", "total", "count", "sum",
        "first", "last", "day", "days", "month", "year", "today", "now", "where", "by", "with", "as", "for", "while", "return", "sort",
        "limit", "find", "get", "copy", "me", "language", "add", "open", "show", "delete", "do", "words", "theme", "link", "new", "one", "many",
    ];
    for w in words {
        let code = format!(
            "app \"x\"\n\nmemory\n  list {w}\n    label\n    {w}\n\n  list other\n    {w}: number\n\n  total all_{w} = count({w})\n\n  temporary chosen = 1\n\ndisplay\n  screen \"s\"\n    table: {w}\n      show: label {w}\n    text: count({w} where {w} is \"b\")\n    number: \"n\" sum(other.{w})\n    for each x in {w} sort {w}\n      text: x.{w}\n\nlogic\n  action go_on()\n    add {w}(label: \"a\", {w}: \"b\")\n    for each {w} in {w}\n      {w}.label = \"c\"\n"
        );
        assert!(parse(&code).is_ok(), "data {w}: {:?}", parse(&code).err());
        let code = format!("app \"x\"\n\nmemory\n  temporary {w} = 1\n\ndisplay\n  screen \"s\"\n    text: {w}\n    field: {w}\n    text: if {w} > 1 then {w} else 2\n    button: \"b\" do {w} = {w} + 2\n\nlogic\n  action change()\n    {w} = {w} + 1\n");
        assert!(parse(&code).is_ok(), "state {w}: {:?}", parse(&code).err());
    }
}

#[test]
fn never_panics_on_broken_files() {
    for cut in 0..CRM.len() {
        let _ = parse(&CRM[..cut]);
        let _ = parse(&CRM[cut..]);
        let _ = parse(&format!("{}({}", &CRM[..cut], &CRM[cut..]));
    }
    let _ = parse(&format!("app \"x\"\n\nmemory\n  total t = {}1", "(".repeat(5000)));
}

#[test]
fn kinds_spread_through_calculations() {
    let app = parse(
        r#"app "x"

memory
  list product
    name
    quantity
    minimum
    cost
    price
    bought
    warranty
    sales
    worth = quantity * cost
    low = quantity <= minimum
    profit = price - cost
    covered = warranty > last(sales.date)
    same = name is bought

  list sale
    date

display
  screen "s"
    table: product
"#,
    )
    .unwrap();
    let kind = |f: &str| app.data("product").unwrap().field(f).unwrap().kind.clone();
    for f in ["quantity", "minimum", "cost", "price"] {
        assert_eq!(kind(f), Kind::Number, "{f}");
    }
    assert_eq!(kind("warranty"), Kind::Date);
    assert_eq!((kind("name"), kind("bought")), (Kind::Text, Kind::Text));
}

#[test]
fn every_example_works() {
    for file in std::fs::read_dir("examples").unwrap().map(|e| e.unwrap().path()) {
        if file.extension().is_some_and(|e| e == "rio") {
            let source = std::fs::read_to_string(&file).unwrap();
            crate::server::read(&file, &source).unwrap();
        }
    }
}

#[test]
fn a_field_can_be_described_after_it_is_listed() {
    let source = "app \"x\"\n\nmemory\n  list a\n    name\n    amount\n    stage\n    amount: number\n    stage: \"One\" \"Two\"\n\ndisplay\n  screen \"s\"\n    table: a\n";
    let app = parse(source).unwrap();
    let fields: Vec<_> = app.data[0].fields.iter().map(|f| (f.name.as_str(), f.kind.name())).collect();
    assert_eq!(fields, [("name", "text"), ("amount", "number"), ("stage", "choice")]);
    assert!(parse(&source.replace("    stage: \"One\"", "    amount: text\n    stage: \"One\"")).is_err());
}

// ---------------------------------------------------------------- the language

#[test]
fn hello_world_needs_nothing_else() {
    let s = open("hello", "app \"Hi\"\n\ndisplay\n  screen \"Home\"\n    text: \"Hello World\"\n");
    assert_eq!(seen(&s)["screen"]["nodes"][0]["text"], "Hello World");
}

#[test]
fn functions_loops_and_conditions() {
    let s = language(
        "functions",
        r#"
logic
  formula factorial(n)
    if n <= 1
      result 1
    result n * factorial(n - 1)

  formula grade(n)
    if n >= 9
      result "A"
    elif n >= 7
      result "B"
    else if n >= 5
      result "C"
    else
      result "D"

  formula odd_sum(limit)
    total = 0
    for each i in range(1, limit)
      if i % 2 is 0
        continue
      if i > 7
        break
      total += i
    result total

  formula countdown(n)
    steps = []
    while n > 0
      steps = append(steps, n)
      n -= 1
    result join(steps, "-")

  formula safe(x)
    try
      result parse_json(x).a
    otherwise problem
      result "bad"
"#,
    );
    assert_eq!(calc(&s, "factorial(10)"), n(3628800.0));
    let grades = calc(&s, "[grade(9.5), grade(7), grade(5), grade(1)]");
    assert_eq!(grades, Value::list(vec![t("A"), t("B"), t("C"), t("D")]));
    assert_eq!(calc(&s, "odd_sum(20)"), n(16.0));
    assert_eq!(calc(&s, "countdown(4)"), t("4-3-2-1"));
    assert_eq!(calc(&s, r#"safe("{\"a\": 5}")"#), n(5.0));
    assert_eq!(calc(&s, r#"safe("nope")"#), t("bad"));
}

#[test]
fn values_and_texts() {
    let s = language("values", "");
    let cases = [
        ("(2 + 3) * 4 - 6 / 3", n(18.0)),
        ("7 % 3", n(1.0)),
        ("power(2, 10)", n(1024.0)),
        ("round(3.14159, 2)", n(3.14)),
        ("round(2.5)", n(3.0)),
        ("max(3, 9, 4)", n(9.0)),
        ("sum([1, 2, 3.5])", n(6.5)),
        ("count([1, 2, 3])", n(3.0)),
        ("upper(\"olá\")", t("OLÁ")),
        ("length(\"olá\")", n(3.0)),
        ("replace(\"a-b-c\", \"-\", \"+\")", t("a+b+c")),
        ("split(\"a,b\", \",\")[1]", t("b")),
        ("contains(\"São Paulo\", \"Paulo\")", Value::Bool(true)),
        ("{name: \"Ana\", tags: [1, 2]}.tags[0]", n(1.0)),
        ("{a: 1}.b", Value::Empty),
        ("\"a\" + 1 + \"b\"", t("a1b")),
        ("1 / 0", Value::Empty),
        ("sha256(\"abc\")", t("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")),
        ("hmac_sha256(\"key\", \"The quick brown fox jumps over the lazy dog\")", t("f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8")),
        ("from_base64(base64(\"olá\"))", t("olá")),
        ("url_encode(\"a b&c\")", t("a%20b%26c")),
        ("count(parse_csv(\"a,b\\n1,\\\"x,y\\\"\"))", n(1.0)),
        ("check_password(\"x\", \"nonsense\")", Value::Bool(false)),
    ];
    for (text, want) in cases {
        assert_eq!(calc(&s, text), want, "{text}");
    }
}

#[test]
fn a_program_that_never_ends_is_stopped() {
    let s = language("endless", "logic\n  formula forever()\n    x = 1\n    while x > 0\n      x = x + 1\n    result x\n\n  formula deep(n)\n    result deep(n + 1)\n");
    for text in ["forever()", "deep(1)"] {
        let e = expression(&s.app, text).unwrap();
        let halted = crate::session::deep(|| {
            let mut run = Run::new(&s.app, s.records(), Some(&*s));
            run.eval(&e);
            run.halt.is_some()
        });
        assert!(halted, "{text}");
    }
}

#[test]
fn only_actions_change_things() {
    assert!(trouble("memory\n  list a\n    name\n\nlogic\n  formula f()\n    add a(name: \"x\")\n").contains("changes something"));
    assert!(trouble("secrets: k").contains("secrets"));
    assert!(trouble("logic\n  action f()\n    result get(\"https://x.com\")\n").contains("connects"));
    assert!(trouble("logic\n  formula f(id)\n    result id\n").contains("rio word"));
}

#[test]
fn actions_change_states_and_records() {
    let s = open(
        "actions",
        r#"app "Shop"

memory
  list product
    name
    price: money
    stock: number

  list sale
    item: one product
    amount: number
    worth = item.price * amount

  temporary message = "none"

display
  screen "s"
    for each p in product
      button: p.name do sell(p, 2)
    text: message

logic
  action sell(p, amount)
    if p.stock < amount
      stop "Only " + p.stock + " left"
    p.stock -= amount
    add sale(item: p, amount: amount)
    message = "Sold " + p.name
"#,
    );
    add(&s, "product", &[("name", "Tea"), ("price", "10"), ("stock", "3")]);
    let press = || {
        let handle = seen(&s)["screen"]["nodes"][0]["act"].as_u64().unwrap();
        let Some(crate::session::Handle::Act(i, locals)) = crate::session::lock(&s.handles).all.get(&handle).cloned() else { panic!() };
        s.act(|run| {
            run.locals = locals;
            run.act(&run.app.acts[i]);
        })
    };
    assert!(press().is_empty());
    assert_eq!(calc(&s, "sum(sale.worth)"), n(20.0));
    assert_eq!(calc(&s, "sum(product.stock)"), n(1.0));
    assert_eq!(seen(&s)["screen"]["nodes"][1]["text"], "Sold Tea");
    assert_eq!(press()[0]["text"], "Only 1 left");
    assert_eq!(calc(&s, "count(sale)"), n(1.0));
}

#[test]
fn any_css_reaches_the_page() {
    let s = open(
        "css",
        "app \"x\"\n\ndisplay\n  screen \"s\"\n    box as big own\n      text: \"x\"\n\ndesign\n  big\n    space_inside: 30\n    grid_area: 1 / 2 / 3 / 4\n\n  own\n    position: absolute\n    top: 50%\n    transform: \"rotate(3deg)\"\n    color: if 1 > 0 then red else blue\n    phone\n      space_inside: 44 24 70\n",
    );
    let css = seen(&s)["screen"]["nodes"][0]["css"].clone();
    let get = |n: &str| css.as_array().unwrap().iter().find(|p| p[0] == n).map(|p| p[1].clone()).unwrap();
    assert_eq!(get("phone_padding"), json!("44px 24px 70px"));
    assert_eq!((get("padding"), get("position"), get("top"), get("color")), (json!(30.0), json!("absolute"), json!("50%"), json!("red")));
    assert_eq!(get("transform"), "rotate(3deg)");
    let s = open("css2", "app \"x\"\n\ndisplay\n  screen \"s\"\n    box as own\n      text: \"x\"\n\ndesign\n  own\n    space_outside: 0 -18 14\n    space_inside: 20 - 4\n    phone\n      grid_column: 1 / -1\n");
    let more = seen(&s)["screen"]["nodes"][0]["css"].clone();
    assert_eq!(more, json!([["margin", "0 -18px 14px"], ["padding", 16.0], ["phone_grid_column", "1 / -1"]]));
    assert_eq!(get("grid_area").as_str().unwrap().replace(' ', ""), "1/2/3/4");
}

#[test]
fn design_says_how_things_look() {
    let s = open(
        "design",
        r#"
app "x"

memory
  list bar
    name
    done: number
  temporary on = yes

display
  screen "s"
    box as big, loud if on else calm
      text: 'It is "in"'
    button: "Turn" as big wide do turn()
    for each b in bar
      box as level(b.done * 2, "red")

logic
  action turn()
    on = not on

design
  app
    accent: #ff0000
    round: 4
  screen
    max_width: 900
  button
    round: 9
  big
    space_inside: 10 20
    transition: "color .1s", "top .2s"
    hover
      color: accent
    phone
      space_inside: 4
    if on
      opacity: 1
      dark
        opacity: 0.5
    else
      opacity: 0
  loud
    background: red
  calm
    background: panel
  wide
    width: 100%
  level(size, paint)
    width: size + "%"
    background: paint
"#,
    );
    add(&s, "bar", &[("name", "a"), ("done", "20")]);
    let all = seen(&s);
    assert_eq!(all["screen"]["css"], json!([["max_width", 900.0]]));
    assert_eq!((&all["theme"]["accent"], &all["theme"]["radius"]), (&json!("#ff0000"), &json!(4.0)));
    let css = |n: usize| seen(&s)["screen"]["nodes"][n]["css"].clone();
    let big = [json!(["padding", "10px 20px"]), json!(["transition", "color .1s, top .2s"]), json!(["hover_color", "accent"]), json!(["phone_padding", 4.0])];
    assert_eq!(css(0), json!([big[0], big[1], big[2], big[3], ["opacity", 1.0], ["dark_opacity", 0.5], ["background", "red"]]));
    assert_eq!(all["screen"]["nodes"][0]["kids"][0]["text"], "It is \"in\"");
    assert_eq!(css(1), json!([["radius", 9.0], big[0], big[1], big[2], big[3], ["opacity", 1.0], ["dark_opacity", 0.5], ["width", "100%"]]));
    assert_eq!(css(2), json!([["width", "40%"], ["background", "red"]]));
    s.act(|run| {
        run.act(&run.app.acts[0]);
    });
    assert_eq!(css(0), json!([big[0], big[1], big[2], big[3], ["opacity", 0.0], ["background", "panel"]]));

    let wrong = |line: &str, design: &str| parse(&format!("app \"x\"\ndisplay\n  screen \"s\"\n    {line}\ndesign\n  a\n    color: red\n{design}")).err().unwrap().message;
    assert!(wrong("text: \"a\" with color: red", "").contains("goes in design"));
    assert!(wrong("text: \"a\" as b", "").contains("I don't know \"b\""));
    assert!(wrong("text: \"a\" as c(1)", "  c(x, y)\n    width: x\n").contains("takes 2 values, not 1"));
    assert!(wrong("text: \"a\"", "  c\n    hover\n      phone\n        color: red\n").contains("can't be inside"));
    assert!(wrong("text: \"a\"\n      text: \"b\"", "").contains("can't hold other parts"));
}

#[test]
fn each_thing_has_its_block() {
    let wrong = |code: &str| parse(&format!("app \"x\"\n{code}\n")).err().unwrap().message;
    assert!(wrong("data a\n  name").contains("rio 0.9 and before"));
    assert!(wrong("screen \"s\"\n  text: \"a\"").contains("goes inside \"display\""));
    assert!(wrong("logic\n  list a\n    name").contains("goes inside \"memory\", not \"logic\""));
    assert!(wrong("memry\n  list a\n    name").contains("Did you mean \"memory\""));
    assert!(wrong("memory: a\n  list a\n    name").contains("Nothing goes after"));
    let list = |line: &str| wrong(&format!("memory\n  list a\n    name\n    {line}\ndisplay\n  screen \"s\"\n    table: a"));
    assert!(list("stage: New, Old").contains("in quotes, like: stage: \"New\" \"Old\""));
    let screen = |line: &str| wrong(&format!("memory\n  list a\n    name\n    stage: \"New\" \"Old\"\ndisplay\n  screen \"s\"\n    {line}"));
    assert!(screen("text: count(a where stage is New)").contains("is an option, so it goes in quotes"));
    assert!(screen("text: count(a where stage == \"New\")").contains("is and is not"));
    assert!(screen("table: a(name)").contains("show: name phone"));
}

// ---------------------------------------------------------------- calculations over data

#[test]
fn calculates_the_crm() {
    let s = open("crm", CRM);
    let ana = add(&s, "client", &[("name", "Ana"), ("stage", "Lead"), ("value", "1.500,50")]);
    let bia = add(&s, "client", &[("name", "Bia"), ("stage", "Talking"), ("value", "R$ 2.000")]);
    add(&s, "client", &[("name", "Caio"), ("stage", "Won"), ("value", "9999")]);
    add(&s, "client", &[("name", "Davi"), ("stage", "Lead"), ("value", "a combinar")]);
    let ago = |days: i64| (chrono::Local::now().date_naive() - chrono::Duration::days(days)).to_string();
    for (owner, days) in [(ana, 14), (ana, 300), (bia, 15)] {
        s.save("note", None, &vals(&[("text", "hi"), ("date", &ago(days))]), Some(("client", owner))).unwrap();
    }
    let mut run = Run::new(&s.app, s.records(), None);
    assert_eq!(run.eval(&s.app.totals[0].expr), n(3500.5));
    assert_eq!(run.skipped, 1);
    // Ana's last note is exactly 14 days old, Bia's is 15. Clients without notes don't count.
    let got = seen(&s)["records"]["client"].as_array().unwrap().iter().map(|r| r["calcs"]["forgotten"] == true).collect::<Vec<_>>();
    assert_eq!(got, [false, true, false, false]);
    assert_eq!(calc(&s, "forecast * 2"), n(7001.0));
    assert_eq!(calc(&s, "count(client where stage is \"Won\")"), n(1.0));
    assert_eq!(expression(&s.app, "forcast").unwrap_err().message, "I don't know \"forcast\". Did you mean \"forecast\"?");
    assert!(expression(&s.app, "").is_err());
}

#[test]
fn views_filter_order_and_group() {
    let s = open(
        "views",
        r#"app "Money"

memory
  list entry
    what
    amount
    due
    type: "Food" "Home"
    paid: yes or no
    late = not paid and due < today

  total open = sum(entry.amount where paid is no)
  total this_month = count(entry where month(due) is month(today))

display
  screen "All"
    chart: sum(entry.amount) by type
    chart: count(entry) by month(due)
    table: entry where not paid
      show: what paid
      sort: amount down
    calendar: entry by due where late
    cards: entry
      search: what
"#,
    );
    let today = chrono::Local::now().date_naive().to_string();
    for (what, amount, due, kind, paid) in
        [("a", "9", "2020-01-05", "Food", "no"), ("b", "10", &today, "Home", "no"), ("c", "", "", "Food", ""), ("d", "5", "2020-01-09", "Food", "yes")]
    {
        add(&s, "entry", &[("what", what), ("amount", amount), ("due", due), ("type", kind), ("paid", paid)]);
    }
    let all = seen(&s);
    let node = |i: usize| all["screen"]["nodes"][i].clone();
    assert_eq!(node(0)["bars"], json!([["Food", 14.0], ["Home", 10.0]]));
    assert_eq!(node(1)["bars"][0], json!(["2020-01", 2.0]));
    assert_eq!(node(2)["ids"], json!([2, 1, 3]));
    assert_eq!(node(3)["ids"], json!([1]));
    assert_eq!(node(4)["ids"], json!([1, 2, 3, 4]));
    assert_eq!((calc(&s, "open"), calc(&s, "this_month")), (n(19.0), n(1.0)));
    let wrong = |line: &str| parse(&format!("app \"x\"\n\nmemory\n  list a\n    name\n    tags\n\n  list tag\n    name\n\ndisplay\n  screen \"s\"\n    {line}\n")).unwrap_err().message;
    assert!(wrong("chart: count(a)").contains("chart:"));
    assert!(wrong("table: a\n      show: tags").contains("is a list"));
    assert!(wrong("board: a by name").contains("options"));
    assert!(wrong("sort: name").contains("inside a table"));
    assert!(wrong("tabel: a").contains("\"table\""));
}

#[test]
fn an_empty_number_adds_nothing() {
    let s = open("empty", "app \"x\"\n\nmemory\n  list a\n    name\n    price\n    discount\n    day\n    day: date\n    final_price = price - discount\n    double = discount * 2\n    left = day - today\n\n  total t = sum(a.price)\n\ndisplay\n  screen \"s\"\n    table: a\n");
    add(&s, "a", &[("name", "x"), ("price", "50")]);
    add(&s, "a", &[("name", "y")]);
    let all = seen(&s);
    assert_eq!(all["records"]["a"][0]["calcs"], json!({ "final_price": 50, "double": null, "left": null }));
    assert_eq!(all["records"]["a"][1]["calcs"]["final_price"], Json::Null);
}

// ---------------------------------------------------------------- keeping data

#[test]
fn keeps_what_was_typed_and_refuses_unknown_names() {
    let s = open("typed", CRM);
    let typed = [("name", "'; DROP TABLE client; --"), ("phone", "011 2345"), ("value", "007")];
    add(&s, "client", &typed);
    assert_eq!(s.records()["client"][0].values, vals(&typed));
    assert!(s.save("client", None, &vals(&[("name\" = 1 --", "x")]), None).is_err());
    assert!(s.save("nope", None, &vals(&[("name", "x")]), None).is_err());
    assert!(s.save("note", None, &vals(&[("text", "x")]), Some(("client", 99))).is_err());
    assert!(s.save("client", Some(99), &vals(&[("name", "x")]), None).is_err());
}

#[test]
fn deleting_removes_what_belongs_to_it() {
    let s = open("delete", CRM);
    let (a, b) = (add(&s, "client", &[("name", "A")]), add(&s, "client", &[("name", "B")]));
    for id in [a, b] {
        s.save("note", None, &vals(&[("text", "x")]), Some(("client", id))).unwrap();
    }
    s.delete("client", a).unwrap();
    let left = s.records();
    assert_eq!((left["client"].len(), left["note"].len()), (1, 1));
    assert_eq!(left["note"][0].owners["client"], b);
}

fn key_of(s: &Session) -> (PathBuf, vault::Key) {
    let (path, key) = s.data().unwrap();
    (path, key.unwrap())
}

#[test]
fn changing_the_app_keeps_the_data() {
    let s = open("change", CRM);
    add(&s, "client", &[("name", "Ana"), ("phone", "123")]);
    let (path, key) = key_of(&s);
    drop(s);
    let app = |source: &str| -> App { parse(source).unwrap() };
    let changed = app(&CRM.replace("    phone\n", "    email\n").replace("name phone stage", "name email stage"));
    let mut store = Store::open(&path, &key, &changed).unwrap();
    assert!(store.backup.as_ref().unwrap().exists());
    assert_eq!(store.records(&changed).unwrap()["client"][0].values["name"], "Ana");
    drop(store);
    let mut store = Store::open(&path, &key, &app(CRM)).unwrap();
    assert!(store.backup.is_none());
    assert_eq!(store.records(&app(CRM)).unwrap()["client"][0].values["phone"], "123");
}

#[test]
fn editing_the_code_keeps_the_same_data() {
    let root = temp("editing");
    shared_home();
    let file = root.join("editing.rio");
    std::fs::write(&file, CRM).unwrap();
    let opened = Mutex::new(Opened::new(file.clone()).unwrap());
    let ask = |path: &str, body: &str| {
        let done = respond(&opened, &Ask { path: path.into(), body: body.into(), ..Ask::default() });
        String::from_utf8(done.body).unwrap()
    };
    assert!(ask("/api/save", r#"{"data":"client","values":{"name":"Ana"}}"#).contains("\"saved\":1"));
    let now = |source: &str| {
        std::fs::write(&file, source).unwrap();
        ask("/api/state", "{}")
    };
    assert!(now("app").contains("\"problem\""));
    let renamed = now(&CRM.replace("My Clients", "Customers"));
    assert!(renamed.contains("Customers") && renamed.contains("Ana"), "{renamed}");
}

// ---------------------------------------------------------------- safety

fn everything_in(dir: &Path) -> Vec<u8> {
    std::fs::read_dir(dir).unwrap().flatten().flat_map(|e| std::fs::read(e.path()).unwrap()).collect()
}
fn has(all: &[u8], text: &str) -> bool {
    all.windows(text.len()).any(|w| w == text.as_bytes())
}

const SAFE: &str = "app \"Safe\"\n  connects: api.example.com\n  secrets: token\n\nmemory\n  list a\n    name\n    photo\n    photo: image\n\ndisplay\n  screen \"s\"\n    table: a\n";

#[test]
fn nothing_readable_reaches_the_disk() {
    let root = temp("disk");
    let s = open_in(&root, "app.rio", SAFE);
    let photo = s.keep(Kept { name: "face.png".into(), kind: "image/png".into(), bytes: b"PIXELS-OF-A-FACE".to_vec() }).unwrap();
    add(&s, "a", &[("name", "Maria-Secreta"), ("photo", &format!("nyx-file:{photo}"))]);
    s.store(|x| x.set_secret("token", "sk-very-private")).unwrap();
    s.set_password("", Some("a long password")).unwrap();
    let all = everything_in(&root.join("data"));
    for text in ["Maria-Secreta", "PIXELS-OF-A-FACE", "sk-very-private", "a long password", "SQLite format 3"] {
        assert!(!has(&all, text), "{text} is readable on the disk");
    }
    let page = seen(&s).to_string();
    assert!(page.contains("Maria-Secreta") && !page.contains("sk-very-private"));
}

#[test]
fn the_password_protects_the_app() {
    let root = temp("password");
    let s = open_in(&root, "app.rio", SAFE);
    add(&s, "a", &[("name", "Ana")]);
    assert!(s.set_password("", Some("short")).is_err());
    s.set_password("", Some("a long password")).unwrap();
    assert!(s.set_password("wrong password", None).is_err());
    drop(s);
    let s = open_in(&root, "app.rio", SAFE);
    assert!(!s.is_open() && s.records().is_empty());
    let page = seen(&s);
    assert_eq!(page["locked"], true);
    assert!(page.get("records").is_none());
    assert!(s.unlock("wrong password").is_err() && !s.is_open());
    s.unlock("a long password").unwrap();
    assert_eq!(calc(&s, "count(a)"), n(1.0));
    s.set_password("a long password", None).unwrap();
    drop(s);
    assert!(open_in(&root, "app.rio", SAFE).is_open());
}

#[test]
fn data_does_not_open_with_another_key_or_tag() {
    let root = temp("stolen");
    let s = open_in(&root, "app.rio", SAFE);
    add(&s, "a", &[("name", "Ana")]);
    let (path, _) = key_of(&s);
    drop(s);
    assert!(Store::open(&path, &vault::new_key().unwrap(), &parse(SAFE).unwrap()).is_err());
    let key = vault::key_file(&path);
    let good = std::fs::read_to_string(&key).unwrap();
    // Saying it belongs to another app breaks the seal.
    std::fs::write(&key, good.replace("\"Safe\"", "\"Evil\"")).unwrap();
    assert!(vault::open(&path, None).is_err());
    std::fs::write(&key, good).unwrap();
    assert!(vault::open(&path, None).is_ok());
    // Another computer.
    let computer = root.join("data/computer.key");
    if computer.exists() {
        std::fs::write(&computer, [9u8; 32]).unwrap();
        assert!(vault::open(&path, None).is_err());
    }
}

#[test]
fn copies_need_their_password_and_their_app() {
    let s = open("copy", SAFE);
    let photo = s.keep(Kept { name: "p".into(), kind: "image/png".into(), bytes: b"PIXELS".to_vec() }).unwrap();
    add(&s, "a", &[("name", "Ana"), ("photo", &format!("nyx-file:{photo}"))]);
    s.store(|x| x.set_secret("token", "sk-very-private")).unwrap();
    let plain = s.store(|x| x.copy("Safe")).unwrap();
    assert!(!has(&plain, "sk-very-private"), "keys must not go in copies");
    let copy = vault::lock_copy(&plain, "copy password").unwrap();
    assert!(!has(&copy, "Ana") && !has(&copy, "copy password") && !has(&copy, "Safe"));
    assert!(vault::open_copy(&copy, "copy passwore").is_err());
    let mut changed = copy.clone();
    *changed.last_mut().unwrap() ^= 1;
    assert!(vault::open_copy(&changed, "copy password").is_err());
    for cut in [0, 5, 20, 60, copy.len() - 1] {
        assert!(vault::open_copy(&copy[..cut], "copy password").is_err());
    }
    add(&s, "a", &[("name", "Bia")]);

    let back = vault::open_copy(&copy, "copy password").unwrap();
    s.store(|x| x.restore(&back, &s.app)).unwrap();
    assert_eq!(calc(&s, "count(a)"), n(1.0));
    assert_eq!(s.file(&photo).unwrap().bytes, b"PIXELS");
    assert_eq!(s.secret("token").as_deref(), Some("sk-very-private"));

    // On another computer, and in another app.
    let other = open("copy-other", SAFE);
    other.store(|x| x.restore(&back, &other.app)).unwrap();
    assert_eq!((calc(&other, "count(a)"), other.secret("token")), (n(1.0), None));
    let evil = open("copy-evil", &SAFE.replace("Safe", "Evil"));
    assert!(evil.store(|x| x.restore(&back, &evil.app)).is_err());
    assert!(s.store(|x| x.restore(b"not a database", &s.app)).is_err());
    assert!(s.store(|x| x.restore(b"", &s.app)).is_err());
    assert_eq!(calc(&s, "count(a)"), n(1.0));
}

#[test]
fn refuses_a_copy_with_hidden_commands() {
    let s = open("trigger", SAFE);
    add(&s, "a", &[("name", "Ana")]);
    let plain = s.store(|x| x.copy("Safe")).unwrap();
    let mut db = rusqlite::Connection::open_in_memory().unwrap();
    db.deserialize_read_exact("main", &plain[..], plain.len(), false).unwrap();
    db.execute_batch("CREATE TRIGGER t AFTER INSERT ON a BEGIN DELETE FROM a; END").unwrap();
    let bad = db.serialize("main").unwrap().to_vec();
    assert!(s.store(|x| x.restore(&bad, &s.app)).is_err());
}

#[test]
fn data_from_before_encryption_is_converted() {
    let root = temp("old");
    let path = root.join("data/0b9b3a52-7d1a-4c5e-9a43-0d6f4c1b2a3c.db");
    let file = root.join("app.rio");
    std::fs::write(&file, CRM).unwrap();
    let origin = home::origin("My Clients", &file, CRM);
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute_batch(
        "CREATE TABLE client (id INTEGER PRIMARY KEY, name TEXT, phone TEXT, value TEXT, stage TEXT);
         CREATE TABLE note (id INTEGER PRIMARY KEY, text TEXT, date TEXT, _client INTEGER);
         CREATE TABLE _nyx (key TEXT PRIMARY KEY, value TEXT);
         INSERT INTO client VALUES (7, 'Maria-Antiga', '123', '10', 'Lead');
         INSERT INTO note VALUES (1, 'oi', '2026-01-01', 7);",
    )
    .unwrap();
    for (k, v) in [("name", "My Clients"), ("file", &origin.file), ("hash", &origin.hash), ("used", &origin.used)] {
        db.execute("INSERT INTO _nyx VALUES (?1, ?2)", [k, v]).unwrap();
    }
    drop(db);
    let s = open_in(&root, "app.rio", CRM);
    assert!(s.is_open(), "{:?}", seen(&s));
    let all = s.records();
    assert_eq!((all["client"][0].id, all["client"][0].values["name"].as_str()), (7, "Maria-Antiga"));
    assert_eq!(all["note"][0].owners["client"], 7);
    assert!(!has(&everything_in(&root.join("data")), "Maria-Antiga"));
}

#[test]
fn the_internet_needs_permission() {
    let s = open("permission", SAFE);
    assert_eq!(s.permission()["answer"], Json::Null);
    assert!(s.online().is_err());
    s.permit(true).unwrap();
    assert!(s.online().is_ok());
    // A file that later wants more has to ask again.
    let (path, _) = key_of(&s);
    let folder = s.folder.clone();
    drop(s);
    let more = SAFE.replace("api.example.com", "api.example.com, evil.example");
    let app = parse(&more).unwrap();
    let tag = home::origin("Safe", &folder.with_file_name("app.rio"), &more);
    let s = Session::again(folder, app, tag, &path, None).unwrap();
    assert!(s.online().is_err());
}

#[test]
fn only_talks_to_the_addresses_it_says() {
    use crate::net::allowed;
    let list: Vec<String> = ["api.example.com", "*.meta.com", "localhost:3000"].map(String::from).to_vec();
    for fine in ["https://api.example.com/x", "https://graph.meta.com/", "http://localhost:3000/a"] {
        assert!(allowed(&list, fine).is_ok(), "{fine}");
    }
    for bad in [
        "http://api.example.com/x", "https://example.com", "https://api.example.com.evil.com", "https://evil.com/api.example.com",
        "https://api.example.com@evil.com/", "https://evil.com#api.example.com", "https://evilmeta.com", "file:///etc/passwd", "https://127.0.0.1/", "http://localhost:22/",
        "https://evil.com\\@api.example.com/", "",
    ] {
        assert!(allowed(&list, bad).is_err(), "{bad}");
    }
}

#[test]
fn files_outside_the_app_are_never_served() {
    let root = temp("assets");
    shared_home();
    std::fs::write(root.join("private.png"), "x").unwrap();
    std::fs::write(root.join("logo.svg"), "<svg/>").unwrap();
    let file = root.join("assets.rio");
    std::fs::write(&file, "app \"Assets\"\n\ndisplay\n  screen \"s\"\n    image: \"logo.svg\"\n").unwrap();
    let opened = Mutex::new(Opened::new(file).unwrap());
    let get = |path: &str, range: &str| {
        respond(&opened, &Ask { get: true, path: path.into(), headers: vec![("Range".into(), range.into())], body: vec![] })
    };
    let logo = get("/asset/logo.svg", "");
    assert_eq!((logo.status, logo.body.as_slice()), (200, &b"<svg/>"[..]));
    assert!(logo.headers.iter().any(|(k, v)| *k == "Content-Security-Policy" && v.contains("sandbox")));
    let part = get("/asset/logo.svg", "bytes=1-3");
    assert_eq!((part.status, part.body.as_slice()), (206, &b"svg"[..]));
    for bad in ["/asset/private.png", "/asset/assets.rio", "/asset/..%2Flogo.svg", "/asset/../assets.rio", "/file/x", "/remote/x"] {
        assert_eq!(get(bad, "").status, 404, "{bad}");
    }
}

// ---------------------------------------------------------------- which data belongs to which file

fn asks(s: &Session) -> bool {
    !s.is_open() && matches!(&seen(s)["choices"], Json::Array(l) if l.len() == 1)
}

#[test]
fn finds_the_data_of_each_file() {
    let root = temp("found");
    let count = |s: &Session| calc(s, "count(client)");
    let first = open_in(&root, "crm.rio", CRM);
    add(&first, "client", &[("name", "Ana")]);
    drop(first);
    assert_eq!(count(&open_in(&root, "crm.rio", &CRM.replace("Won, Lost", "Won, Lost, Paused"))), n(1.0));
    assert_eq!(count(&open_in(&root, "crm.rio", CRM)), n(1.0));
    // Another app, a copy of the file and another name: the person decides.
    assert_eq!(count(&open_in(&root, "b.rio", &CRM.replace("My Clients", "Other"))), n(0.0));
    assert!(asks(&open_in(&root, "copy.rio", CRM)));
    assert!(asks(&open_in(&root, "crm.rio", &CRM.replace("My Clients", "Customers"))));
    std::fs::write(root.join("crm.rio"), CRM).unwrap();
    let s = open_in(&root, "copy.rio", CRM);
    s.choose(None).unwrap();
    assert_eq!(count(&s), n(0.0));
    drop(s);
    assert_eq!(count(&open_in(&root, "crm.rio", CRM)), n(1.0));
}

#[test]
fn a_moved_file_keeps_its_data() {
    let root = temp("moved");
    add(&open_in(&root, "crm.rio", CRM), "client", &[("name", "Ana")]);
    std::fs::remove_file(root.join("crm.rio")).unwrap();
    // A different program with the same name still has to ask.
    assert!(asks(&open_in(&root, "new.rio", &CRM.replace("    phone\n", "").replace("name phone stage", "name stage"))));
    let s = open_in(&root, "other.rio", CRM);
    assert_eq!(calc(&s, "count(client)"), n(1.0));
    assert!(matches!(s.data(), Some((_, Some(_)))));
    let _: fn(&Gate) = |_| ();
}

#[test]
fn a_program_carries_the_app() {
    let dir = temp("program");
    let write = |name: &str, bytes: &[u8]| {
        std::fs::write(dir.join(name), bytes).unwrap();
        dir.join(name)
    };
    let rio = vec![7u8; 5000];
    let app = Bundle { id: "abc".into(), source: CRM.into(), assets: [("a.png".to_string(), vec![0, 159, 255])].into(), icon: None };
    let made = build(&rio, &app);
    assert_eq!(embedded(&write("a", &made)), Some(app));
    assert!(made.starts_with(&rio));
    assert_eq!(embedded(&write("plain", &rio)), None);
    assert_eq!(embedded(&write("short", b"RIO-APP2")), None);
    let mut lying = b"x".to_vec();
    lying.extend_from_slice(&u64::MAX.to_le_bytes());
    lying.extend_from_slice(b"RIO-APP2");
    assert_eq!(embedded(&write("lying", &lying)), None);
}

#[test]
fn a_part_of_a_screen_inside_an_action_says_where_it_goes() {
    let e = crate::lang::parse("app \"A\"\n\ndisplay\n  screen \"B\"\n    text: \"y\"\n\nlogic\n  action go_on()\n    text: \"x\"\n").unwrap_err();
    assert_eq!(e.line, 9);
    assert!(e.message.contains("Put it under a screen"), "{}", e.message);
}

#[test]
fn a_total_without_a_name_says_so() {
    let e = crate::lang::parse("app \"A\"\n\nmemory\n  total = 1 + 1\n\ndisplay\n  screen \"B\"\n    text: \"y\"\n").unwrap_err();
    assert!(e.line == 4 && e.message.contains("needs a name"), "{}", e.message);
}

// ---------------------------------------------------------------- who can do what

fn acts(s: &Session, name: &str) -> Vec<Json> {
    let at = s.app.funcs.iter().position(|f| f.name == name).unwrap();
    s.act(|run| drop(run.own(at, vec![])))
}
fn tabs(j: &Json) -> Vec<&str> {
    j["screens"].as_array().unwrap().iter().filter(|x| x["hidden"] == false).map(|x| x["name"].as_str().unwrap()).collect()
}

#[test]
fn each_person_sees_and_does_what_they_can() {
    let s = open("team", include_str!("../examples/team.rio"));
    assert_eq!(tabs(&seen(&s)), ["Sign in"]);
    s.set_state("my_name", t("Ana"));
    s.set_state("my_email", t("ana@example.com"));
    s.set_state("my_password", t("long enough"));
    assert_eq!(acts(&s, "create_first"), Vec::<Json>::new());
    assert_eq!(tabs(&seen(&s)), ["Tasks", "Overview", "Members"]);

    // The password is a hash, and doesn't even reach the page.
    let kept = s.records()["member"][0].values["password"].clone();
    assert!(kept.starts_with("argon2id$"));
    assert!(!seen(&s).to_string().contains("argon2id$"));

    let bia = add(&s, "member", &[("name", "Bia"), ("email", "bia@example.com"), ("password", "another one"), ("role", "Editor")]);
    let hers = add(&s, "task", &[("title", "Hers"), ("member", &bia.to_string()), ("stage", "To do")]);
    let other = add(&s, "task", &[("title", "Secret"), ("member", "1"), ("stage", "To do")]);
    assert_eq!(seen(&s)["records"]["task"].as_array().unwrap().len(), 2);
    acts_with(&s, "sign_out()");
    s.set_state("my_email", t("BIA@example.com"));
    s.set_state("my_password", t("wrong"));
    assert_eq!(acts(&s, "enter")[0]["text"], "The email or the password is wrong.");
    s.set_state("my_password", t("another one"));
    assert_eq!(acts(&s, "enter"), Vec::<Json>::new());

    // Asking for a private screen by its number brings one that is open.
    let page = state(&s, "3", "").unwrap();
    assert_eq!((tabs(&page), page["at"].clone()), (vec!["Tasks"], json!(1)));
    assert!(!page.to_string().contains("Secret"));
    assert_eq!(page["data"]["member"]["add"], false);
    assert_eq!(page["records"]["task"][0]["can"], json!({ "change": true, "delete": false }));

    let ask = |path: &str, b: Json| crate::answers::change(&s, path, &b);
    let no = "You don't have permission to do this.";
    assert_eq!(ask("/api/delete", json!({ "data": "task", "id": hers })).unwrap_err(), no);
    assert_eq!(ask("/api/save", json!({ "data": "task", "id": other, "values": { "title": "x" } })).unwrap_err(), no);
    assert_eq!(ask("/api/save", json!({ "data": "member", "id": bia, "values": { "role": "Admin" } })).unwrap_err(), no);
    assert_eq!(ask("/api/save", json!({ "data": "member", "values": { "name": "New" } })).unwrap_err(), no);
    assert!(ask("/api/save", json!({ "data": "task", "id": hers, "values": { "stage": "Doing" } })).is_ok());
    assert_eq!(acts(&s, "finish_late")[0]["text"], no);

    // An empty password in a form means it stays the same.
    let before = s.records()["member"][1].values["password"].clone();
    s.save("member", Some(bia), &vals(&[("name", "Bia S"), ("password", "")]), None).unwrap();
    assert_eq!(s.records()["member"][1].values["password"], before);

    // Someone who isn't there any more isn't signed in.
    s.delete("member", bia).unwrap();
    assert_eq!(tabs(&seen(&s)), ["Sign in"]);
}

/// Runs one line of an action of its own.
fn acts_with(s: &Session, line: &str) -> Vec<Json> {
    let e = crate::lang::action(&s.app, line).unwrap_or_else(|e| panic!("{line}: {}", e.message));
    s.act(|run| drop(run.eval(&e)))
}

#[test]
fn rules_are_explained() {
    assert!(trouble("memory\n  list a\n    x\n    allow fly: yes").contains("fly"));
    assert!(trouble("logic\n  action go_in()\n    sign_in(\"a\", \"b\")").contains("firebase:"));
    let bad = parse("app \"A\"\n  firebase: \"a\", \"-----BEGIN PRIVATE KEY-----\"\n\ndisplay\n  screen \"s\"\n    text: \"x\"\n").unwrap_err();
    assert_eq!(bad.line, 2);
    assert!(bad.message.contains("web API key"));
}

/// A small Firebase: one account, one collection, and tokens that expire at once.
fn firebase() -> (u16, Arc<Mutex<Vec<String>>>) {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let port = server.server_addr().to_ip().unwrap().port();
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let log = seen.clone();
    std::thread::spawn(move || {
        use base64::Engine;
        let doc = |id: &str, fields: &Json| json!({ "name": format!("projects/my-app/databases/(default)/documents/tasks/{id}"), "fields": fields });
        for mut r in server.incoming_requests() {
            let mut body = String::new();
            r.as_reader().read_to_string(&mut body).unwrap();
            let who = r.headers().iter().find(|h| h.field.equiv("Authorization")).map(|h| h.value.to_string()).unwrap_or_default();
            log.lock().unwrap().push(format!("{} {} {who} {body}", r.method(), r.url()));
            let b: Json = serde_json::from_str(&body).unwrap_or_default();
            let enter = |n: &str| {
                let c = json!({ "sub": "u1", "email": "ana@example.com", "role": "admin" });
                let c = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(c.to_string());
                (200, json!({ "idToken": format!("h.{c}.{n}"), "refreshToken": "again", "expiresIn": "1" }))
            };
            let url = r.url().to_string();
            let (status, out) = match (r.method().as_str(), url.as_str()) {
                (_, u) if u.contains("signInWithPassword?key=k1") && b["password"] == "right" => enter("first"),
                (_, u) if u.contains("signInWithPassword") => (400, json!({ "error": { "message": "INVALID_LOGIN_CREDENTIALS" } })),
                (_, u) if u.contains("/token?key=k1") && body.contains("refresh_token=again") => enter("renewed"),
                (_, u) if u.ends_with("documents:runQuery") => (200, json!([{ "document": doc("t7", &json!({ "title": { "stringValue": "old" } })) }, { "readTime": "now" }])),
                ("POST", u) if u.ends_with("/documents/tasks") => (200, doc("t8", &b["fields"])),
                ("PATCH", u) if u.contains("/tasks/t8?currentDocument.exists=true&updateMask.fieldPaths=done") => (200, doc("t8", &b["fields"])),
                ("DELETE", _) => (403, json!({ "error": { "status": "PERMISSION_DENIED" } })),
                _ => (404, json!({ "error": { "status": "NOT_FOUND" } })),
            };
            let json = tiny_http::Header::from_bytes("Content-Type", "application/json").unwrap();
            r.respond(tiny_http::Response::from_string(out.to_string()).with_status_code(status).with_header(json)).unwrap();
        }
    });
    (port, seen)
}

#[test]
fn accounts_and_data_in_firebase() {
    let (port, log) = firebase();
    let code = format!("app \"Cloud\"\n  firebase: \"localhost:{port}/my-app\", \"k1\"\n\ndisplay\n  screen \"In\" when not me()\n    text: \"x\"\n\n  screen \"Admin\" when me().role is \"admin\"\n    text: me().email\n");
    let root = temp("cloud");
    let s = open_in(&root, "app.rio", &code);
    let say = |s: &Session, line: &str| acts_with(s, line).first().map(|e| e["text"].as_str().unwrap_or("").to_string());
    assert!(say(&s, "sign_in(\"ana@example.com\", \"right\")").unwrap().contains("isn't allowed to use the internet"));
    s.permit(true).unwrap();
    assert_eq!(say(&s, "sign_in(\"ana@example.com\", \"no\")").unwrap(), "The email or the password is wrong.");
    assert_eq!(say(&s, "sign_in(\"ana@example.com\", \"right\")"), None);
    assert_eq!(tabs(&seen(&s)), ["Admin"]);

    let run = |line: &str| {
        let e = crate::lang::action(&s.app, line).unwrap();
        let mut out = Value::Empty;
        let told = s.act(|run| out = run.eval(&e));
        (out, told)
    };
    let (list, _) = run("cloud_list(\"tasks\", filter: {done: no}, sort: \"title\", down: yes, limit: 5)");
    assert_eq!((list.items().len(), list.items()[0].key("title"), list.items()[0].key("id")), (1, Some(&t("old")), Some(&t("t7"))));
    let asked = log.lock().unwrap().iter().rev().find(|l| l.contains(":runQuery")).unwrap().clone();
    assert!(asked.contains(".renewed ") && asked.contains("DESCENDING") && asked.contains("\"limit\":5"), "an old token is made new first: {asked}");
    assert_eq!(run("cloud_add(\"tasks\", {title: \"new\"})").0.key("id"), Some(&t("t8")));
    assert_eq!(run("cloud_change(\"tasks\", \"t8\", {done: yes})").0.key("done"), Some(&Value::Bool(true)));
    assert_eq!(run("cloud_get(\"tasks\", \"none\")").0, Value::Empty);
    assert!(run("cloud_delete(\"tasks\", \"t8\")").1[0]["text"].as_str().unwrap().starts_with("The rules of the service"));

    // Opening again keeps the person, and leaving forgets them.
    drop(s);
    let s = open_in(&root, "app.rio", &code);
    assert_eq!(tabs(&seen(&s)), ["Admin"]);
    assert_eq!(say(&s, "sign_out()"), None);
    drop(s);
    assert_eq!(tabs(&seen(&open_in(&root, "app.rio", &code))), ["In"]);
}

#[test]
fn a_database_is_one_line() {
    let with = |line: &str| parse(&CRM.replacen('\n', &format!("\n  {line}\n"), 1));
    let o = with("database: firebase \"my-app\", \"k\"").unwrap().options;
    assert!(o.database && o.asks && o.cloud.is_some() && o.connects.len() == 3);
    assert!(!with("database: local").unwrap().options.database);
    assert!(with("database: other").unwrap_err().message.contains("database: firebase"));
    assert!(with("firebase: \"a\", \"k\"\n  database: firebase \"a\", \"k\"").unwrap_err().message.contains("only once"));
    // Without the line, records stay out of the web. With it, they can go.
    assert!(crate::web::problem(&parse(CRM).unwrap()).is_some());
    assert!(crate::web::problem(&with("database: firebase \"my-app\", \"k\"").unwrap()).is_none());
    // An app with its own sign in goes on with it, and signing in with a record isn't one.
    let own = |steps: &str| parse(&format!("app \"A\"\n  database: firebase \"a\", \"k\"\n\nmemory\n  list member\n    name\n\ndisplay\n  screen \"s\"\n    table: member\n\nlogic\n  action enter()\n    {steps}\n")).unwrap().options.asks;
    assert!(!own("sign_in(\"a\", \"b\")") && !own("sign_up(\"a\", \"b\")"));
    assert!(own("sign_in(first(member where name is trim(\"a, b\")))"));
}

/// Needs the emulators of Firebase, with the rules of `online::RULES`, behind one address that looks like the
/// services: RIO_FIREBASE=localhost:9000/demo-rio cargo test -- --ignored
/// With the id of a real project there and its key in RIO_FIREBASE_KEY, it uses the real services.
#[test]
#[ignore]
fn records_live_in_firebase() {
    let place = std::env::var("RIO_FIREBASE").unwrap();
    let key = std::env::var("RIO_FIREBASE_KEY").unwrap_or("k".into());
    let line = format!("\n  database: firebase \"{place}\", \"{key}\"");
    let code = "app \"Shop\"\n\nmemory\n  list client\n    name\n    photo\n    notes\n    orders\n\n  list note\n    text\n\n  list order\n    value: number\n    client: one client\n\n  total sold = sum(order.value)\n\ndisplay\n  screen \"s\"\n    number: sold\n\nlogic\n  action many()\n    for each i in range(30)\n      add client(name: \"c\" + i)\n\n  action half()\n    add client(name: \"half\")\n    stop \"enough\"\n";
    let online = code.replacen('\n', &format!("{line}\n"), 1);
    let email = format!("{}@example.com", uuid::Uuid::new_v4());
    println!("account: {email}");
    let names = |s: &Session| s.records().get("client").into_iter().flatten().map(|r| r.values["name"].clone()).collect::<Vec<_>>();
    let needs = |s: &Session| seen(s)["account"]["needs"].as_str().unwrap_or("").to_string();

    // Records from before the line, with everything that links them.
    let root = temp("fb-one");
    let s = open_in(&root, "app.rio", code);
    let photo = s.keep(Kept { name: "a.png".into(), kind: "image/png".into(), bytes: (0..1_600_000u32).map(|i| (i % 251) as u8).collect() }).unwrap();
    let ana = add(&s, "client", &[("name", "Ana"), ("photo", &format!("{}{photo}", crate::value::FILE))]);
    let bia = add(&s, "client", &[("name", "Bia")]);
    s.save("note", None, &vals(&[("text", "of bia")]), Some(("client", bia))).unwrap();
    add(&s, "order", &[("value", "10"), ("client", &ana.to_string())]);
    drop(s);

    let s = open_in(&root, "app.rio", &online);
    assert_eq!(needs(&s), "permission");
    s.permit(true).unwrap();
    assert_eq!(needs(&s), "sign in");
    assert!(s.save("client", None, &vals(&[("name", "x")]), None).is_err());
    assert_eq!(s.use_account("in", &email, "secret12").unwrap_err(), "The email or the password is wrong.");
    s.use_account("up", &email, "secret12").unwrap();
    assert_eq!((needs(&s).as_str(), seen(&s)["account"]["count"].as_i64()), ("move", Some(4)));
    s.use_account("move", "", "").unwrap();
    assert_eq!(needs(&s), "");
    assert_eq!(names(&s), ["Ana", "Bia"]);

    // Another computer, that has only the file and the account.
    let other = temp("fb-two");
    let b = open_in(&other, "app.rio", &online);
    b.permit(true).unwrap();
    b.use_account("in", &email, "secret12").unwrap();
    assert_eq!(needs(&b), "");
    assert_eq!(calc(&b, "sold"), n(10.0));
    assert_eq!(calc(&b, "first(order).client.name"), t("Ana"));
    assert_eq!(calc(&b, "count(client where count(notes) == 1 and name == \"Bia\")"), n(1.0));
    let got = b.file(&photo).unwrap();
    assert_eq!((got.name.as_str(), got.bytes.len(), got.bytes[1_500_000]), ("a.png", 1_600_000, (1_500_000u32 % 251) as u8));

    // What one changes, the other sees. An action sends everything together.
    let bia = b.records()["client"][1].id;
    b.save("client", Some(bia), &vals(&[("name", "Beatriz")]), None).unwrap();
    assert!(acts_with(&b, "many()").is_empty());
    assert_eq!(acts_with(&b, "half()")[0]["text"], "enough");
    s.look();
    assert_eq!((names(&s).len(), names(&s)[1].as_str(), names(&s)[2].as_str(), names(&s)[31].as_str(), names(&s)[32].as_str()), (33, "Beatriz", "c1", "c30", "half"));
    let changes = s.changes.load(std::sync::atomic::Ordering::Relaxed);
    s.look();
    assert_eq!(s.changes.load(std::sync::atomic::Ordering::Relaxed), changes, "nothing new, nothing to draw");
    // Deleting takes what belongs to it, here and there.
    s.delete("client", bia).unwrap();
    b.look();
    assert!(!names(&b).contains(&"Beatriz".to_string()) && b.records()["note"].is_empty());
    assert!(b.save("client", Some(bia), &vals(&[("name", "x")]), None).is_err());

    // Without the service nothing is lost or half done.
    if place.contains('/') {
        let get = |p: &str| crate::wire::send("GET", &format!("http://{}{p}", place.split('/').next().unwrap()), &[], None, 5.0).unwrap();
        get("/down");
        let before = names(&s);
        assert!(s.save("client", None, &vals(&[("name", "lost")]), None).is_err());
        assert!(!acts_with(&s, "many()").is_empty());
        assert_eq!(names(&s), before);
        get("/down");
    }
    add(&s, "client", &[("name", "back")]);
    assert_eq!(names(&s).last().unwrap(), "back");

    // Opening again goes straight in. Leaving forgets everything.
    drop(s);
    let s = open_in(&root, "app.rio", &online);
    assert_eq!(needs(&s), "");
    assert_eq!(names(&s).last().unwrap(), "back");
    s.use_account("out", "", "").unwrap();
    assert_eq!(needs(&s), "sign in");
    assert!(names(&s).is_empty());
    // Someone else doesn't see any of it.
    s.use_account("up", &format!("other-{email}"), "secret12").unwrap();
    assert_eq!(needs(&s), "");
    assert!(names(&s).is_empty());
    // Taking the line out shows what always stayed here.
    drop(s);
    assert_eq!(names(&open_in(&root, "app.rio", code)), ["Ana", "Bia"]);
}
