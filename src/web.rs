//! An app for the web, to put on any host. With one screen it is one file with everything inside. With more,
//! each screen is a page with its own address, which search engines find, and what they share is kept once.
//!
//! The page runs rio itself, so it does the same as in the window. What it can't have is what only
//! works in a computer: records kept there, hidden keys and an API of its own.

use crate::lang::{App, Expr, Node, What};
use base64::Engine;
use serde_json::{json, Value as Json};

pub const DATA: &str = "An app for the web can't keep records with \"list\": each visitor would only see their own, and lose them. Keep them online with Firebase, in a line under app: database: firebase \"my-project\", \"AIza...\"";
pub const SECRETS: &str = "An app for the web can't have \"secrets\": anyone who opens the page could read them. Firebase works with a public key, which can stay in the code.";
pub const ROUTES: &str = "An app for the web can't have an API of its own, because there is no program running to answer. Take out \"api\" and the routes.";

/// Why this app can't be a page, if it can't.
pub fn problem(app: &App) -> Option<&'static str> {
    if !app.data.is_empty() && !app.options.database {
        return Some(DATA);
    }
    if !app.options.secrets.is_empty() {
        return Some(SECRETS);
    }
    (app.options.api.is_some() || !app.routes.is_empty()).then_some(ROUTES)
}

/// rio in one page, with places for an app.
#[cfg(not(target_arch = "wasm32"))]
pub const PAGE: &str = include_str!(concat!(env!("OUT_DIR"), "/page.html"));

