//! The assistant in the editor: free models on the internet (see online.rs), or a small one that runs here.
//!
//! With a model of this computer, nothing leaves it. The model and the engine that runs it are downloaded once,
//! only when the person asks, and are used only if they are exactly the files Nyx expects.
//! The engine is llama.cpp, running as a separate program that only this one can talk to.

use crate::home;
use crate::lang;
use crate::online;
use crate::session::lock;
use serde_json::{json, Value as Json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

/// What the model is told before every request.
pub const GUIDE: &str = include_str!("ai.md");

/// A file Nyx downloads: where it is, how large, and the fingerprint it must have.
pub struct Download {
    pub file: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
    pub size: u64,
}

pub struct Model {
    pub id: &'static str,
    pub name: &'static str,
    pub model: &'static str,
    pub about: &'static str,
    /// How much memory the computer should have, in GB.
    pub memory: u64,
    pub get: Download,
}

pub const MODELS: [Model; 3] = [
    Model {
        id: "small",
        name: "Small",
        model: "Qwen3.5 2B",
        about: "The lightest and the fastest, and the one that makes the most mistakes. For simple changes.",
        memory: 6,
        get: Download {
            file: "Qwen3.5-2B-Q4_K_M.gguf",
            url: "https://huggingface.co/unsloth/Qwen3.5-2B-GGUF/resolve/f6d5376be1edb4d416d56da11e5397a961aca8ae/Qwen3.5-2B-Q4_K_M.gguf",
            sha256: "aaf42c8b7c3cab2bf3d69c355048d4a0ee9973d48f16c731c0520ee914699223",
            size: 1_280_835_840,
        },
    },
    Model {
        id: "medium",
        name: "Medium",
        model: "Qwen3.5 4B",
        about: "The best choice for most computers: it gets most requests right.",
        memory: 8,
        get: Download {
            file: "Qwen3.5-4B-Q4_K_M.gguf",
            url: "https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/e87f176479d0855a907a41277aca2f8ee7a09523/Qwen3.5-4B-Q4_K_M.gguf",
            sha256: "00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4",
            size: 2_740_937_888,
        },
    },
    Model {
        id: "large",
        name: "Large",
        model: "Qwen3.5 9B",
        about: "Slower and heavier. For bigger requests on a strong computer.",
        memory: 16,
        get: Download {
            file: "Qwen3.5-9B-Q4_K_M.gguf",
            url: "https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/resolve/3885219b6810b007914f3a7950a8d1b469d598a5/Qwen3.5-9B-Q4_K_M.gguf",
            sha256: "03b74727a860a56338e042c4420bb3f04b2fec5734175f4cb9fa853daf52b7e8",
            size: 5_680_522_464,
        },
    },
];

/// The engine for this kind of computer, built from llama.cpp as a single file.
#[cfg(all(windows, target_arch = "x86_64"))]
const ENGINE: Option<Download> = Some(Download {
    file: "nyx-ai-engine.exe",
    url: "https://github.com/gustavocoimbradev/nyx/releases/download/ai-engine-1/nyx-ai-engine.exe",
    sha256: "a645b2988911138e1c456ecde58a2780e53949117f30238a3bf53963385a0fd9",
    size: 19_670_016,
});
#[cfg(not(all(windows, target_arch = "x86_64")))]
const ENGINE: Option<Download> = None;

/// How much text the model can keep in mind at once: the guide, the app and its answer.
const CONTEXT: usize = 8192;
const TRIES: usize = 3;
/// What starts a line with no indentation.
const BLOCKS: [&str; 9] = ["app", "data", "total", "state", "function", "action", "screen", "style", "theme"];
const STOPPED: &str = "Stopped.";

// ---------------------------------------------------------------- what is on this computer

fn folder() -> Result<PathBuf, String> {
    let dir = home::folder()?.join("ai");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    Ok(dir)
}

fn place(get: &Download) -> Result<PathBuf, String> {
    Ok(folder()?.join(get.file))
}

fn installed(get: &Download) -> bool {
    place(get).ok().and_then(|p| p.metadata().ok()).is_some_and(|m| m.len() == get.size)
}

fn model(id: &str) -> Result<&'static Model, String> {
    MODELS.iter().find(|m| m.id == id).ok_or_else(|| "There is no such model.".to_string())
}

/// An engine that is already on the computer, for the systems Nyx has no engine of its own for.
fn local_engine() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("NYX_AI_ENGINE").map(PathBuf::from).filter(|p| p.is_file()) {
        return Some(p);
    }
    if ENGINE.is_some() {
        return None;
    }
    let name = if cfg!(windows) { "llama-server.exe" } else { "llama-server" };
    std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join(name)).find(|p| p.is_file())
}

/// Why the assistant can't work here, if it can't.
fn unsupported() -> Option<String> {
    if local_engine().is_some() {
        return None;
    }
    if ENGINE.is_none() {
        return Some("The assistant comes with Nyx for Windows. On this system it works when llama-server is installed.".into());
    }
    #[cfg(target_arch = "x86_64")]
    if !(std::arch::is_x86_feature_detected!("avx2")
        && std::arch::is_x86_feature_detected!("fma")
        && std::arch::is_x86_feature_detected!("f16c")
        && std::arch::is_x86_feature_detected!("bmi2"))
    {
        return Some("The processor of this computer is too old for the assistant.".into());
    }
    None
}

