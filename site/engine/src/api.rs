//! A page can't answer other programs or work while it is away, so nothing starts here.

use crate::session::{lock, Session};
use std::sync::{Arc, Mutex};

pub struct Services {
    pub problem: Option<String>,
}

/// When each `every` ran last, in seconds of the clock.
static LAST: Mutex<Vec<i64>> = Mutex::new(Vec::new());

/// The page calls this from time to time, and what is due runs.
pub fn tick(s: &Session) {
    let now = chrono::Utc::now().timestamp();
    if now % 30 == 0 {
        s.look();
    }
    if !s.ready() {
        return;
    }
    s.begin();
    let mut last = lock(&LAST);
    last.resize(s.app.timers.len(), now);
    for (i, t) in s.app.timers.iter().enumerate() {
        if now - last[i] >= t.seconds as i64 {
            last[i] = now;
            s.act(|run| {
                run.free = true;
                run.act(&run.app.timers[i].body);
            });
        }
    }
}

pub fn start(s: &Arc<Session>) {
    s.begin();
}
