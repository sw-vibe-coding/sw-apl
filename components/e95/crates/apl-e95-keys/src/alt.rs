//! Alt with a key types the APL character (E)'s layout gives the
//! character the key makes: the 2741 typeball's with Alt alone, the
//! second layer with Alt and Shift.

use crate::layout::LAYOUT;

/// The APL character Alt with `key` types, `key` being the character
/// the key makes (shifted, with Shift). A capital letter with no
/// character of its own types its small letter's.
#[must_use]
pub fn glyph(key: char) -> Option<&'static str> {
    let find = |k: char| LAYOUT.iter().find(|&&(c, _)| c == k).map(|&(_, g)| g);
    find(key).or_else(|| find(key.to_ascii_lowercase()))
}
