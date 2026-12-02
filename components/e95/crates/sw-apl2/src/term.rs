//! The terminal's keys as the screen takes them, and its colors for
//! the screen's lines: the 3279's, as the page shows them.

use apl_e95_keys::Key;
use apl_e95_screen::Kind;
use crossterm::event::KeyCode;
use crossterm::style::Color;

/// The screen's key for a terminal's, Alt or not.
pub fn key(code: KeyCode, alt: bool) -> Option<Key> {
    Some(match code {
        KeyCode::Char(c) if alt => Key::Alt(c),
        KeyCode::Char(c) => Key::Char(c),
        KeyCode::Enter => Key::Enter,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Delete => Key::Delete,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        _ => return None,
    })
}

/// A line's color: input turquoise, output green, an error's message
/// red.
pub fn color(kind: Kind) -> Color {
    match kind {
        Kind::In => Color::Cyan,
        Kind::Out => Color::Green,
        Kind::Err => Color::Red,
    }
}
