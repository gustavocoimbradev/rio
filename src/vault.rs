//! Keeps the data secret.
//!
//! - Each data file is encrypted (SQLCipher, AES-256) with its own random key.
//! - The key sits next to it in a `.key` file, sealed so that only this person, on this
//!   computer, can open it. On Windows that is done by the system (DPAPI).
//! - The seal also covers which app the data belongs to: editing that by hand breaks it.
//! - With a password, the key is locked a second time with it (Argon2id).
//! - A copy to take elsewhere is a different file, encrypted only with a password.
//!
//! Passwords are never written anywhere. Without one, what it locks can't be recovered.

use argon2::{Algorithm, Argon2, Params, Version};
use base64::{engine::general_purpose::STANDARD, Engine};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use serde_json::{json, Value as Json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

pub type Key = Zeroizing<[u8; 32]>;

pub fn random<const N: usize>() -> Result<[u8; N], String> {
    let mut out = [0; N];
    getrandom::fill(&mut out).map_err(|_| "The computer could not create a safe key.")?;
    Ok(out)
}

pub fn new_key() -> Result<Key, String> {
    random().map(Zeroizing::new)
}

/// A key to give to other programs, as text.
pub fn new_token() -> Result<String, String> {
    let b: [u8; 32] = random()?;
    Ok(format!("nyx_{}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)))
}

// ---------------------------------------------------------------- passwords

/// How hard it is to try a password: memory in KiB, rounds and lanes.
type Cost = (u32, u32, u32);
const COST: Cost = if cfg!(test) { (64, 1, 1) } else { (131_072, 3, 1) };
pub const SHORTEST: usize = 10;

pub fn check_new(password: &str) -> Result<(), String> {
    if password.chars().count() < SHORTEST {
        return Err(format!("Use at least {SHORTEST} characters. A few words together work well."));
    }
    let mut kinds: Vec<char> = password.to_lowercase().chars().collect();
    kinds.sort();
    kinds.dedup();
    let lower = password.to_lowercase();
    let easy = ["password", "1234567890", "0123456789", "qwertyuiop", "senha12345"];
    if kinds.len() < 5 || easy.iter().any(|e| lower.starts_with(e)) {
        return Err("This password is too easy to guess. A few words together work well.".into());
    }
    Ok(())
}

fn stretch(password: &str, salt: &[u8], (memory, rounds, lanes): Cost) -> Result<Key, String> {
    // Limits, because these come from a file: opening it must not take all the memory.
    if memory > 1 << 20 || rounds > 20 || lanes > 8 {
        return Err("This file isn't valid.".into());
    }
    let params = Params::new(memory, rounds, lanes, Some(32)).map_err(|_| "This file isn't valid.")?;
    let mut out = Zeroizing::new([0; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), salt, out.as_mut())
        .map_err(|_| "Not enough memory to check the password.")?;
    Ok(out)
}

fn seal(key: &Key, data: &[u8], about: &[u8]) -> Result<Vec<u8>, String> {
    let nonce: [u8; 24] = random()?;
    let made = XChaCha20Poly1305::new((&**key).into()).encrypt(XNonce::from_slice(&nonce), Payload { msg: data, aad: about });
    let mut out = nonce.to_vec();
    out.extend(made.map_err(|_| "Could not encrypt.")?);
    Ok(out)
}

fn unseal(key: &Key, sealed: &[u8], about: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let (nonce, data) = sealed.split_at_checked(24)?;
    let open = XChaCha20Poly1305::new((&**key).into()).decrypt(XNonce::from_slice(nonce), Payload { msg: data, aad: about });
    open.ok().map(Zeroizing::new)
}

/// For apps that keep people's passwords.
pub fn hash_password(password: &str) -> Result<String, String> {
    let salt: [u8; 16] = random()?;
    let cost = if cfg!(test) { COST } else { (19_456, 2, 1) };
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

// ---------------------------------------------------------------- copies to take elsewhere

const COPY: &[u8; 8] = b"NYXCOPY1";
const HEAD: usize = 8 + 12 + 16;

pub fn lock_copy(data: &[u8], password: &str) -> Result<Vec<u8>, String> {
    check_new(password)?;
    let salt: [u8; 16] = random()?;
    let mut out = COPY.to_vec();
    for n in [COST.0, COST.1, COST.2] {
        out.extend(n.to_le_bytes());
    }
    out.extend(salt);
    let sealed = seal(&stretch(password, &salt, COST)?, data, &out)?;
    out.extend(sealed);
    Ok(out)
}

pub fn open_copy(file: &[u8], password: &str) -> Result<Zeroizing<Vec<u8>>, String> {
    if file.starts_with(b"SQLite format 3") {
        return Err("This copy was made by an old version, without a password, and is no longer accepted.".into());
    }
    let (head, sealed) = file.split_at_checked(HEAD).filter(|(h, _)| h.starts_with(COPY)).ok_or("This file is not a copy of Nyx data.")?;
    let n = |i: usize| u32::from_le_bytes(head[i..i + 4].try_into().expect("four bytes"));
    let key = stretch(password, &head[20..], (n(8), n(12), n(16)))?;
    unseal(&key, sealed, head).ok_or_else(|| "Wrong password, or the file is damaged.".into())
}

// ---------------------------------------------------------------- the key of a data file

/// Which app a data file belongs to. It is read before anything is opened.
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

pub fn key_file(data: &Path) -> PathBuf {
    data.with_extension("key")
}

/// What ties a key to one data file, one app and one computer.
fn seal_about(data: &Path, tag: &Tag) -> [u8; 32] {
    let mut h = Sha256::new();
    let id = data.file_stem().unwrap_or_default().to_string_lossy();
    for part in ["nyx-key-2", &id, &tag.name, &tag.file, &computer()] {
        h.update((part.len() as u64).to_le_bytes());
        h.update(part);
    }
    h.finalize().into()
}

fn read(data: &Path) -> Option<Json> {
    serde_json::from_slice(&std::fs::read(key_file(data)).ok()?).ok()
}

pub fn tag(data: &Path) -> Option<Tag> {
    let j = read(data)?;
    let t = |n: &str| j[n].as_str().map(String::from);
    Some(Tag { name: t("name")?, file: t("file")?, hash: t("hash")?, used: t("used")? })
}

fn around(data: &Path) -> &Path {
    data.parent().unwrap_or(Path::new("."))
}

/// Writes the key of a data file, locked with a password when there is one.
pub fn write(data: &Path, tag: &Tag, key: &Key, password: Option<&str>) -> Result<(), String> {
    let mut j = json!({ "version": 2, "name": tag.name, "file": tag.file, "hash": tag.hash, "used": tag.used });
    let mut inner = Zeroizing::new(key.to_vec());
    if let Some(p) = password {
        let salt: [u8; 16] = random()?;
        inner = Zeroizing::new(seal(&stretch(p, &salt, COST)?, &**key, b"nyx-lock")?);
        j["lock"] = json!({ "salt": STANDARD.encode(salt), "cost": [COST.0, COST.1, COST.2] });
    }
    store(data, tag, &inner, j)
}

fn store(data: &Path, tag: &Tag, inner: &[u8], mut j: Json) -> Result<(), String> {
    j["key"] = json!(STANDARD.encode(system::protect(around(data), inner, &seal_about(data, tag))?));
    // Replaced in one step: a power cut can't leave half a key.
    let to = key_file(data);
    let temp = to.with_extension("key-new");
    let done = (|| {
        let mut f = std::fs::File::create(&temp)?;
        std::io::Write::write_all(&mut f, j.to_string().as_bytes())?;
        f.sync_all()?;
        std::fs::rename(&temp, &to)
    })();
    done.map_err(|e| format!("Could not save the key of your data: {e}"))
}

fn inner(data: &Path) -> Result<(Json, Tag, Zeroizing<Vec<u8>>), String> {
    let lost = "This data can only be opened on the computer, and by the person, that created it. To move it, save a copy with a password there.";
    let (j, tag) = read(data).zip(tag(data)).ok_or("The key of this data is missing or damaged.")?;
    let sealed = j["key"].as_str().and_then(|k| STANDARD.decode(k).ok()).ok_or(lost)?;
    let inner = system::unprotect(around(data), &sealed, &seal_about(data, &tag)).ok_or(lost)?;
    Ok((j, tag, inner))
}

pub fn open(data: &Path, password: Option<&str>) -> Result<Opened, String> {
    let (j, _, inner) = inner(data)?;
    let raw = if j["lock"].is_null() {
        inner
    } else {
        let Some(p) = password else { return Ok(Opened::NeedsPassword) };
        let salt = j["lock"]["salt"].as_str().and_then(|s| STANDARD.decode(s).ok()).ok_or("The key of this data is damaged.")?;
        let cost = |i: usize| j["lock"]["cost"][i].as_u64().unwrap_or(0) as u32;
        let key = stretch(p, &salt, (cost(0), cost(1), cost(2)))?;
        unseal(&key, &inner, b"nyx-lock").ok_or("Wrong password.")?
    };
    let key: [u8; 32] = raw.as_slice().try_into().map_err(|_| "The key of this data is damaged.")?;
    Ok(Opened::Key(Zeroizing::new(key)))
}

pub fn is_locked(data: &Path) -> bool {
    read(data).is_some_and(|j| !j["lock"].is_null())
}

/// Says that the data now belongs to this app. The key and its password stay the same.
pub fn retag(data: &Path, new: &Tag) -> Result<(), String> {
    let (mut j, _, inner) = inner(data)?;
    for (n, v) in [("name", &new.name), ("file", &new.file), ("hash", &new.hash), ("used", &new.used)] {
        j[n] = json!(v);
    }
    store(data, new, &inner, j)
}

const KEPT: &[u8] = b"nyx online key";
/// Keeps a small secret so that only this person, on this computer, can read it.
pub fn keep(file: &Path, secret: &[u8]) -> Result<(), String> {
    let folder = file.parent().ok_or("Could not find your data folder.")?;
    let sealed = system::protect(folder, secret, KEPT)?;
    std::fs::write(file, sealed).map_err(|e| format!("Could not save {}: {e}", file.display()))
}
pub fn kept(file: &Path) -> Option<Zeroizing<Vec<u8>>> {
    system::unprotect(file.parent()?, &std::fs::read(file).ok()?, KEPT)
}

/// Something that only this computer has.
fn computer() -> String {
    static ID: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ID.get_or_init(system::computer).clone()
}

#[cfg(windows)]
mod system {
    use super::Zeroizing;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RRF_SUBKEY_WOW6464KEY};

    fn blob(data: &[u8]) -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 }
    }

    fn take(out: CRYPT_INTEGER_BLOB) -> Zeroizing<Vec<u8>> {
        // SAFETY: the system filled `out` with `cbData` bytes that are ours until freed.
        unsafe {
            let bytes = std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize);
            let copy = Zeroizing::new(bytes.to_vec());
            bytes.fill(0);
            LocalFree(out.pbData as _);
            copy
        }
    }

    pub fn protect(_: &std::path::Path, data: &[u8], about: &[u8]) -> Result<Vec<u8>, String> {
        let mut out = blob(&[]);
        let (data, about) = (blob(data), blob(about));
        // SAFETY: the inputs live through the call and `out` is only read when it works.
        let ok = unsafe {
            CryptProtectData(&data, std::ptr::null(), &about, std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
        };
        if ok == 0 {
            return Err("Windows could not protect the key of your data.".into());
        }
        Ok(take(out).to_vec())
    }

    pub fn unprotect(_: &std::path::Path, data: &[u8], about: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        let mut out = blob(&[]);
        let (data, about) = (blob(data), blob(about));
        // SAFETY: as above.
        let ok = unsafe {
            CryptUnprotectData(&data, std::ptr::null_mut(), &about, std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
        };
        (ok != 0).then(|| take(out))
    }

    pub fn computer() -> String {
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (key, name) = (wide("SOFTWARE\\Microsoft\\Cryptography"), wide("MachineGuid"));
        let mut text = [0u16; 128];
        let mut size = std::mem::size_of_val(&text) as u32;
        // SAFETY: `size` is the size of `text` in bytes, and the names end in zero.
        let failed = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ | RRF_SUBKEY_WOW6464KEY,
                std::ptr::null_mut(),
                text.as_mut_ptr() as _,
                &mut size,
            )
        };
        if failed != 0 {
            return String::new();
        }
        String::from_utf16_lossy(&text).trim_end_matches('\0').to_string()
    }
}

