//! The keys: typing, editing the input line, entering it, and the
//! lines entered before.

use apl_e95_keys::{Key, glyph};

use crate::Screen;

impl Screen {
    /// Take one key.
    pub fn key(&mut self, key: Key) {
        let len = self.input.len();
        match key {
            Key::Char(c) => self.insert(&c.to_string()),
            Key::Alt(c) => self.insert(glyph(c).unwrap_or_default()),
            Key::Enter => self.enter(),
            Key::Backspace if self.cursor > 0 => {
                self.cursor -= 1;
                self.input.remove(self.cursor);
            }
            Key::Delete if self.cursor < len => {
                self.input.remove(self.cursor);
            }
            Key::Left => self.cursor = self.cursor.saturating_sub(1),
            Key::Right => self.cursor = (self.cursor + 1).min(len),
            Key::Home => self.cursor = 0,
            Key::End => self.cursor = len,
            Key::Up => self.recall(self.back + 1),
            Key::Down => self.recall(self.back.saturating_sub(1)),
            Key::Backspace | Key::Delete => {}
        }
    }

    /// Type `text` at the cursor.
    fn insert(&mut self, text: &str) {
        for c in text.chars() {
            self.input.insert(self.cursor, c);
            self.cursor += 1;
        }
    }

    /// Show the line entered `back` lines ago (none for 0), stopping
    /// at the first.
    fn recall(&mut self, back: usize) {
        self.back = back.min(self.history.len());
        self.input = match self.back {
            0 => Vec::new(),
            n => self.history[self.history.len() - n].chars().collect(),
        };
        self.cursor = self.input.len();
    }
}