fn safe(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// What the first screen says, for who reads the page without running it, like search engines.
fn words(nodes: &[Node], out: &mut Vec<(&'static str, String)>) {
    for n in nodes {
        match &n.what {
            What::Text("markdown", Expr::Text(t)) => out.extend(plain(t)),
            What::Text(tag, Expr::Text(t)) if !t.trim().is_empty() => {
                out.push((match *tag { "title" => "h1", "subtitle" => "h2", _ => "p" }, t.clone()));
            }
            What::If(branches, other) => {
                branches.iter().for_each(|b| words(&b.1, out));
                words(other, out);
            }
            _ => {}
        }
        words(&n.under, out);
    }
}

/// A text in Markdown without its marks: the headings, and each line of the rest. Code stays out.
fn plain(text: &str) -> Vec<(&'static str, String)> {
    let mut code = false;
    let mut out = Vec::new();
    for l in text.lines().map(str::trim) {
        if l.starts_with("```") {
            code = !code;
            continue;
        }
        let words = l.trim_start_matches(['#', '|', '-', ' ']);
        if code || words.is_empty() {
            continue;
        }
        let mut said = String::new();
        let mut rest = words;
        // A link leaves only its text.
        while let Some((before, after)) = rest.split_once("](") {
            said.push_str(&before.replacen('[', "", 1));
            rest = after.split_once(')').map_or("", |x| x.1);
        }
        said.push_str(rest);
        let tag = match l.len() - l.trim_start_matches('#').len() { 1 => "h1", 0 => "p", _ => "h2" };
        out.push((tag, said.replace("**", "").replace('`', "")));
    }
    out
}

/// The name of a screen as an address.
fn slug(name: &str) -> String {
    const PLAIN: [(&str, char); 8] = [("áàâãäåā", 'a'), ("éèêëē", 'e'), ("íìîïī", 'i'), ("óòôõöō", 'o'), ("úùûüū", 'u'), ("çć", 'c'), ("ñń", 'n'), ("ýÿ", 'y')];
    let mut out = String::new();
    for c in name.to_lowercase().chars() {
        let c = PLAIN.iter().find(|p| p.0.contains(c)).map_or(c, |p| p.1);
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

/// The address of each screen. The first one is the start of the site, and no two are the same.
fn addresses(app: &App) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (i, s) in app.screens.iter().enumerate() {
        let name = Some(slug(&s.name)).filter(|n| !n.is_empty()).unwrap_or_else(|| "page".into());
        // "pictures" has the files of the app.
        let free = |n: &String| n != "pictures" && !out.contains(n);
        let one = if i == 0 { String::new() } else if free(&name) { name } else { (2..).map(|k| format!("{name}-{k}")).find(free).unwrap() };
        out.push(one);
    }
    out
}

/// Every page has a main title: its name, when nothing in it is one.
fn head_first(said: &mut Vec<(&'static str, String)>, name: &str) {
    if !said.is_empty() && !said.iter().any(|w| w.0 == "h1") {
        said.insert(0, ("h1", name.into()));
    }
}

/// What describes a page: its longest first words.
fn about<'a>(said: &'a [(&str, String)], or: &'a str) -> String {
    let all = || said.iter().map(|w| &w.1);
    let text = all().find(|t| t.chars().count() > 50).or(all().max_by_key(|t| t.chars().count()));
    text.map_or(or, |t| t.as_str()).chars().take(160).collect()
}

/// An app in one of its languages, and where its pages are.
struct Tongue {
    tag: String,
    folder: String,
    app: App,
    pages: Vec<String>,
}

impl Tongue {
    /// The address of a page from the start of the site: "", "plans/" or "pt/planos/".
    fn at(&self, page: usize) -> String {
        let page = &self.pages[page];
        if page.is_empty() { self.folder.clone() } else { format!("{}{page}/", self.folder) }
    }
    fn title(&self, page: usize) -> String {
        if page == 0 { self.app.name.clone() } else { format!("{} · {}", self.app.screens[page].name, self.app.name) }
    }
}

const OLD: &str = "This copy of rio can't make pages for the web.";

/// The files of an app for the web, with their names. `assets` has the pictures and other files, with their kinds.
pub fn files(page: &str, app: &App, source: &str, assets: &[(String, String, Vec<u8>)], icon: (&str, &[u8]), language: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    let url = |kind: &str, bytes: &[u8]| format!("data:{kind};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes));
    if app.screens.len() < 2 && app.tongues.is_empty() && app.options.site.is_none() {
        let inside: serde_json::Map<String, Json> = assets.iter().map(|(n, k, b)| (n.clone(), json!(url(k, b)))).collect();
        return Ok(vec![("index.html".into(), build(page, app, source, &json!(inside), &url(icon.0, icon.1), language)?.into_bytes())]);
    }
    if let Some(p) = problem(app) {
        return Err(p.into());
    }
    let cut = |text: &str, from: &str, to: &str| -> Option<(String, String, String)> {
        let (before, rest) = text.split_once(from)?;
        let (inside, after) = rest.split_once(to)?;
        Some((before.into(), inside.into(), after.into()))
    };
    let (mut head, css, rest) = cut(page, "<style>", "</style>").ok_or(OLD)?;
    let (body, _, rest) = cut(&rest, "<script type=\"application/json\" id=\"rio-app\">", "</script>").ok_or(OLD)?;
    let (_, engine, rest) = cut(&rest, "id=\"rio-engine\">", "</script>").ok_or(OLD)?;
    let (_, js, end) = cut(&rest, "<script>", "</script>").ok_or(OLD)?;
    // Now some things come from files next to the page.
    for (old, new) in [
        ("script-src 'unsafe-inline'", "script-src 'self'"), ("style-src ", "style-src 'self' "), ("img-src ", "img-src 'self' "),
        ("media-src ", "media-src 'self' "), ("font-src ", "font-src 'self' "), ("frame-src ", "frame-src 'self' "),
    ] {
        head = head.replacen(old, new, 1);
    }
    let own = app.options.language.clone().unwrap_or_else(|| language.to_string());
    let tags = if app.tongues.is_empty() { vec![own.clone()] } else { app.tongues.clone() };
    let mut tongues = Vec::new();
    for tag in tags {
        let app = crate::lang::parse_in(source, &tag).map_err(|e| e.message)?;
        let mut pages = addresses(&app);
        // The folders of the languages come first.
        for p in &mut pages {
            if !p.is_empty() && (app.tongues.contains(p) || p == "pictures") {
                p.push_str("-page");
            }
        }
        tongues.push(Tongue { folder: if tag == own { String::new() } else { format!("{tag}/") }, tag, app, pages });
    }
    let places: serde_json::Map<String, Json> = assets.iter().map(|(n, ..)| (n.clone(), json!(format!("pictures/{n}")))).collect();
    let about_each: serde_json::Map<String, Json> = tongues.iter().map(|t| {
        let titles: Vec<String> = (0..t.pages.len()).map(|i| t.title(i)).collect();
        (t.tag.clone(), json!({ "folder": t.folder, "pages": t.pages, "titles": titles }))
    }).collect();
    let site = app.options.site.as_deref();
    let given = json!({ "source": source, "assets": places, "tongues": about_each, "site": site, "engine": engine });
    let picture = if icon.0 == "image/svg+xml" { "icon.svg" } else { "icon.png" };
    let mut out = Vec::new();
    let mut map = String::new();
    for t in &tongues {
        for (i, s) in t.app.screens.iter().enumerate() {
            let here = t.at(i);
            let up = "../".repeat(here.matches('/').count());
            let open = s.when.is_none();
            let mut said = Vec::new();
            if open {
                words(&s.nodes, &mut said);
            }
            let meant = s.about.clone().or_else(|| t.app.options.about.clone().filter(|_| i == 0)).unwrap_or_else(|| about(&said, &t.app.name));
            head_first(&mut said, if i == 0 { &t.app.name } else { &s.name });
            // Private screens and empty ones aren't for search engines.
            let seen = open && (i == 0 || !said.is_empty() || s.about.is_some());
            let mut meta = format!(
                "<title>{0}</title><meta name=\"description\" content=\"{1}\"><meta property=\"og:type\" content=\"website\"><meta property=\"og:title\" content=\"{0}\"><meta property=\"og:description\" content=\"{1}\">",
                safe(&t.title(i)), safe(&meant),
            );
            if !seen {
                meta.push_str("<meta name=\"robots\" content=\"noindex\">");
            }
            if let Some(site) = site {
                meta.push_str(&format!("<link rel=\"canonical\" href=\"{0}\"><meta property=\"og:url\" content=\"{0}\">", safe(&format!("{site}{here}"))));
                if tongues.len() > 1 {
                    for (tag, other) in tongues.iter().map(|o| (o.tag.as_str(), o)).chain([("x-default", &tongues[0])]) {
                        meta.push_str(&format!("<link rel=\"alternate\" hreflang=\"{tag}\" href=\"{}\">", safe(&format!("{site}{}", other.at(i)))));
                    }
                }
                if let Some(p) = s.picture.as_ref().or(t.app.options.picture.as_ref()) {
                    meta.push_str(&format!("<meta property=\"og:image\" content=\"{}\"><meta name=\"twitter:card\" content=\"summary_large_image\">", safe(&format!("{site}pictures/{}", crate::net::encode(p)))));
                }
                if seen {
                    map.push_str(&format!("<url><loc>{}</loc></url>", safe(&format!("{site}{here}"))));
                }
            }
            meta.push_str(&format!("<link rel=\"icon\" href=\"{up}{picture}\"><link rel=\"stylesheet\" href=\"{up}rio.css\">"));
            let mut text: String = said.iter().map(|(tag, t)| format!("<{tag}>{}</{tag}>", safe(t))).collect();
            // The way to the other pages, for who doesn't run this one.
            let from = |to: String| if up.is_empty() && to.is_empty() { "./".to_string() } else { format!("{up}{to}") };
            text.push_str("<nav>");
            for (k, other) in t.app.screens.iter().enumerate().filter(|(k, x)| *k != i && x.when.is_none()) {
                text.push_str(&format!("<a href=\"{}\">{}</a> ", safe(&from(t.at(k))), safe(&other.name)));
            }
            for other in tongues.iter().filter(|o| o.tag != t.tag) {
                text.push_str(&format!("<a href=\"{}\" hreflang=\"{1}\">{1}</a> ", safe(&from(other.at(i))), other.tag));
            }
            text.push_str("</nav>");
            let mut whole = String::new();
            let mut rest = format!("{head}\u{0}{body}");
            for (mark, value) in [("%LANGUAGE%", format!("{0}\" data-tongue=\"{0}", safe(&t.tag))), ("%HEAD%", meta), ("\u{0}", String::new()), ("%BODY%", text)] {
                let (before, after) = rest.split_once(mark).ok_or(OLD)?;
                whole.push_str(before);
                whole.push_str(&value);
                rest = after.to_string();
            }
            whole.push_str(&format!("{rest}<script src=\"{up}rio.js\" data-up=\"{up}\"></script>{end}"));
            out.push((format!("{here}index.html"), whole.into_bytes()));
        }
    }
    out.push(("rio.js".into(), format!("window.rioSite={};{js}", given.to_string().replace('<', "\\u003c")).into_bytes()));
    out.push(("rio.css".into(), css.into_bytes()));
    out.push((picture.into(), icon.1.to_vec()));
    if site.is_some() {
        out.push(("sitemap.xml".into(), format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{map}</urlset>").into_bytes()));
    }
    out.extend(assets.iter().map(|(n, _, b)| (format!("pictures/{n}"), b.clone())));
    Ok(out)
}

/// The files as the one the person gets: the page itself, or a .zip when there are more.
pub fn pack(name: &str, mut files: Vec<(String, Vec<u8>)>) -> (String, Vec<u8>) {
    if files.len() == 1 {
        return files.remove(0);
    }
    (format!("{name}.zip"), zip(&files))
}

/// A .zip whose files are only put together, not made smaller: hosts do that by themselves.
fn zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let (mut out, mut list) = (Vec::new(), Vec::new());
    for (name, bytes) in files {
        let at = out.len() as u32;
        // Version, names in UTF-8, not compressed, and the first of January of 1980.
        let mut about: Vec<u8> = [20u16, 0x800, 0, 0, 0x21].iter().flat_map(|n| n.to_le_bytes()).collect();
        about.extend([crc(bytes), bytes.len() as u32, bytes.len() as u32].iter().flat_map(|n| n.to_le_bytes()));
        about.extend((name.len() as u32).to_le_bytes());
        out.extend(b"PK\x03\x04");
        out.extend(&about);
        out.extend(name.as_bytes());
        out.extend(bytes);
        list.extend(b"PK\x01\x02\x14\0");
        list.extend(&about);
        list.extend([0u8; 10]);
        list.extend(at.to_le_bytes());
        list.extend(name.as_bytes());
    }
    let (at, count) = (out.len() as u32, files.len() as u16);
    out.extend(&list);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend([count, count].iter().flat_map(|n| n.to_le_bytes()));
    out.extend([list.len() as u32, at].iter().flat_map(|n| n.to_le_bytes()));
    out.extend([0u8; 2]);
    out
}

fn crc(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |c, b| (0..8).fold(c ^ *b as u32, |c, _| (c >> 1) ^ (0xEDB8_8320 & (c & 1).wrapping_neg())))
}

/// Puts the app in the page. The marks come in this order, and what goes in one is never read for another.
/// `assets` has the address of each picture, with its bytes inside.
pub fn build(page: &str, app: &App, source: &str, assets: &Json, icon: &str, language: &str) -> Result<String, String> {
    if let Some(p) = problem(app) {
        return Err(p.into());
    }
    let mut said = Vec::new();
    if let Some(s) = app.screens.iter().find(|s| s.when.is_none()) {
        words(&s.nodes, &mut said);
    }
    let about = about(&said, &app.name);
    head_first(&mut said, &app.name);
    let body: String = said.iter().map(|(tag, t)| format!("<{tag}>{}</{tag}>", safe(t))).collect();
    let icon = if icon.starts_with("data:image/") { icon } else { "" };
    let given = json!({ "source": source, "assets": assets }).to_string().replace('<', "\\u003c");
    let mut out = String::with_capacity(page.len() + given.len() + 4096);
    let mut rest = page;
    let head = format!(
        "<title>{0}</title><meta name=\"description\" content=\"{1}\"><meta property=\"og:title\" content=\"{0}\"><meta property=\"og:description\" content=\"{1}\">{2}",
        safe(&app.name), safe(&about), if icon.is_empty() { String::new() } else { format!("<link rel=\"icon\" href=\"{}\">", safe(icon)) },
    );
    for (mark, value) in [("%LANGUAGE%", safe(language)), ("%HEAD%", head), ("%BODY%", body), ("%APP%", given)] {
        let (before, after) = rest.split_once(mark).ok_or("This copy of rio can't make pages for the web.")?;
        out.push_str(before);
        out.push_str(&value);
        rest = after;
    }
    out.push_str(rest);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::parse;

    const PAGE: &str = "<html lang=\"%LANGUAGE%\">%HEAD%<main>%BODY%</main><script>%APP%</script>";

    #[test]
    fn a_page_has_everything_and_nothing_escapes_from_its_place() {
        let code = "app \"A & B %APP%\"\n\ndisplay\n  screen \"Home\"\n    title: \"</script><b>\"\n    box\n      text: \"This is long enough to say what it is about.\"\n";
        let page = build(PAGE, &parse(code).unwrap(), code, &json!({ "a.png": "data:x" }), "data:image/png;base64,AA", "en").unwrap();
        assert!(page.contains("<title>A &amp; B %APP%</title>") && page.contains("content=\"This is long enough to say what it is about.\""));
        assert!(page.contains("<h1>&lt;/script&gt;&lt;b&gt;</h1><p>This is"));
        assert_eq!(page.matches("</script>").count(), 1);
        let given = page.split("<script>").nth(1).unwrap().split("</script>").next().unwrap();
        assert_eq!(serde_json::from_str::<Json>(given).unwrap()["source"], code);
    }

    #[test]
    fn markdown_is_read_without_its_marks() {
        let said = plain("# Hello\n\nSee [the **docs**](https://a.b/c) and `code`.\n\n```\nhidden\n```\n- one\n");
        assert_eq!(said, [("h1", "Hello".to_string()), ("p", "See the docs and code.".into()), ("p", "one".into())]);
    }

    #[test]
    fn each_screen_is_a_page_with_its_address() {
        let page = "<html lang=\"%LANGUAGE%\"><meta content=\"script-src 'unsafe-inline'; style-src 'x'\">%HEAD%<style>a{}</style><main>%BODY%</main><script type=\"application/json\" id=\"rio-app\">%APP%</script><script type=\"text/plain\" id=\"rio-engine\">ENGINE</script><script>go()</script></html>";
        let code = "app \"Shop\"\n\nmemory\n  temporary on = no\n\ndisplay\n  screen \"Início\"\n    title: \"Hi %BODY%\"\n\n  screen \"Preços & Planos\"\n    title: \"</main>\"\n\n  screen \"precos planos\"\n    title: \"b\"\n\n  screen \"Mine\" when on\n    title: \"private words\"\n";
        let files = files(page, &parse(code).unwrap(), code, &[("a.png".into(), "image/png".into(), vec![1])], ("image/png", b"i"), "pt").unwrap();
        let names: Vec<&str> = files.iter().map(|f| f.0.as_str()).collect();
        assert_eq!(names, ["index.html", "precos-planos/index.html", "precos-planos-2/index.html", "mine/index.html", "rio.js", "rio.css", "icon.png", "pictures/a.png"]);
        let text = |i: usize| String::from_utf8(files[i].1.clone()).unwrap();
        assert!(text(0).contains("<title>Shop</title>") && text(0).contains("<h1>Hi %BODY%</h1><nav><a href=\"precos-planos/\">"));
        assert!(text(1).contains("<title>Preços &amp; Planos · Shop</title>") && text(1).contains("<h1>&lt;/main&gt;</h1>") && text(1).contains("<a href=\"../\">Início</a>"));
        assert!(text(1).contains("src=\"../rio.js\" data-up=\"../\"></script></html>") && text(1).contains("script-src 'self'; style-src 'self' 'x'"));
        assert!(!text(3).contains("private words") && text(3).contains("noindex") && !text(0).contains("mine/"));
        assert!(text(4).starts_with("window.rioSite={") && text(4).ends_with("};go()") && !text(4).contains("</main>"));
        assert_eq!(crc(b"123456789"), 0xCBF4_3926);
        let (name, zip) = pack("Shop", files);
        assert!(name == "Shop.zip" && zip.starts_with(b"PK\x03\x04"));
    }

    #[test]
    fn each_language_has_its_pages_and_they_know_each_other() {
        let page = "<html lang=\"%LANGUAGE%\"><meta content=\"script-src 'unsafe-inline'\">%HEAD%<style></style><main>%BODY%</main><script type=\"application/json\" id=\"rio-app\">%APP%</script><script type=\"text/plain\" id=\"rio-engine\">E</script><script>go()</script></html>";
        let code = "app \"Shop\"\n  language: en\n  site: \"https://a.co/shop\"\n  picture: \"card.png\"\n\ndisplay\n  screen \"Home\"\n    about: \"Things to buy\"\n    link: \"Prices\"\n\n  screen \"Prices\"\n    title: \"Fair\"\n\nwords pt\n  \"Prices\": \"Preços\"\n  \"Fair\": \"Justo\"\n";
        let app = parse(code).unwrap();
        assert!(app.assets.contains("card.png"));
        let files = files(page, &app, code, &[], ("image/png", b"i"), "es").unwrap();
        let get = |n: &str| String::from_utf8(files.iter().find(|f| f.0 == n).unwrap_or_else(|| panic!("{n}")).1.clone()).unwrap();
        let one = get("pt/precos/index.html");
        assert!(one.contains("<html lang=\"pt\" data-tongue=\"pt\">") && one.contains("<h1>Justo</h1>") && one.contains("src=\"../../rio.js\""), "{one}");
        assert!(one.contains("hreflang=\"en\" href=\"https://a.co/shop/prices/\"") && one.contains("rel=\"canonical\" href=\"https://a.co/shop/pt/precos/\""));
        assert!(get("index.html").contains("content=\"Things to buy\"") && get("prices/index.html").contains("og:image\" content=\"https://a.co/shop/pictures/card.png"));
        assert_eq!(get("sitemap.xml").matches("<loc>").count(), 4);
    }

    #[test]
    fn what_only_works_in_a_computer_is_refused_with_the_reason() {
        let no = |code: &str| build(PAGE, &parse(code).unwrap(), code, &json!({}), "", "en").unwrap_err();
        assert_eq!(no("app \"A\"\n\nmemory\n  list note\n    title\n\ndisplay\n  screen \"Home\"\n    table: note\n"), DATA);
        assert_eq!(no("app \"A\"\n  secrets: my_key\n\ndisplay\n  screen \"Home\"\n    title: \"A\"\n"), SECRETS);
        assert_eq!(no("app \"A\"\n  api: 8080\n\ndisplay\n  screen \"Home\"\n    title: \"A\"\n\nlogic\n  route GET /a\n    result 1\n"), ROUTES);
        assert!(build("nothing", &parse("app \"A\"\n\ndisplay\n  screen \"Home\"\n    title: \"A\"\n").unwrap(), "", &json!({}), "", "en").is_err());
    }
}
