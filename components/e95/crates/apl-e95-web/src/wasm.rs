//! What the page calls.

use std::cell::RefCell;

use apl_e95_session::Session;
use wasm_bindgen::prelude::wasm_bindgen;

thread_local! {
    static SESSION: RefCell<Session> = RefCell::new(Session::default());
}

/// What the session shows for `line`, a line to a line.
#[wasm_bindgen]
#[must_use]
pub fn respond(line: &str) -> String {
    SESSION.with(|s| crate::reply(&mut s.borrow_mut(), line))
}
