//! Alt with a key types the APL character the keymap gives that key.
//! The keymap is the one the other modes' keyboards and the web pages
//! read, `apl-keyboard`'s, compiled in unchanged.

use std::collections::BTreeMap;
use std::sync::LazyLock;

/// The shared keymap: a key's shifted character (an upper-case letter
/// for a letter) to its APL character.
static MAP: LazyLock<BTreeMap<char, String>> = LazyLock::new(|| {
    let text = include_str!("../../../../term/crates/apl-keyboard/keymap.json");
    let map: BTreeMap<String, String> = serde_json::from_str(text).unwrap_or_default();
    map.into_iter()
        .filter_map(|(k, v)| Some((k.chars().next()?, v)))
        .collect()
});

/// The APL character Alt with `key` types, if it has one. A letter
/// types the same either case; a key the map does not name types what
/// its shifted character does, as the APL keyboard pairs them.
#[must_use]
pub fn glyph(key: char) -> Option<&'static str> {
    let key = key.to_ascii_uppercase();
    MAP.get(&key)
        .or_else(|| MAP.get(&shifted(key)))
        .map(String::as_str)
}

/// The keys of the US keyboard that are not letters, and what each
/// gives with Shift, in the same order.
const PLAIN: &str = "1234567890-=[];',./`\\";
const SHIFTED: &str = "!@#$%^&*()_+{}:\"<>?~|";

/// The character the US keyboard gives `key` with Shift, or `key`.
fn shifted(key: char) -> char {
    PLAIN
        .chars()
        .zip(SHIFTED.chars())
        .find(|&(k, _)| k == key)
        .map_or(key, |(_, s)| s)
}
