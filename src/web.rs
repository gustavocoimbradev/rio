//! An app as a page for the web: one file with everything inside, to put on any host.
//!
//! The page runs rio itself, so it does the same as in the window. What it can't have is what only
//! works in a computer: records kept there, hidden keys and an API of its own.

use crate::lang::{App, Expr, Node, What};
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
    let about: String = said.iter().map(|w| &w.1).find(|t| t.chars().count() > 50).or(said.iter().map(|w| &w.1).max_by_key(|t| t.chars().count())).unwrap_or(&app.name).chars().take(160).collect();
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
    fn what_only_works_in_a_computer_is_refused_with_the_reason() {
        let no = |code: &str| build(PAGE, &parse(code).unwrap(), code, &json!({}), "", "en").unwrap_err();
        assert_eq!(no("app \"A\"\n\ndata note\n  title\n\nscreen \"Home\"\n  table: note\n"), DATA);
        assert_eq!(no("app \"A\"\n  secrets: my_key\n\nscreen \"Home\"\n  title: \"A\"\n"), SECRETS);
        assert_eq!(no("app \"A\"\n  api: 8080\n\nroute GET /a\n  return 1\n\nscreen \"Home\"\n  title: \"A\"\n"), ROUTES);
        assert!(build("nothing", &parse("app \"A\"\n\nscreen \"Home\"\n  title: \"A\"\n").unwrap(), "", &json!({}), "", "en").is_err());
    }
}
