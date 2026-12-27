//! The data of the page is gone when it closes, so there is nothing to lock.

use argon2::{Algorithm, Argon2, Params, Version};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::path::Path;
use zeroize::Zeroizing;

pub type Key = Zeroizing<[u8; 32]>;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tag {
    pub name: String,
    pub file: String,
    pub hash: String,
    pub used: String,
}

pub enum Opened {
    Key(Key),
    NeedsPassword,
}

pub fn new_key() -> Result<Key, String> {
    Ok(Zeroizing::new([0; 32]))
}
pub fn new_token() -> Result<String, String> {
    Err("This works only in the installed Nyx.".into())
}
pub fn check_new(_: &str) -> Result<(), String> {
    Ok(())
}
pub fn tag(_: &Path) -> Option<Tag> {
    None
}
pub fn write(_: &Path, _: &Tag, _: &Key, _: Option<&str>) -> Result<(), String> {
    Ok(())
}
pub fn open(_: &Path, _: Option<&str>) -> Result<Opened, String> {
    new_key().map(Opened::Key)
}
pub fn is_locked(_: &Path) -> bool {
    false
}
pub fn retag(_: &Path, _: &Tag) -> Result<(), String> {
    Ok(())
}

fn stretch(password: &str, salt: &[u8], (m, t, l): (u32, u32, u32)) -> Result<Key, String> {
    let params = Params::new(m, t, l, Some(32)).map_err(|e| e.to_string())?;
    let mut key = Zeroizing::new([0; 32]);
    let done = Argon2::new(Algorithm::Argon2id, Version::V0x13, params).hash_password_into(password.as_bytes(), salt, &mut *key);
    done.map(|_| key).map_err(|e| e.to_string())
}

pub fn hash_password(password: &str) -> Result<String, String> {
    let mut salt = [0; 16];
    getrandom::fill(&mut salt).map_err(|e| e.to_string())?;
    let cost = (19_456, 2, 1);
    let key = stretch(password, &salt, cost)?;
    Ok(format!("argon2id${}${}${}${}${}", cost.0, cost.1, cost.2, STANDARD.encode(salt), STANDARD.encode(*key)))
}

pub fn check_password(password: &str, hash: &str) -> bool {
    let p: Vec<&str> = hash.split('$').collect();
    let ["argon2id", m, t, l, salt, key] = p.as_slice() else { return false };
    let (Ok(m), Ok(t), Ok(l), Ok(salt), Ok(key)) = (m.parse(), t.parse(), l.parse(), STANDARD.decode(salt), STANDARD.decode(key))
    else {
        return false;
    };
    stretch(password, &salt, (m, t, l)).is_ok_and(|k| crate::value::same_secret(&*k, &key))
}