/// The memory of this computer, in GB.
fn memory() -> Option<u64> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        // SAFETY: the structure is ours, zeroed, and says its own size as the function asks.
        let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        // SAFETY: `m` is a valid place for the answer.
        (unsafe { GlobalMemoryStatusEx(&mut m) } != 0).then(|| (m.ullTotalPhys as f64 / 1e9).round() as u64)
    }
    #[cfg(not(windows))]
    {
        let text = std::fs::read_to_string("/proc/meminfo").ok()?;
        let kb: f64 = text.lines().find_map(|l| l.strip_prefix("MemTotal:"))?.split_whitespace().next()?.parse().ok()?;
        Some((kb / 1e6).round() as u64)
    }
}

// ---------------------------------------------------------------- downloading

/// A download on its way.
struct Coming {
    done: Arc<AtomicU64>,
    total: u64,
    stop: Arc<AtomicBool>,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn fingerprint(file: &Path) -> std::io::Result<String> {
    let mut hash = Sha256::new();
    let mut f = std::fs::File::open(file)?;
    let mut buf = vec![0u8; 1 << 20];
    loop {
        match f.read(&mut buf)? {
            0 => return Ok(hex(&hash.finalize())),
            n => hash.update(&buf[..n]),
        }
    }
}

/// Where a file comes from. Tests point it at a server of their own: the fingerprint is checked anyway.
fn address(get: &Download) -> String {
    match std::env::var("NYX_AI_SOURCE") {
        Ok(base) if !base.is_empty() => format!("{}/{}", base.trim_end_matches('/'), get.file),
        _ => get.url.to_string(),
    }
}

pub fn web(seconds: u64) -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .max_redirects(8)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(seconds)))
        .user_agent("nyx")
        .build()
        .into()
}

/// Brings a file in pieces, continuing from where it stopped, and keeps it only if it is the one expected.
pub fn fetch(get: &Download, url: &str, to: &Path, done: &AtomicU64, stop: &AtomicBool) -> Result<(), String> {
    const PIECE: u64 = 16 << 20;
    let damaged = || "The download arrived damaged. Try again.".to_string();
    let trouble = |e: std::io::Error| format!("Could not save the download: {e}");
    if !url.starts_with("https://") && !url.starts_with("http://localhost:") && !url.starts_with("http://127.0.0.1:") {
        return Err("Downloads only come over https.".into());
    }
    let part = to.with_file_name(format!("{}.part", get.file));
    let mut have = part.metadata().map(|m| m.len()).unwrap_or(0);
    if have > get.size {
        have = 0;
    }
    let mut file = std::fs::OpenOptions::new().create(true).write(true).truncate(false).open(&part).map_err(trouble)?;
    file.set_len(have).map_err(trouble)?;
    let agent = web(600);
    let mut failures = 0;
    while have < get.size {
        if stop.load(Ordering::Relaxed) {
            return Err(STOPPED.into());
        }
        done.store(have, Ordering::Relaxed);
        let last = (have + PIECE).min(get.size) - 1;
        let piece = (|| -> Result<Vec<u8>, String> {
            let mut res = agent.get(url).header("Range", format!("bytes={have}-{last}")).call().map_err(|e| e.to_string())?;
            let status = res.status().as_u16();
            if status != 206 {
                return Err(format!("the server answered {status}"));
            }
            let mut bytes = Vec::with_capacity((last - have + 1) as usize);
            let mut reader = res.body_mut().as_reader().take(PIECE + 1);
            let mut buf = vec![0u8; 1 << 16];
            loop {
                if stop.load(Ordering::Relaxed) {
                    return Err(STOPPED.into());
                }
                match reader.read(&mut buf).map_err(|e| e.to_string())? {
                    0 => break,
                    n => {
                        bytes.extend_from_slice(&buf[..n]);
                        done.store(have + bytes.len() as u64, Ordering::Relaxed);
                    }
                }
            }
            if bytes.len() as u64 != last - have + 1 {
                return Err("the connection dropped".into());
            }
            Ok(bytes)
        })();
        match piece {
            Ok(bytes) => {
                use std::io::Seek;
                file.seek(std::io::SeekFrom::Start(have)).map_err(trouble)?;
                file.write_all(&bytes).map_err(trouble)?;
                have += bytes.len() as u64;
                failures = 0;
            }
            Err(e) if e == STOPPED => return Err(e),
            Err(e) => {
                failures += 1;
                if failures > 5 {
                    return Err(format!("The download stopped: {e}. Check the internet connection and try again."));
                }
                std::thread::sleep(Duration::from_secs(failures * 2));
            }
        }
    }
    file.sync_all().map_err(trouble)?;
    drop(file);
    done.store(have, Ordering::Relaxed);
    if fingerprint(&part).map_err(trouble)? != get.sha256 {
        let _ = std::fs::remove_file(&part);
        return Err(damaged());
    }
    std::fs::rename(&part, to).map_err(trouble)
}