/// Other systems have no protection common to all of them, so a key only this person can
/// read does the job. It is weaker than on Windows: use a password for private data.
#[cfg(not(windows))]
mod system {
    use super::{random, seal, unseal, Key, Zeroizing};
    use std::path::Path;

    fn own_key(folder: &Path) -> Result<Key, String> {
        let path = folder.join("computer.key");
        if let Ok(b) = std::fs::read(&path) {
            let key: [u8; 32] = b.try_into().map_err(|_| "The key of this computer is damaged.")?;
            return Ok(Zeroizing::new(key));
        }
        let key: [u8; 32] = random()?;
        let mut how = std::fs::OpenOptions::new();
        how.write(true).create_new(true);
        std::os::unix::fs::OpenOptionsExt::mode(&mut how, 0o600);
        match how.open(&path).and_then(|mut f| std::io::Write::write_all(&mut f, &key)) {
            Ok(()) => Ok(Zeroizing::new(key)),
            // Another window created it at the same moment.
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                std::thread::sleep(std::time::Duration::from_millis(50));
                own_key(folder)
            }
            Err(e) => Err(format!("Could not save the key of this computer: {e}")),
        }
    }

    pub fn protect(folder: &Path, data: &[u8], about: &[u8]) -> Result<Vec<u8>, String> {
        seal(&own_key(folder)?, data, about)
    }
    pub fn unprotect(folder: &Path, data: &[u8], about: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        unseal(&own_key(folder).ok()?, data, about)
    }
    pub fn computer() -> String {
        let id = std::fs::read_to_string("/etc/machine-id").unwrap_or_default();
        id.trim().to_string()
    }
}
