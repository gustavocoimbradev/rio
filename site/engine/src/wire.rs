//! Requests to other services, sent by the browser.

pub use http::Uri;
use serde_json::{json, Value as Json};

#[link(wasm_import_module = "rio")]
extern "C" {
    /// Asks the page for something. What it gives is written in a place made with `room`.
    fn page(at: *const u8, size: usize) -> u64;
}

pub struct Got {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub bytes: Vec<u8>,
}

pub fn tell(what: &str, body: &[u8]) -> Vec<u8> {
    let mut all = what.as_bytes().to_vec();
    all.push(b'\n');
    all.extend(body);
    // The page only reads these bytes, and gives back a place it got from `room`, or nothing.
    unsafe {
        let got = page(all.as_ptr(), all.len());
        if got == 0 { vec![] } else { crate::take((got >> 32) as usize as *mut u8, got as u32 as usize) }
    }
}

pub fn send(method: &str, url: &str, headers: &[(String, String)], body: Option<&str>, _: f64) -> Result<Got, String> {
    let ask = json!({ "method": method, "url": url, "headers": headers, "body": body });
    let got = tell("send", ask.to_string().as_bytes());
    let split = got.iter().position(|b| *b == b'\n').unwrap_or(got.len());
    let head: Json = serde_json::from_slice(&got[..split]).unwrap_or_default();
    let status = head["status"].as_u64().unwrap_or(0) as u16;
    if status == 0 {
        return Err("The browser could not reach this service. Many services only answer the installed Rio.".into());
    }
    let one = |h: &Json| Some((h[0].as_str()?.to_lowercase(), h[1].as_str()?.to_string()));
    let headers = head["headers"].as_array().into_iter().flatten().filter_map(one).collect();
    Ok(Got { status, headers, bytes: got.get(split + 1..).unwrap_or_default().to_vec() })
}