/// Starts bringing a model, and the engine before it when it isn't here yet.
pub fn download(id: &str) -> Result<(), String> {
    if let Some(why) = unsupported() {
        return Err(why);
    }
    let m = model(id)?;
    let engine = ENGINE.as_ref().filter(|e| local_engine().is_none() && !installed(e));
    let mut ai = lock(&AI);
    if ai.coming.contains_key(m.id) || (installed(&m.get) && engine.is_none()) {
        return Ok(());
    }
    ai.problems.remove(m.id);
    let have = installed(&m.get);
    let coming = Coming {
        done: Arc::new(AtomicU64::new(0)),
        total: if have { 0 } else { m.get.size } + engine.map_or(0, |e| e.size),
        stop: Arc::new(AtomicBool::new(false)),
    };
    let (done, stop) = (coming.done.clone(), coming.stop.clone());
    ai.coming.insert(m.id, coming);
    drop(ai);
    std::thread::spawn(move || {
        let run = || -> Result<(), String> {
            let mut before = 0;
            if let Some(e) = engine {
                // Two models asked for at once would both want the engine.
                let _one = lock(&ENGINE_COMING);
                if !installed(e) {
                    fetch(e, &address(e), &place(e)?, &done, &stop)?;
                }
                before = e.size;
                done.store(before, Ordering::Relaxed);
            }
            if have {
                return Ok(());
            }
            let own = Arc::new(AtomicU64::new(0));
            let (shown, total, finished) = (own.clone(), done.clone(), Arc::new(AtomicBool::new(false)));
            let over = finished.clone();
            // What the page sees is the engine and the model as one download.
            let watch = std::thread::spawn(move || {
                while !over.load(Ordering::Relaxed) {
                    total.store(before + shown.load(Ordering::Relaxed), Ordering::Relaxed);
                    std::thread::sleep(Duration::from_millis(200));
                }
            });
            let r = fetch(&m.get, &address(&m.get), &place(&m.get)?, &own, &stop);
            finished.store(true, Ordering::Relaxed);
            let _ = watch.join();
            r
        };
        let r = run();
        let mut ai = lock(&AI);
        ai.coming.remove(m.id);
        match r {
            Err(e) if e != STOPPED => {
                ai.problems.insert(m.id, e);
            }
            _ => {}
        }
    });
    Ok(())
}

pub fn cancel(id: &str) -> Result<(), String> {
    let m = model(id)?;
    if let Some(c) = lock(&AI).coming.get(m.id) {
        c.stop.store(true, Ordering::Relaxed);
    }
    Ok(())
}

/// Deletes a model, and what was left of one that didn't arrive.
pub fn remove(id: &str) -> Result<(), String> {
    let m = model(id)?;
    let mut ai = lock(&AI);
    if let Some(c) = ai.coming.get(m.id) {
        c.stop.store(true, Ordering::Relaxed);
    }
    if ai.running.as_ref().is_some_and(|r| r.model == m.id) {
        ai.running = None;
    }
    ai.problems.remove(m.id);
    let file = place(&m.get)?;
    for f in [file.with_file_name(format!("{}.part", m.get.file)), file] {
        if f.exists() {
            std::fs::remove_file(&f).map_err(|e| format!("Could not delete {}: {e}", f.display()))?;
        }
    }
    Ok(())
}

/// What the page shows: what can be downloaded, what is here and what is running.
pub fn state() -> Json {
    let ai = lock(&AI);
    let engine = ENGINE.as_ref().filter(|_| local_engine().is_none());
    let extra = engine.filter(|e| !installed(e)).map_or(0, |e| e.size);
    let memory = memory();
    let models: Vec<Json> = MODELS
        .iter()
        .map(|m| {
            let coming = ai.coming.get(m.id).map(|c| json!({ "done": c.done.load(Ordering::Relaxed), "total": c.total }));
            json!({
                "id": m.id, "name": m.name, "model": m.model, "about": m.about, "memory": m.memory,
                "size": m.get.size + extra, "installed": installed(&m.get) && extra == 0, "coming": coming,
                "problem": ai.problems.get(m.id),
                "tight": memory.is_some_and(|have| have < m.memory),
            })
        })
        .collect();
    let best = match memory {
        Some(have) if have >= 8 => "medium",
        _ => "small",
    };
    json!({
        "problem": unsupported(), "memory": memory, "models": models, "best": best,
        "online": online::state(), "running": ai.running.as_ref().map(|r| r.model),
    })
}

// ---------------------------------------------------------------- the engine

struct Running {
    child: Child,
    port: u16,
    key: String,
    model: &'static str,
    used: Instant,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Default)]
struct Ai {
    coming: HashMap<&'static str, Coming>,
    problems: HashMap<&'static str, String>,
    running: Option<Running>,
    jobs: HashMap<u64, Arc<Job>>,
    next: u64,
    watching: bool,
}

static AI: LazyLock<Mutex<Ai>> = LazyLock::new(|| Mutex::new(Ai::default()));
static ENGINE_COMING: Mutex<()> = Mutex::new(());

/// Stops the engine. Called when Nyx closes.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn shutdown() {
    lock(&AI).running = None;
}

/// The engine as a program to run, only if it is the file Nyx expects.
fn engine() -> Result<PathBuf, String> {
    if let Some(p) = local_engine() {
        return Ok(p);
    }
    let e = ENGINE.as_ref().ok_or("The assistant doesn't work on this system yet.")?;
    if !installed(e) {
        return Err("Download a model first.".into());
    }
    untouched(e, place(e)?)
}

/// A program is run only while it is still, byte for byte, the one that was downloaded.
fn untouched(get: &Download, file: PathBuf) -> Result<PathBuf, String> {
    if fingerprint(&file).ok().as_deref() != Some(get.sha256) {
        let _ = std::fs::remove_file(&file);
        return Err("The engine of the assistant was changed after it was downloaded, so it was removed. Download a model again to get it back.".into());
    }
    Ok(file)
}

