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

/// What the next line is typed after: the indent, or the line
/// editor's line number in brackets.
#[wasm_bindgen]
#[must_use]
pub fn prompt() -> String {
    SESSION.with(|s| s.borrow().prompt())
}

/// What Alt with the key that makes `key` types (`key` shifted when
/// Shift is held): one character, or nothing.
#[wasm_bindgen]
#[must_use]
pub fn alt(key: &str) -> String {
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => apl_e95_keys::glyph(c).unwrap_or_default().to_string(),
        _ => String::new(),
    }
}

/// The whole layout, a key a line: the key's character, a tab, and
/// what Alt with it types.
#[wasm_bindgen]
#[must_use]
pub fn layout() -> String {
    let lines = apl_e95_keys::LAYOUT
        .iter()
        .map(|(k, g)| format!("{k}\t{g}"));
    lines.collect::<Vec<_>>().join("\n")
}
