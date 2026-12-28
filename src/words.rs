//! The texts of rio in other languages. They are written in English in the code, and the window translates most of
//! them. What is here is for the few that Windows shows by itself.

use serde_json::Value as Json;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::LazyLock;

const ENGLISH: usize = 9;
const UNKNOWN: usize = 10;
static WORDS: LazyLock<Json> = LazyLock::new(|| serde_json::from_str(include_str!("ui/words.json")).expect("valid words"));
static LANGUAGE: AtomicUsize = AtomicUsize::new(UNKNOWN);

/// The column of a language in the file of words.
fn column(tag: &str) -> usize {
    match tag.get(..2).unwrap_or("") {
        "pt" => 0,
        "es" => 1,
        _ => ENGLISH,
    }
}

/// The language the window is using.
pub fn set(tag: &str) {
    LANGUAGE.store(column(tag), Ordering::Relaxed);
}

/// The language of the computer, for what shows before there is a window.
#[cfg(windows)]
fn system() -> usize {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // SAFETY: takes nothing and only gives a number.
    match unsafe { GetUserDefaultUILanguage() } & 0x3ff {
        0x16 => 0,
        0x0a => 1,
        _ => ENGLISH,
    }
}
#[cfg(not(windows))]
fn system() -> usize {
    let said = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|n| std::env::var(n).ok().filter(|v| !v.is_empty()));
    said.map_or(ENGLISH, |v| column(&v))
}

/// The two letters of the language of the person.
pub fn tag() -> &'static str {
    match system() {
        0 => "pt",
        1 => "es",
        _ => "en",
    }
}

/// A text in the language of the person.
pub fn t(text: &str) -> &str {
    let at = match LANGUAGE.load(Ordering::Relaxed) {
        UNKNOWN => system(),
        at => at,
    };
    WORDS[text][at].as_str().unwrap_or(text)
}

/// A text with something in the place of its {}.
#[cfg(window)]
pub fn with(text: &str, value: impl std::fmt::Display) -> String {
    t(text).replacen("{}", &value.to_string(), 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_has_its_translations() {
        for (text, to) in WORDS.as_object().unwrap() {
            let to = to.as_array().unwrap();
            assert_eq!(to.len(), 2, "{text}");
            for one in to {
                let one = one.as_str().unwrap();
                assert!(!one.trim().is_empty(), "{text}");
                assert_eq!(one.matches("{}").count(), text.matches("{}").count(), "{text}");
            }
        }
    }

    #[test]
    fn the_window_has_every_text_it_uses() {
        let pages = [include_str!("ui/app.js"), include_str!("ui/parts.js"), include_str!("ui/editor.js"), include_str!("ui/hub.js"), include_str!("ui/assistant.js")];
        for page in pages {
            for piece in page.split(" t(\"").chain(page.split("(t(\"")).skip(1) {
                let end = piece.match_indices('"').map(|(i, _)| i).find(|&i| i == 0 || piece.as_bytes()[i - 1] != b'\\').unwrap_or(0);
                let text: String = serde_json::from_str(&format!("\"{}\"", &piece[..end])).unwrap_or_default();
                assert!(text.is_empty() || piece.len() > 4000 || WORDS.get(&text).is_some(), "no translation: {text}");
            }
        }
    }
}
