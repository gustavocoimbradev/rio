//! Sends one request and brings what came back, whatever it is.

use std::io::Read;
use std::time::Duration;
pub use ureq::http::Uri;
use ureq::config::IpFamily;
use ureq::http::Request;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

const LIMIT: u64 = 50_000_000;

pub struct Got {
    pub status: u16,
    /// With the names in lowercase.
    pub headers: Vec<(String, String)>,
    pub bytes: Vec<u8>,
}

fn agent(seconds: f64, family: IpFamily) -> ureq::Agent {
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs_f64(seconds)))
        .user_agent("nyx")
        .ip_family(family)
        .build()
        .into()
}

pub fn send(method: &str, url: &str, headers: &[(String, String)], body: Option<&str>, seconds: f64) -> Result<Got, String> {
    let bad = |_| "One of the headers of this request isn't valid.".to_string();
    // What goes wrong is told without the address, which may carry a key.
    let failed = |e: ureq::Error| match e {
        ureq::Error::Timeout(_) => "The service took too long to answer.".to_string(),
        ureq::Error::HostNotFound => "Could not find this service. Check the internet connection.".into(),
        e => format!("Could not talk to the service: {e}"),
    };
    let send = |family: IpFamily| -> Result<_, String> {
        let agent = agent(seconds, family);
        let req = headers.iter().fold(Request::builder().method(method).uri(url), |r, (k, v)| r.header(k, v));
        Ok(match body {
            None => agent.run(req.body(()).map_err(bad)?),
            Some(b) => agent.run(req.body(b.to_string()).map_err(bad)?),
        })
    };
    // Many networks announce IPv6 without carrying it, and waiting for that to fail takes
    // long. The older kind goes first, and the other one only when it can't even connect.
    let mut res = match send(IpFamily::Ipv4Only)? {
        // Nothing was sent yet, so trying again can't do anything twice.
        Err(ureq::Error::HostNotFound | ureq::Error::ConnectionFailed) => send(IpFamily::Any)?,
        other => other,
    }
    .map_err(failed)?;
    let text = |v: &ureq::http::HeaderValue| String::from_utf8_lossy(v.as_bytes()).into_owned();
    let headers = res.headers().iter().map(|(k, v)| (k.as_str().to_string(), text(v))).collect();
    let mut bytes = Vec::new();
    let read = res.body_mut().as_reader().take(LIMIT + 1).read_to_end(&mut bytes);
    read.map_err(|e| format!("The answer of the service stopped halfway: {e}"))?;
    if bytes.len() as u64 > LIMIT {
        return Err("The answer of the service is too large.".into());
    }
    Ok(Got { status: res.status().as_u16(), headers, bytes })
}
