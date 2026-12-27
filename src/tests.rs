use crate::eval::{number, Eval, Value};
use crate::lang::{parse, Kind};
use crate::store::Store;
use chrono::NaiveDate;
use std::collections::BTreeMap;
use std::path::PathBuf;

const CRM: &str = include_str!("../examples/clients.nyx");

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nyx-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("app.db")
}

fn vals(list: &[(&str, &str)]) -> BTreeMap<String, String> {
    list.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn error(change: impl Fn(String) -> String) -> String {
    let e = parse(&change(CRM.to_string())).unwrap_err();
    format!("{}: {}", e.line, e.message)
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
fn calculates_the_crm() {
    let app = parse(CRM).unwrap();
    let path = temp("calc");
    let store = Store::open(&path, &app).unwrap();
    let add = |name: &str, stage: &str, value: &str| {
        store.save(&app, "client", None, &vals(&[("name", name), ("stage", stage), ("value", value)]), None).unwrap()
    };
    let ana = add("Ana", "Lead", "1.500,50");
    let bia = add("Bia", "Talking", "R$ 2.000");
    add("Caio", "Won", "9999");
    add("Davi", "Lead", "a combinar");
    let note = |owner: i64, date: &str| {
        store.save(&app, "note", None, &vals(&[("text", "hi"), ("date", date)]), Some(("client", owner))).unwrap()
    };
    note(ana, "2026-12-13");
    note(ana, "2026-01-01");
    note(bia, "2026-12-12");

    let records = store.load(&app).unwrap();
    let mut eval =
        Eval { app: &app, records: &records, today: NaiveDate::from_ymd_opt(2026, 12, 27).unwrap(), skipped: 0 };
    assert_eq!(eval.eval(&app.totals[0].expr, None), Value::Num(3500.5));
    assert_eq!(eval.skipped, 1);

    let forgotten = &app.data("client").unwrap().calc("forgotten").unwrap().expr;
    let got: Vec<Value> = records["client"].iter().map(|r| eval.eval(forgotten, Some(("client", r)))).collect();
    // Ana's last note is exactly 14 days old, Bia's is 15. Clients without notes don't count.
    assert_eq!(got, [false, true, false, false].map(Value::Bool));
}

#[test]
fn keeps_what_was_typed() {
    let app = parse(CRM).unwrap();
    let store = Store::open(&temp("typed"), &app).unwrap();
    let typed = vals(&[("name", "'; DROP TABLE client; --"), ("phone", "011 2345"), ("value", "007")]);
    store.save(&app, "client", None, &typed, None).unwrap();
    assert_eq!(store.load(&app).unwrap()["client"][0].values, typed);
}

#[test]
fn refuses_unknown_names_when_saving() {
    let app = parse(CRM).unwrap();
    let store = Store::open(&temp("unknown"), &app).unwrap();
    assert!(store.save(&app, "client", None, &vals(&[("name\" = 1 --", "x")]), None).is_err());
    assert!(store.save(&app, "nope", None, &vals(&[("name", "x")]), None).is_err());
    assert!(store.save(&app, "note", None, &vals(&[("text", "x")]), Some(("client", 99))).is_err());
    assert!(store.save(&app, "client", Some(99), &vals(&[("name", "x")]), None).is_err());
}

#[test]
fn deleting_removes_what_belongs_to_it() {
    let app = parse(CRM).unwrap();
    let mut store = Store::open(&temp("delete"), &app).unwrap();
    let a = store.save(&app, "client", None, &vals(&[("name", "A")]), None).unwrap();
    let b = store.save(&app, "client", None, &vals(&[("name", "B")]), None).unwrap();
    for id in [a, b] {
        store.save(&app, "note", None, &vals(&[("text", "x")]), Some(("client", id))).unwrap();
    }
    store.delete(&app, "client", a).unwrap();
    let left = store.load(&app).unwrap();
    assert_eq!(left["client"].len(), 1);
    assert_eq!(left["note"].len(), 1);
    assert_eq!(left["note"][0].owners["client"], b);
}

#[test]
fn changing_the_app_keeps_the_data() {
    let path = temp("change");
    let app = parse(CRM).unwrap();
    let store = Store::open(&path, &app).unwrap();
    assert!(store.backup.is_none());
    store.save(&app, "client", None, &vals(&[("name", "Ana"), ("phone", "123")]), None).unwrap();
    drop(store);

    let without_phone = CRM.replace("name, phone, value", "name, email, value").replace("(name, phone, stage)", "(name, email, stage)");
    let changed = parse(&without_phone).unwrap();
    let store = Store::open(&path, &changed).unwrap();
    assert!(store.backup.as_ref().unwrap().exists());
    assert_eq!(store.load(&changed).unwrap()["client"][0].values["name"], "Ana");
    drop(store);

    let store = Store::open(&path, &app).unwrap();
    assert!(store.backup.is_none());
    assert_eq!(store.load(&app).unwrap()["client"][0].values["phone"], "123");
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
    assert_eq!(error(|s| s.replace("client by stage", "client by stagee")), "16: I don't know \"stagee\". Did you mean \"stage\"?");
    assert_eq!(error(|s| s.replace("(Lead, Talking)\n", "(Lead, Talkin)\n")), "6: I don't know \"Talkin\". Did you mean \"Talking\"?");
    assert_eq!(error(|s| s.replace("sum(", "summ(")), "12: I don't know \"summ\". Did you mean \"sum\"?");
    assert_eq!(error(|s| s.replace("text, date", "text, date # hi")), "10: Nyx has no comments. Remove everything from \"#\" on.");
    assert_eq!(error(|s| s.replace("text, date", "text, id")), "10: \"id\" is a Nyx word. Choose another name.");
    assert_eq!(error(|s| s.replace("  open = ", "  open = open or ")), "6: \"open\" depends on itself.");
    assert!(error(|s| s.replace("last(notes.date)", "notes")).contains("is a list"));
    assert!(error(|s| s.replace("app \"My Clients\"", "")).contains("app name"));
}

#[test]
fn never_panics_on_broken_files() {
    for cut in 0..CRM.len() {
        let _ = parse(&CRM[..cut]);
        let _ = parse(&CRM[cut..]);
        let _ = parse(&format!("{}({}", &CRM[..cut], &CRM[cut..]));
    }
    let _ = parse(&format!("app \"x\"\ntotal t = {}1", "(".repeat(5000)));
}

mod home {
    use super::*;
    use crate::home::{find, new_file, Match, Origin};
    use crate::store::identify;
    use std::path::Path;

    struct Pc {
        root: PathBuf,
    }

    impl Pc {
        fn new(name: &str) -> Pc {
            let root = temp(name).parent().unwrap().to_path_buf();
            std::fs::create_dir_all(root.join("data")).unwrap();
            Pc { root }
        }
        fn data(&self) -> PathBuf {
            self.root.join("data")
        }
        fn write(&self, file: &str, source: &str) -> Origin {
            let path = self.root.join(file);
            std::fs::write(&path, source).unwrap();
            Origin::new(&parse(source).unwrap().name, &path, source)
        }
        /// Opens an app for the first time and gives its data file.
        fn first_open(&self, origin: &Origin) -> PathBuf {
            assert_eq!(find(&self.data(), origin), Match::New);
            let path = new_file(&self.data());
            let app = parse(CRM).unwrap();
            let mut store = Store::open(&path, &app).unwrap();
            store.remember(origin).unwrap();
            store.save(&app, "client", None, &vals(&[("name", "Ana")]), None).unwrap();
            path
        }
    }

    fn asks(m: Match, about: &Path) {
        match m {
            Match::Ask(list) => assert_eq!(list.iter().map(|k| k.path.as_path()).collect::<Vec<_>>(), [about]),
            other => panic!("should ask, but got {other:?}"),
        }
    }

    #[test]
    fn same_file_keeps_its_data_even_when_edited() {
        let pc = Pc::new("same");
        let data = pc.first_open(&pc.write("crm.nyx", CRM));
        let edited = pc.write("crm.nyx", &CRM.replace("Won, Lost", "Won, Lost, Paused"));
        assert_eq!(find(&pc.data(), &edited), Match::Found(data));
    }

    #[test]
    fn moved_file_keeps_its_data() {
        let pc = Pc::new("moved");
        let data = pc.first_open(&pc.write("crm.nyx", CRM));
        std::fs::remove_file(pc.root.join("crm.nyx")).unwrap();
        assert_eq!(find(&pc.data(), &pc.write("other.nyx", CRM)), Match::Found(data));
    }

    #[test]
    fn asks_when_unsure() {
        let pc = Pc::new("ask");
        let data = pc.first_open(&pc.write("crm.nyx", CRM));
        asks(find(&pc.data(), &pc.write("copy.nyx", CRM)), &data);
        asks(find(&pc.data(), &pc.write("crm.nyx", &CRM.replace("My Clients", "Customers"))), &data);
        // A different program with the same name, after the first one was deleted.
        std::fs::remove_file(pc.root.join("crm.nyx")).unwrap();
        asks(find(&pc.data(), &pc.write("new.nyx", &CRM.replace("phone, ", ""))), &data);
    }

    #[test]
    fn unrelated_app_starts_empty() {
        let pc = Pc::new("unrelated");
        pc.first_open(&pc.write("crm.nyx", CRM));
        std::fs::write(pc.data().join("junk.db"), "not a database").unwrap();
        assert_eq!(find(&pc.data(), &pc.write("b.nyx", &CRM.replace("My Clients", "Other"))), Match::New);
    }

    #[test]
    fn data_copied_to_another_computer_is_recognized() {
        let (a, b) = (Pc::new("pc-a"), Pc::new("pc-b"));
        let data = a.first_open(&a.write("crm.nyx", CRM));
        let moved = b.data().join(data.file_name().unwrap());
        std::fs::copy(&data, &moved).unwrap();
        std::fs::remove_dir_all(&a.root).unwrap();
        assert_eq!(find(&b.data(), &b.write("crm.nyx", CRM)), Match::Found(moved));
    }

    #[test]
    fn copy_and_restore() {
        let pc = Pc::new("restore");
        let origin = pc.write("crm.nyx", CRM);
        let path = pc.first_open(&origin);
        let app = parse(CRM).unwrap();
        let mut store = Store::open(&path, &app).unwrap();
        let copy = store.copy().unwrap();
        store.save(&app, "client", None, &vals(&[("name", "Bia")]), None).unwrap();

        assert!(store.restore(b"not a database", &app, &origin).is_err());
        assert!(store.restore(b"", &app, &origin).is_err());
        assert_eq!(store.load(&app).unwrap()["client"].len(), 2);

        store.restore(&copy, &app, &origin).unwrap();
        let clients = &store.load(&app).unwrap()["client"];
        assert_eq!(clients.len(), 1);
        assert_eq!(clients[0].values["name"], "Ana");
        assert_eq!(identify(store.backup.as_ref().unwrap()).unwrap().records, 2);
        let left: Vec<_> = std::fs::read_dir(pc.data()).unwrap().flatten().map(|e| e.file_name()).collect();
        assert_eq!(left.len(), 2, "only the data and its backup should remain: {left:?}");
    }

    #[test]
    fn refuses_a_copy_with_hidden_commands() {
        let pc = Pc::new("trigger");
        let origin = pc.write("crm.nyx", CRM);
        let path = pc.first_open(&origin);
        let bad = pc.root.join("bad.db");
        std::fs::copy(&path, &bad).unwrap();
        rusqlite::Connection::open(&bad)
            .unwrap()
            .execute_batch("CREATE TRIGGER t AFTER INSERT ON client BEGIN DELETE FROM client; END")
            .unwrap();
        let app = parse(CRM).unwrap();
        let mut store = Store::open(&path, &app).unwrap();
        assert!(store.restore(&std::fs::read(&bad).unwrap(), &app, &origin).is_err());
    }
}

#[test]
fn an_empty_total_is_plain_zero() {
    let app = parse(CRM).unwrap();
    let store = Store::open(&temp("zero"), &app).unwrap();
    assert!(crate::server::state(&app, &store).unwrap().to_string().contains(r#""forecast":{"skipped":0,"value":0.0}"#));
}

#[test]
fn a_program_carries_the_app() {
    use crate::program::{build, embedded};
    let dir = temp("program").parent().unwrap().to_path_buf();
    let write = |name: &str, bytes: &[u8]| {
        std::fs::write(dir.join(name), bytes).unwrap();
        dir.join(name)
    };
    let nyx = vec![7u8; 5000];
    let made = build(&nyx, CRM);
    assert_eq!(embedded(&write("a", &made)).as_deref(), Some(CRM));
    assert!(made.starts_with(&nyx));
    assert_eq!(embedded(&write("plain", &nyx)), None);
    assert_eq!(embedded(&write("short", b"NYX-APP1")), None);
    let mut lying = b"x".to_vec();
    lying.extend_from_slice(&u64::MAX.to_le_bytes());
    lying.extend_from_slice(b"NYX-APP1");
    assert_eq!(embedded(&write("lying", &lying)), None);
}

#[test]
fn the_console_calculates() {
    use crate::lang::expression;
    let app = parse(CRM).unwrap();
    let store = Store::open(&temp("console"), &app).unwrap();
    for (name, stage, value) in [("A", "Lead", "100"), ("B", "Won", "50"), ("C", "Won", "?")] {
        store.save(&app, "client", None, &vals(&[("name", name), ("stage", stage), ("value", value)]), None).unwrap();
    }
    let records = store.load(&app).unwrap();
    let run = |text: &str| expression(&app, text).map(|e| Eval::new(&app, &records).eval(&e, None)).map_err(|e| e.message);
    assert_eq!(run("forecast * 2"), Ok(Value::Num(200.0)));
    assert_eq!(run("count(client where stage == Won)"), Ok(Value::Num(2.0)));
    assert_eq!(run("count(client where stage == \"Won\" and not open)"), Ok(Value::Num(2.0)));
    assert_eq!(run("forcast"), Err("I don't know \"forcast\". Did you mean \"forecast\"?".into()));
    assert!(run("").is_err());
    assert!(run("open").is_err());
}

#[test]
fn editing_the_code_keeps_the_same_data() {
    use crate::server::{respond, Opened};
    let file = temp("editing").with_file_name("editing.nyx");
    std::env::set_var("NYX_HOME", file.with_file_name("editing-home"));
    std::fs::write(&file, CRM).unwrap();
    let mut opened = Opened::new(file.clone()).unwrap();
    respond(&mut opened, false, "/api/save", br#"{"data":"client","values":{"name":"Ana"}}"#);
    let mut now = |source: &str| {
        std::fs::write(&file, source).unwrap();
        String::from_utf8(respond(&mut opened, true, "/api/state", b"").2).unwrap()
    };
    assert!(now("app").contains("\"problem\""));
    let renamed = now(&CRM.replace("My Clients", "Customers"));
    assert!(renamed.contains("Customers") && renamed.contains("Ana"), "{renamed}");
}

#[test]
fn views_filter_order_and_group() {
    let app = parse(
        r#"app "Money"
data entry
  what, amount, due
  type: Food, Home
  paid: no, yes
  late = not paid and due < today
total open = sum(entry.amount where paid == no)
total this_month = count(entry where month(due) == month(today))
screen "All"
  chart: sum(entry.amount) by type
  chart: count(entry) by month(due)
  table: entry(what, paid) where not paid
  sort: amount down
  calendar: entry by due where late
  cards: entry
  search: what
"#,
    )
    .unwrap();
    let store = Store::open(&temp("views"), &app).unwrap();
    let today = chrono::Local::now().date_naive().to_string();
    for (what, amount, due, kind, paid) in
        [("a", "9", "2020-01-05", "Food", "no"), ("b", "10", &today, "Home", "no"), ("c", "", "", "Food", ""), ("d", "5", "2020-01-09", "Food", "yes")]
    {
        let v = vals(&[("what", what), ("amount", amount), ("due", due), ("type", kind), ("paid", paid)]);
        store.save(&app, "entry", None, &v, None).unwrap();
    }
    let s = crate::server::state(&app, &store).unwrap();
    let block = |i: usize| s["screens"][0]["blocks"][i].clone();
    assert_eq!(block(0)["bars"], serde_json::json!([["Food", 14.0], ["Home", 10.0]]));
    assert_eq!(block(1)["bars"][0], serde_json::json!(["2020-01", 2.0]));
    assert_eq!(block(2)["ids"], serde_json::json!([2, 1, 3]));
    assert_eq!(block(3)["ids"], serde_json::json!([1]));
    assert_eq!(block(4)["ids"], serde_json::json!([1, 2, 3, 4]));
    assert_eq!(s["totals"]["open"]["value"], 19.0);
    assert_eq!(s["totals"]["this_month"]["value"], 1.0);
    let wrong = |line: &str| parse(&format!("app \"x\"\ndata a\n  name, tags\ndata tag\n  name\nscreen \"s\"\n  {line}\n")).unwrap_err().message;
    assert!(wrong("chart: count(a)").contains("chart:"));
    assert!(wrong("table: a(tags)").contains("is a list"));
    assert!(wrong("board: a by name").contains("options"));
    assert!(wrong("sort: name").contains("right after"));
    assert!(wrong("tabel: a").contains("\"table\""));
}

#[test]
fn kinds_spread_through_calculations() {
    let app = parse(
        r#"app "x"
data product
  name, quantity, minimum, cost, price, bought, warranty, sales
  worth = quantity * cost
  low = quantity <= minimum
  profit = price - cost
  covered = warranty > last(sales.date)
  same = name == bought
data sale
  date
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
        if file.extension().is_some_and(|e| e == "nyx") {
            let source = std::fs::read_to_string(&file).unwrap();
            crate::server::read(&file, &source).unwrap();
        }
    }
}

#[test]
fn a_field_can_be_described_after_it_is_listed() {
    let source = "app \"x\"\ndata a\n  name, amount, stage\n  amount: number\n  stage: One, Two\nscreen \"s\"\n  table: a\n";
    let app = parse(source).unwrap();
    let fields: Vec<_> = app.data[0].fields.iter().map(|f| (f.name.as_str(), f.kind.name())).collect();
    assert_eq!(fields, [("name", "text"), ("amount", "number"), ("stage", "choice")]);
    assert!(parse(&source.replace("  stage: One", "  amount: text\n  stage: One")).is_err());
}

#[test]
fn an_empty_number_adds_nothing() {
    let app = parse("app \"x\"\ndata a\n  name, price, discount, day\n  day: date\n  final_price = price - discount\n  double = discount * 2\n  left = day - today\ntotal t = sum(a.price)\nscreen \"s\"\n  table: a\n").unwrap();
    let store = Store::open(&temp("empty"), &app).unwrap();
    store.save(&app, "a", None, &vals(&[("name", "x"), ("price", "50")]), None).unwrap();
    store.save(&app, "a", None, &vals(&[("name", "y")]), None).unwrap();
    let s = crate::server::state(&app, &store).unwrap();
    assert_eq!(s["records"]["a"][0]["calcs"], serde_json::json!({ "final_price": 50.0, "double": null, "left": null }));
    assert_eq!(s["records"]["a"][1]["calcs"]["final_price"], serde_json::Value::Null);
}
