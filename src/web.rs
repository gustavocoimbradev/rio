//! An app for the web, to put on any host. With one screen it is one file with everything inside. With more,
//! each screen is a page with its own address, which search engines find, and what they share is kept once.
//!
//! The page runs rio itself, so it does the same as in the window. What it can't have is what only
//! works in a computer: records kept there, hidden keys and an API of its own.

use crate::lang::{App, Expr, Node, What};
use base64::Engine;
use serde_json::{json, Value as Json};

pub const DATA: &str = "An app for the web can't keep records with \"data\": each visitor would only see their own, and lose them. Keep them online with Firebase or Supabase, using cloud_list and cloud_add.";
pub const SECRETS: &str = "An app for the web can't have \"secrets\": anyone who opens the page could read them. Firebase and Supabase work with a public key, which can stay in the code.";
pub const ROUTES: &str = "An app for the web can't have an API of its own, because there is no program running to answer. Take out \"api\" and the routes.";

/// Why this app can't be a page, if it can't.
pub fn problem(app: &App) -> Option<&'static str> {
    if !app.data.is_empty() {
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

/// The files of an app for the web, with their names. `assets` has the pictures and other files, with their kinds.
pub fn files(page: &str, app: &App, source: &str, assets: &[(String, String, Vec<u8>)], icon: (&str, &[u8]), language: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    let url = |kind: &str, bytes: &[u8]| format!("data:{kind};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes));
    if app.screens.len() < 2 {
        let inside: serde_json::Map<String, Json> = assets.iter().map(|(n, k, b)| (n.clone(), json!(url(k, b)))).collect();
        return Ok(vec![("index.html".into(), build(page, app, source, &json!(inside), &url(icon.0, icon.1), language)?.into_bytes())]);
    }
    if let Some(p) = problem(app) {
        return Err(p.into());
    }
    const OLD: &str = "This copy of rio can't make pages for the web.";
    let cut = |text: &'_ str, from: &str, to: &str| -> Option<(String, String, String)> {
        let (before, rest) = text.split_once(from)?;
        let (inside, after) = rest.split_once(to)?;
        Some((before.into(), inside.into(), after.into()))
    };
    let (head, css, rest) = cut(page, "<style>", "</style>").ok_or(OLD)?;
    let (body, _, rest) = cut(&rest, "<script type=\"application/json\" id=\"rio-app\">", "</script>").ok_or(OLD)?;
    let (_, engine, rest) = cut(&rest, "id=\"rio-engine\">", "</script>").ok_or(OLD)?;
    let (_, js, end) = cut(&rest, "<script>", "</script>").ok_or(OLD)?;
    let mut head = head;
    // Now some things come from files next to the page.
    for (old, new) in [
        ("script-src 'unsafe-inline'", "script-src 'self'"), ("style-src ", "style-src 'self' "), ("img-src ", "img-src 'self' "),
        ("media-src ", "media-src 'self' "), ("font-src ", "font-src 'self' "),
    ] {
        head = head.replacen(old, new, 1);
    }
    let pages = addresses(app);
    let title = |i: usize| if i == 0 { app.name.clone() } else { format!("{} · {}", app.screens[i].name, app.name) };
    let titles: Vec<String> = (0..pages.len()).map(title).collect();
    let places: serde_json::Map<String, Json> = assets.iter().map(|(n, ..)| (n.clone(), json!(format!("pictures/{n}")))).collect();
    let given = json!({ "source": source, "assets": places, "pages": pages, "titles": titles, "engine": engine });
    let picture = if icon.0 == "image/svg+xml" { "icon.svg" } else { "icon.png" };
    let mut out = Vec::new();
    for (i, s) in app.screens.iter().enumerate() {
        let up = if i == 0 { "" } else { "../" };
        let open = s.when.is_none();
        let mut said = Vec::new();
        if open {
            words(&s.nodes, &mut said);
        }
        let meant = about(&said, &app.name);
        head_first(&mut said, if i == 0 { &app.name } else { &s.name });
        // Private screens and empty ones aren't for search engines.
        let hide = if open && (i == 0 || !said.is_empty()) { "" } else { "<meta name=\"robots\" content=\"noindex\">" };
        let meta = format!(
            "<title>{0}</title><meta name=\"description\" content=\"{1}\"><meta property=\"og:title\" content=\"{0}\"><meta property=\"og:description\" content=\"{1}\">{hide}<link rel=\"icon\" href=\"{up}{picture}\"><link rel=\"stylesheet\" href=\"{up}rio.css\">",
            safe(&title(i)), safe(&meant),
        );
        let mut text: String = said.iter().map(|(tag, t)| format!("<{tag}>{}</{tag}>", safe(t))).collect();
        // The way to the other pages, for who doesn't run this one.
        text.push_str("<nav>");
        for (k, other) in app.screens.iter().enumerate().filter(|(k, x)| *k != i && x.when.is_none()) {
            let to = if k == 0 { if up.is_empty() { "./".into() } else { up.to_string() } } else { format!("{up}{}/", pages[k]) };
            text.push_str(&format!("<a href=\"{}\">{}</a> ", safe(&to), safe(&other.name)));
        }
        text.push_str("</nav>");
        let mut whole = String::new();
        let mut rest = format!("{head}\u{0}{body}");
        for (mark, value) in [("%LANGUAGE%", safe(language)), ("%HEAD%", meta), ("\u{0}", String::new()), ("%BODY%", text)] {
            let (before, after) = rest.split_once(mark).ok_or(OLD)?;
            whole.push_str(before);
            whole.push_str(&value);
            rest = after.to_string();
        }
        whole.push_str(&format!("{rest}<script src=\"{up}rio.js\" data-up=\"{up}\"></script>{end}"));
        out.push((if i == 0 { "index.html".into() } else { format!("{}/index.html", pages[i]) }, whole.into_bytes()));
    }
    out.push(("rio.js".into(), format!("window.rioSite={};{js}", given.to_string().replace('<', "\\u003c")).into_bytes()));
    out.push(("rio.css".into(), css.into_bytes()));
    out.push((picture.into(), icon.1.to_vec()));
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
        let code = "app \"A & B %APP%\"\n\nscreen \"Home\"\n  title: \"</script><b>\"\n  box\n    text: \"This is long enough to say what it is about.\"\n";
        let page = build(PAGE, &parse(code).unwrap(), code, &json!({ "a.png": "data:x" }), "data:image/png;base64,AA", "en").unwrap();
        assert!(page.contains("<title>A &amp; B %APP%</title>") && page.contains("content=\"This is long enough to say what it is about.\""));
        assert!(page.contains("<h1>&lt;/script&gt;&lt;b&gt;</h1><p>This is"));
        assert_eq!(page.matches("</script>").count(), 1);
        let given = page.split("<script>").nth(1).unwrap().split("</script>").next().unwrap();
        assert_eq!(serde_json::from_str::<Json>(given).unwrap()["source"], code);
    }

    #[test]
    fn each_screen_is_a_page_with_its_address() {
        let page = "<html lang=\"%LANGUAGE%\"><meta content=\"script-src 'unsafe-inline'; style-src 'x'\">%HEAD%<style>a{}</style><main>%BODY%</main><script type=\"application/json\" id=\"rio-app\">%APP%</script><script type=\"text/plain\" id=\"rio-engine\">ENGINE</script><script>go()</script></html>";
        let code = "app \"Shop\"\n\nstate on = no\n\nscreen \"Início\"\n  title: \"Hi %BODY%\"\n\nscreen \"Preços & Planos\"\n  title: \"</main>\"\n\nscreen \"precos planos\"\n  title: \"b\"\n\nscreen \"Mine\" when on\n  title: \"private words\"\n";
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
    fn what_only_works_in_a_computer_is_refused_with_the_reason() {
        let no = |code: &str| build(PAGE, &parse(code).unwrap(), code, &json!({}), "", "en").unwrap_err();
        assert_eq!(no("app \"A\"\n\ndata note\n  title\n\nscreen \"Home\"\n  table: note\n"), DATA);
        assert_eq!(no("app \"A\"\n  secrets: my_key\n\nscreen \"Home\"\n  title: \"A\"\n"), SECRETS);
        assert_eq!(no("app \"A\"\n  api: 8080\n\nroute GET /a\n  return 1\n\nscreen \"Home\"\n  title: \"A\"\n"), ROUTES);
        assert!(build("nothing", &parse("app \"A\"\n\nscreen \"Home\"\n  title: \"A\"\n").unwrap(), "", &json!({}), "", "en").is_err());
    }
}
