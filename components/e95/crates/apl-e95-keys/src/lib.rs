//! The keys of (E)'s full-screen session, as a terminal reports them,
//! and the APL character each key types with Alt.

mod alt;
mod layout;

pub use alt::glyph;
pub use layout::LAYOUT;

/// A key, as the screen needs it: a character typed, a character with
/// Alt, or one of the editing keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Alt(char),
    Enter,
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    Up,
    Down,
}