/// The engine dies with Nyx, however Nyx ends.
#[cfg(windows)]
fn tie(child: &Child) {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::JobObjects::*;
    static JOB: LazyLock<usize> = LazyLock::new(|| {
        // SAFETY: no name and no special security. The handle is kept until Nyx ends, on purpose.
        let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if !job.is_null() {
            // SAFETY: the structure is ours and zeroed, and its size is given.
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let size = std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
            // SAFETY: `info` lives through the call and `size` is its size.
            unsafe { SetInformationJobObject(job, JobObjectExtendedLimitInformation, &info as *const _ as *const _, size) };
        }
        job as usize
    });
    if *JOB != 0 {
        // SAFETY: both handles are valid: the job is never closed and the child is alive.
        unsafe { AssignProcessToJobObject(*JOB as _, child.as_raw_handle() as _) };
    }
}
#[cfg(not(windows))]
fn tie(_: &Child) {}

/// Starts the engine so that it ends when Nyx does.
#[cfg(target_os = "linux")]
fn spawn(mut cmd: Command) -> std::io::Result<Child> {
    use std::os::unix::process::CommandExt;
    use std::sync::mpsc::{channel, Sender};
    type Order = (Command, Sender<std::io::Result<Child>>);
    // The system ties a program to the thread that started it, so one thread that never ends starts them all.
    static KEEPER: LazyLock<Mutex<Sender<Order>>> = LazyLock::new(|| {
        let (to, orders) = channel::<Order>();
        std::thread::spawn(move || {
            for (mut cmd, back) in orders {
                let _ = back.send(cmd.spawn());
            }
        });
        Mutex::new(to)
    });
    let gone = || std::io::Error::other("the thread that starts the engine stopped");
    // SAFETY: only asks the system to stop the engine when its parent ends, which is safe after fork.
    unsafe {
        cmd.pre_exec(|| {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            Ok(())
        })
    };
    let (back, answer) = channel();
    lock(&KEEPER).send((cmd, back)).map_err(|_| gone())?;
    answer.recv().map_err(|_| gone())?
}
#[cfg(not(target_os = "linux"))]
fn spawn(mut cmd: Command) -> std::io::Result<Child> {
    cmd.spawn()
}

fn local() -> ureq::Agent {
    ureq::Agent::config_builder().http_status_as_error(false).timeout_global(None).max_redirects(0).build().into()
}

