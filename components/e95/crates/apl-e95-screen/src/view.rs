//! What the screen shows: its rows, and the input line under them.

use crate::{Line, ROWS, Screen};

impl Screen {
    /// The rows above the input line: the last 31 lines shown.
    #[must_use]
    pub fn rows(&self) -> &[Line] {
        &self.lines[self.lines.len().saturating_sub(ROWS - 1)..]
    }

    /// The input line, after its prompt: the indent, or the line
    /// editor's line number.
    #[must_use]
    pub fn input(&self) -> String {
        let prompt = self.session.prompt();
        prompt.chars().chain(self.input.iter().copied()).collect()
    }

    /// The cursor's column in the input line.
    #[must_use]
    pub fn cursor(&self) -> usize {
        self.session.prompt().chars().count() + self.cursor
    }

    /// `)OFF` has ended the session.
    #[must_use]
    pub fn off(&self) -> bool {
        self.off
    }
}
