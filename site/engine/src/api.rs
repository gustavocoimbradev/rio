//! A page can't answer other programs or work while it is away, so nothing starts here.

use crate::session::Session;
use std::sync::Arc;

pub struct Services {
    pub problem: Option<String>,
}

pub fn start(s: &Arc<Session>) {
    s.begin();
}