/// Makes sure the engine is running with this model, and says where it listens.
fn start(m: &'static Model, job: &Job) -> Result<(u16, String), String> {
    // Warming up and a request may both want the engine: the second waits and finds it running.
    static STARTING: Mutex<()> = Mutex::new(());
    let _one = lock(&STARTING);
    if let Some(r) = lock(&AI).running.as_mut().filter(|r| r.model == m.id) {
        if matches!(r.child.try_wait(), Ok(None)) {
            r.used = Instant::now();
            return Ok((r.port, r.key.clone()));
        }
    }
    lock(&AI).running = None;
    job.say("Starting the assistant");
    let program = engine()?;
    let file = place(&m.get)?;
    if !installed(&m.get) {
        return Err("This model isn't on this computer yet.".into());
    }
    let port = std::net::TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map_err(|e| format!("Could not start the assistant: {e}"))?.port();
    let mut random = [0u8; 24];
    getrandom::fill(&mut random).map_err(|e| format!("Could not start the assistant: {e}"))?;
    let key = hex(&random);
    let mut cmd = Command::new(&program);
    cmd.arg("-m").arg(&file)
        .args(["--host", "127.0.0.1", "--port", &port.to_string(), "--api-key", &key])
        .args(["-c", &CONTEXT.to_string(), "-np", "1", "--no-webui", "--reasoning-budget", "0", "--offline", "--log-disable"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(dir) = program.parent() {
        cmd.current_dir(dir);
        #[cfg(unix)]
        cmd.env("LD_LIBRARY_PATH", dir);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const NO_WINDOW: u32 = 0x0800_0000;
        // It works hard for a while, and what the person is doing comes first.
        const BELOW_NORMAL: u32 = 0x0000_4000;
        cmd.creation_flags(NO_WINDOW | BELOW_NORMAL);
    }
    let mut child = spawn(cmd).map_err(|e| format!("Could not start the assistant: {e}"))?;
    tie(&child);
    let agent = local();
    let begun = Instant::now();
    loop {
        if job.stop.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(STOPPED.into());
        }
        if let Ok(Some(_)) = child.try_wait() {
            return Err("The assistant could not start. This computer may not have enough free memory for this model: try a smaller one.".into());
        }
        let up = agent.get(&format!("http://127.0.0.1:{port}/health")).header("Authorization", format!("Bearer {key}")).call();
        if up.is_ok_and(|r| r.status() == 200) {
            break;
        }
        if begun.elapsed() > Duration::from_secs(300) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("The assistant took too long to start.".into());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    let mut ai = lock(&AI);
    ai.running = Some(Running { child, port, key: key.clone(), model: m.id, used: Instant::now() });
    if !ai.watching {
        ai.watching = true;
        // A model takes a lot of memory, so it doesn't stay loaded when nobody is using it.
        std::thread::spawn(|| loop {
            std::thread::sleep(Duration::from_secs(20));
            let mut ai = lock(&AI);
            let busy = ai.jobs.values().any(|j| !j.done.load(Ordering::Relaxed));
            if !busy && ai.running.as_ref().is_some_and(|r| r.used.elapsed() > Duration::from_secs(600)) {
                ai.running = None;
            }
        });
    }
    Ok((port, key))
}

// ---------------------------------------------------------------- asking

/// One request to the assistant, followed by the page while it is answered.
#[derive(Default)]
struct Job {
    text: Mutex<String>,
    /// Each attempt writes its text from the start.
    round: AtomicU64,
    stage: Mutex<String>,
    result: Mutex<Option<Json>>,
    done: AtomicBool,
    stop: AtomicBool,
}

impl Job {
    fn say(&self, stage: &str) {
        *lock(&self.stage) = stage.to_string();
    }
}

/// The code and the words of an answer. The code is there only when its block was closed.
pub fn split(answer: &str) -> (Option<String>, String) {
    let Some(open) = answer.find("```") else { return (None, answer.trim().to_string()) };
    let Some(first) = answer[open..].find('\n').map(|n| open + n + 1) else { return (None, String::new()) };
    let Some(close) = answer[first..].find("\n```").map(|n| first + n) else {
        return (None, answer[..open].trim().to_string());
    };
    let code = format!("{}\n", answer[first..close].trim_end());
    let after = &answer[close + 4..];
    let after = after.split("```").next().unwrap_or("").trim();
    let note = after.split("\n\n").next().unwrap_or("").trim();
    let before = answer[..open].trim();
    (Some(code), if note.is_empty() { before.to_string() } else { note.to_string() })
}

/// True when the answer has all it needs, so the engine can stop writing.
fn complete(answer: &str) -> bool {
    let Some(open) = answer.find("```") else { return false };
    let Some(close) = answer[open + 3..].find("\n```").map(|n| open + 3 + n + 4) else { return false };
    let after = answer[close..].trim_start();
    after.contains("```") || (after.len() > 1 && after.contains("\n\n")) || after.len() > 600
}

fn request(source: &str, text: &str) -> String {
    format!("This is the app now:\n```nyx\n{}\n```\n\n{}", source.trim_end(), text.trim())
}

/// What the engine is asked: the guide, a little of what was said before, the app and the request.
pub fn messages(source: &str, text: &str, before: &[(String, String)]) -> Vec<Json> {
    let mut all = vec![json!({ "role": "system", "content": GUIDE })];
    for (asked, answered) in before.iter().rev().take(3).rev() {
        all.push(json!({ "role": "user", "content": asked }));
        all.push(json!({ "role": "assistant", "content": answered }));
    }
    all.push(json!({ "role": "user", "content": request(source, text) }));
    all
}

/// Sends the messages and gathers the answer as it is written.
fn write(to: &Mind, messages: &[Json], warm: bool, job: &Job) -> Result<String, String> {
    let (port, key) = match to {
        Mind::Here(port, key) => (*port, key),
        Mind::Online(key) => return write_online(key, messages, job),
    };
    let body = json!({
        "messages": messages, "stream": true, "cache_prompt": true,
        "temperature": if warm { 0.6 } else { 0.0 }, "max_tokens": CONTEXT / 2,
    });
    let lost = |e: &dyn std::fmt::Display| lost(job, e);
    if job.stop.load(Ordering::Relaxed) {
        return Err(STOPPED.into());
    }
    let mut res = local()
        .post(&format!("http://127.0.0.1:{port}/v1/chat/completions"))
        .header("Authorization", format!("Bearer {key}"))
        .header("Content-Type", "application/json")
        .send(body.to_string())
        .map_err(|e| lost(&e))?;
    let long = |said: &str| match said.contains("context") {
        true => "This app is too long for the assistant on this computer.".to_string(),
        false => "The assistant could not answer this.".to_string(),
    };
    if res.status() != 200 {
        let mut said = String::new();
        let _ = res.body_mut().as_reader().take(100_000).read_to_string(&mut said);
        return Err(long(&said));
    }
    listen(res.body_mut().as_reader(), job, |_, said| long(said))
}

/// Asks the free models. The request and the code of the app go, and never the data saved in it.
fn write_online(key: &str, messages: &[Json], job: &Job) -> Result<String, String> {
    let models = online::models();
    let body = json!({ "model": models[0], "models": models, "messages": messages, "stream": true, "max_tokens": 16_000, "reasoning": { "effort": "low" } });
    if job.stop.load(Ordering::Relaxed) {
        return Err(STOPPED.into());
    }
    let mut res = web(300)
        .post(&online::address())
        .header("Authorization", format!("Bearer {key}"))
        .header("Content-Type", "application/json")
        .send(body.to_string())
        .map_err(|_| "Could not reach the online assistant. Check the internet connection.".to_string())?;
    let status = res.status().as_u16();
    if status != 200 {
        let mut said = String::new();
        let _ = res.body_mut().as_reader().take(100_000).read_to_string(&mut said);
        return Err(online::refusal(status, &said));
    }
    listen(res.body_mut().as_reader(), job, |code, said| online::refusal(code, said))
}

fn lost(job: &Job, e: &dyn std::fmt::Display) -> String {
    match job.stop.load(Ordering::Relaxed) {
        true => STOPPED.to_string(),
        false => format!("The assistant stopped answering: {e}"),
    }
}

/// Gathers an answer as it arrives.
fn listen(from: impl Read, job: &Job, refused: impl Fn(u16, &str) -> String) -> Result<String, String> {
    let mut answer = String::new();
    for line in BufReader::new(from).lines() {
        if job.stop.load(Ordering::Relaxed) {
            return Err(STOPPED.into());
        }
        let line = line.map_err(|e| lost(job, &e))?;
        let Some(data) = line.strip_prefix("data: ") else { continue };
        if data == "[DONE]" {
            break;
        }
        let Ok(j) = serde_json::from_str::<Json>(data) else { continue };
        if let Some(e) = j.get("error") {
            return Err(refused(e["code"].as_u64().unwrap_or(500) as u16, e["message"].as_str().unwrap_or("")));
        }
        if let Some(piece) = j["choices"][0]["delta"]["content"].as_str() {
            answer.push_str(piece);
            lock(&job.text).push_str(piece);
            // Small models like to say everything twice.
            if complete(&answer) {
                break;
            }
        }
    }
    Ok(answer)
}

/// New data that no screen shows in a way that lets records be added.
fn forgotten(before: &str, code: &str) -> Option<String> {
    let names = |s: &str| s.lines().filter_map(|l| l.strip_prefix("data ")).map(|n| n.trim().to_string()).collect::<Vec<_>>();
    let old = names(before);
    names(code).into_iter().filter(|n| !old.contains(n)).find(|n| {
        !code.lines().any(|l| {
            let l = l.trim_start();
            let shown = ["table:", "cards:", "board:", "calendar:", "form:"].iter().find_map(|p| l.strip_prefix(p));
            let is = |rest: &str| rest.trim_start().strip_prefix(n.as_str()).is_some_and(|r| !r.starts_with(|c: char| c.is_alphanumeric() || c == '_'));
            shown.is_some_and(is) || l.split("add ").skip(1).any(is) || l.split("open new ").skip(1).any(is)
        })
    })
}

/// Who answers: the engine of this computer, or the free models with the person's key.
enum Mind {
    Here(u16, String),
    Online(String),
}

fn work(m: Option<&'static Model>, source: &str, text: &str, before: &[(String, String)], job: &Job) -> Result<Json, String> {
    // About three letters for each piece the model reads, and the answer is the whole app again.
    if m.is_some() && GUIDE.len() / 3 + source.len() * 2 / 3 + 600 > CONTEXT {
        return Err("This app is too long for the assistant on this computer. It works with apps of up to about 200 lines.".into());
    }
    let mind = match m {
        Some(m) => start(m, job).map(|(port, key)| Mind::Here(port, key))?,
        None => Mind::Online(online::key().ok_or("Connect the online assistant first.")?),
    };
    // Code that doesn't work yet, like one left from another request, goes with what is wrong in it.
    let text = match lang::parse(source) {
        Err(e) if !source.trim().is_empty() => format!("{text}\n\n(Nyx refuses the file as it is now. Line {}: {} Fix that too.)", e.line, e.message),
        _ => text.to_string(),
    };
    let mut all = messages(source, &text, before);
    let mut kept = String::new();
    let asked = all.len();
    let mut last = String::new();
    let mut good = None;
    for attempt in 0..TRIES {
        job.say(if attempt == 0 { "Thinking" } else { "Fixing a mistake" });
        {
            let mut text = lock(&job.text);
            text.clear();
            job.round.store(attempt as u64 + 1, Ordering::Relaxed);
        }
        let answer = write(&mind, &all, attempt > 0, job)?;
        if let Some(r) = lock(&AI).running.as_mut() {
            r.used = Instant::now();
        }
        let (code, note) = split(&answer);
        let Some(code) = code else {
            return match answer.contains("```") {
                // The block never closed: the answer was cut.
                true => Err("The answer was too long for the assistant. Ask for one change at a time.".into()),
                false => Ok(json!({ "note": note })),
            };
        };
        match lang::parse(&code) {
            // The app works, but there is data nobody could fill in. Worth one more try, not a failure.
            Ok(_) if attempt == 0 && forgotten(source, &code).is_some() => {
                let name = forgotten(source, &code).unwrap_or_default();
                good = Some(json!({ "source": code, "note": note, "tries": 1 }));
                all.push(json!({ "role": "assistant", "content": answer }));
                all.push(json!({ "role": "user", "content": format!(
                    "Good, but there is no way to add a record of {name}. Add a line \"table: {name}\" to the screen where it belongs, keep everything else as it is, and send the complete file again, with the sentence about the whole change.") }));
            }
            Ok(_) => return Ok(json!({ "source": code, "note": note, "tries": attempt + 1 })),
            Err(_) if good.is_some() => break,
            Err(e) => {
                last = format!("Line {}: {}", e.line, e.message);
                let written = code.lines().nth(e.line.saturating_sub(1)).unwrap_or("");
                let line = written.trim();
                // The mistake small models make most: a block written inside another one.
                let word = line.split([' ', ':']).next().unwrap_or("");
                let hint = match written.starts_with(' ') && BLOCKS.contains(&word) {
                    _ if e.message.starts_with("I don't know") && code.lines().any(|l| {
                        let name = e.message.split('"').nth(1).unwrap_or("");
                        name.starts_with("total") || (l.starts_with(' ') && l.trim_start().starts_with(&format!("{name} = ")))
                    }) => " That name isn't known here. For the sum of all records, use no name at all: write it directly on the screen, like: number: \"Total\", sum(item.amount)".to_string(),
                    _ if line.contains("input") => " There is nothing called input to read from. Each input has a state of its own, declared at the top with no indentation, like: state amount = 0. Then the screen has input: amount, and amount is what was typed.".to_string(),
                    true => format!(" A {word} block starts its line with no indentation, after an empty line: it is never inside another block."),
                    false => String::new(),
                };
                kept = code.clone();
                // Only the last mistake goes back, so the conversation always fits.
                all.truncate(asked);
                all.push(json!({ "role": "assistant", "content": answer }));
                all.push(json!({ "role": "user", "content": format!(
                    "Nyx refused that file. Line {}: {}{hint}\n\n  {line}\n\nFix it using only what the guide describes, and send the complete file again.", e.line, e.message) }));
            }
        }
    }
    if let Some(good) = good {
        return Ok(good);
    }
    Ok(json!({ "problem": format!("Almost: Nyx didn't accept one part of the code. {last}"), "source": kept }))
}

/// Starts a request and gives the number to follow it with.
pub fn ask(id: &str, source: String, text: String, before: Vec<(String, String)>) -> Result<u64, String> {
    let m = if id == online::ID { None } else { Some(model(id)?) };
    if let Some(why) = m.and_then(|_| unsupported()) {
        return Err(why);
    }
    if text.trim().is_empty() {
        return Err("Write what you want to change.".into());
    }
    let job = Arc::new(Job::default());
    let mut ai = lock(&AI);
    if ai.jobs.values().any(|j| !j.done.load(Ordering::Relaxed)) {
        return Err("The assistant is still answering.".into());
    }
    ai.jobs.clear();
    ai.next += 1;
    let number = ai.next;
    ai.jobs.insert(number, job.clone());
    drop(ai);
    std::thread::spawn(move || {
        let result = match work(m, &source, &text, &before, &job) {
            Ok(j) => j,
            Err(e) if e == STOPPED => json!({ "stopped": true }),
            Err(e) => json!({ "problem": e }),
        };
        *lock(&job.result) = Some(result);
        job.done.store(true, Ordering::Relaxed);
    });
    Ok(number)
}

/// What was written since the page last looked.
pub fn follow(number: u64, seen: usize, round: u64) -> Result<Json, String> {
    let job = lock(&AI).jobs.get(&number).cloned().ok_or("That request is over.")?;
    let (text, now) = {
        let text = lock(&job.text);
        (text.clone(), job.round.load(Ordering::Relaxed))
    };
    // A new attempt starts the text again.
    let restarted = round != now;
    let mut from = if restarted { 0 } else { seen.min(text.len()) };
    while !text.is_char_boundary(from) {
        from -= 1;
    }
    let done = job.done.load(Ordering::Relaxed);
    let result = if done { lock(&job.result).clone() } else { None };
    Ok(json!({
        "text": &text[from..], "at": text.len(), "round": now, "restarted": restarted,
        "stage": *lock(&job.stage), "done": done, "result": result,
    }))
}

pub fn stop(number: u64) {
    let Some(job) = lock(&AI).jobs.get(&number).cloned() else { return };
    job.stop.store(true, Ordering::Relaxed);
    // While the engine reads a long request it writes nothing, so it can't be told to stop: it is closed.
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(1500));
        if !job.done.load(Ordering::Relaxed) {
            lock(&AI).running = None;
        }
    });
}

/// Loads the model and has it read the guide, so the first request doesn't wait for that.
pub fn warm(id: &str) -> Result<(), String> {
    if id == online::ID {
        return Ok(());
    }
    let m = model(id)?;
    if unsupported().is_some() || !installed(&m.get) || lock(&AI).running.as_ref().is_some_and(|r| r.model == m.id) {
        return Ok(());
    }
    std::thread::spawn(move || {
        let Ok((port, key)) = start(m, &Job::default()) else { return };
        let body = json!({ "messages": messages("", "", &[]), "cache_prompt": true, "max_tokens": 0 });
        let _ = local()
            .post(&format!("http://127.0.0.1:{port}/v1/chat/completions"))
            .header("Authorization", format!("Bearer {key}"))
            .header("Content-Type", "application/json")
            .send(body.to_string());
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guide_teaches_code_nyx_accepts() {
        let blocks: Vec<&str> = GUIDE.split("```nyx\n").skip(1).filter_map(|b| b.split("\n```").next()).collect();
        assert!(blocks.len() >= 5, "the guide lost its examples");
        // The other blocks show one part of a file.
        let whole: Vec<&&str> = blocks.iter().filter(|b| b.starts_with("app ") && b.contains("\nscreen ")).collect();
        assert!(!whole.is_empty());
        for b in whole {
            if let Err(e) = lang::parse(b) {
                panic!("line {}: {}\n{b}", e.line, e.message);
            }
        }
    }

    #[test]
    fn an_answer_is_split_into_code_and_words() {
        let (code, note) = split("```nyx\napp \"A\"\n\nscreen \"Home\"\n  title: \"A\"\n```\n\nAdicionei o campo.");
        assert_eq!(code.as_deref(), Some("app \"A\"\n\nscreen \"Home\"\n  title: \"A\"\n"));
        assert_eq!(note, "Adicionei o campo.");
        // Words before the code count when there are none after.
        let (code, note) = split("Here it is:\n```\napp \"A\"\n```");
        assert_eq!((code.as_deref(), note.as_str()), (Some("app \"A\"\n"), "Here it is:"));
        // Said twice, as small models do: only the first counts.
        let (code, note) = split("```nyx\napp \"A\"\n```\nDone.\n\n```nyx\napp \"B\"\n```\nDone again.");
        assert_eq!((code.as_deref(), note.as_str()), (Some("app \"A\"\n"), "Done."));
        // A block that never closed is not code.
        assert_eq!(split("```nyx\napp \"A\"\nscreen"), (None, String::new()));
        assert_eq!(split("  Use `count(task)`.  "), (None, "Use `count(task)`.".to_string()));
    }

    #[test]
    fn data_without_a_place_to_add_records_is_noticed() {
        let app = |screen: &str| format!("app \"A\"\n\ndata expense\n  category, amount\n\nscreen \"A\"\n  {screen}\n");
        assert_eq!(forgotten("", &app("chart: sum(expense.amount) by category")).as_deref(), Some("expense"));
        assert_eq!(forgotten("", &app("table: expenses")).as_deref(), Some("expense"));
        assert_eq!(forgotten("", &app("table: expense(category)")), None);
        assert_eq!(forgotten("", &app("button: \"New\" do add expense(amount: 1)")), None);
        // What was already that way is the person's choice.
        assert_eq!(forgotten(&app("text: \"x\""), &app("text: \"y\"")), None);
    }

    #[test]
    fn writing_stops_when_the_answer_is_whole() {
        assert!(!complete("```nyx\napp \"A\"\n"));
        assert!(!complete("```nyx\napp \"A\"\n```"));
        assert!(!complete("```nyx\napp \"A\"\n```\n\nI added"));
        assert!(complete("```nyx\napp \"A\"\n```\n\nI added it.\n\nAlso"));
        assert!(complete("```nyx\napp \"A\"\n```\nDone.\n```nyx"));
    }

    #[test]
    fn the_request_carries_the_app_and_a_little_of_the_past() {
        let past: Vec<(String, String)> = (1..=5).map(|n| (format!("ask {n}"), format!("did {n}"))).collect();
        let all = messages("app \"A\"\n", " add a field ", &past);
        assert_eq!(all.len(), 8);
        assert_eq!(all[0]["content"], GUIDE);
        assert_eq!(all[1]["content"], "ask 3");
        assert_eq!(all[7]["content"], "This is the app now:\n```nyx\napp \"A\"\n```\n\nadd a field");
    }

    /// A server that gives a file in pieces, like the ones the models come from.
    fn serve(bytes: Vec<u8>, drops: usize) -> String {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let port = server.server_addr().to_ip().unwrap().port();
        std::thread::spawn(move || {
            let mut left = drops;
            for req in server.incoming_requests() {
                let range = req.headers().iter().find(|h| h.field.equiv("Range")).map(|h| h.value.to_string());
                let Some((from, to)) = range.as_deref().and_then(|r| r.strip_prefix("bytes=")?.split_once('-')) else {
                    let _ = req.respond(tiny_http::Response::empty(400));
                    continue;
                };
                let (from, to): (usize, usize) = (from.parse().unwrap(), to.parse().unwrap());
                if left > 0 {
                    left -= 1;
                    let _ = req.respond(tiny_http::Response::empty(503));
                    continue;
                }
                let _ = req.respond(tiny_http::Response::from_data(bytes[from..=to.min(bytes.len() - 1)].to_vec()).with_status_code(206));
            }
        });
        format!("http://127.0.0.1:{port}/file")
    }

    fn leaked(text: String) -> &'static str {
        Box::leak(text.into_boxed_str())
    }

    #[test]
    fn a_download_is_kept_only_when_it_is_the_file_expected() {
        let dir = std::env::temp_dir().join(format!("nyx-ai-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bytes: Vec<u8> = (0..300_000u32).map(|n| (n % 251) as u8).collect();
        let sha = leaked(hex(&Sha256::digest(&bytes)));
        let (done, stop) = (AtomicU64::new(0), AtomicBool::new(false));

        // Arrives whole, even when the server fails once on the way.
        let get = Download { file: "good.bin", url: "", sha256: sha, size: bytes.len() as u64 };
        let to = dir.join(get.file);
        fetch(&get, &serve(bytes.clone(), 1), &to, &done, &stop).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), bytes);
        assert_eq!(done.load(Ordering::Relaxed), bytes.len() as u64);

        // Continues from the part that was already here.
        let get = Download { file: "half.bin", url: "", sha256: sha, size: bytes.len() as u64 };
        let to = dir.join(get.file);
        std::fs::write(dir.join("half.bin.part"), &bytes[..100_000]).unwrap();
        fetch(&get, &serve(bytes.clone(), 0), &to, &done, &stop).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), bytes);

        // Another file with the same size is refused and not kept.
        let mut other = bytes.clone();
        other[1234] ^= 1;
        let get = Download { file: "bad.bin", url: "", sha256: sha, size: bytes.len() as u64 };
        let to = dir.join(get.file);
        assert!(fetch(&get, &serve(other, 0), &to, &done, &stop).unwrap_err().contains("damaged"));
        assert!(!to.exists() && !dir.join("bad.bin.part").exists());

        // Not over a connection anyone could change on the way.
        assert!(fetch(&get, "http://example.com/file", &to, &done, &stop).unwrap_err().contains("https"));

        // A program that someone changed afterwards is not run, and is removed.
        let get = Download { file: "good.bin", url: "", sha256: sha, size: bytes.len() as u64 };
        let program = dir.join(get.file);
        assert_eq!(untouched(&get, program.clone()).unwrap(), program);
        let mut changed = bytes.clone();
        changed[77] ^= 1;
        std::fs::write(&program, changed).unwrap();
        assert!(untouched(&get, program.clone()).unwrap_err().contains("was changed"));
        assert!(!program.exists());

        // Stopped when asked.
        stop.store(true, Ordering::Relaxed);
        assert_eq!(fetch(&get, &serve(bytes, 0), &to, &done, &stop).unwrap_err(), STOPPED);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
