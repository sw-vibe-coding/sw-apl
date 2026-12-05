//! Opening a definition, and what it holds.

use crate::lines::{ONE, number};
use crate::{Editor, Step};

impl Editor {
    /// A definition headed `header`, or, if `existing` holds a
    /// function's header and lines, that function, fixed at `stamp`.
    #[must_use]
    pub fn new(header: &str, existing: &[String], stamp: &str) -> Editor {
        let text: Vec<String> = if existing.is_empty() {
            vec![header.trim().to_string()]
        } else {
            existing.to_vec()
        };
        let lines = (0u64..).map(|k| k * ONE).zip(text).collect();
        let mut editor = Editor {
            lines,
            next: 0,
            stamp: stamp.to_string(),
        };
        editor.next = editor.last() + ONE;
        editor
    }

    /// What follows the opening del: a header or a name, then perhaps
    /// a command in brackets, then perhaps the closing del. The editor,
    /// what the command showed and whether it closed; `None` without a
    /// header.
    #[must_use]
    pub fn open(
        text: &str,
        existing: &[String],
        stamp: &str,
    ) -> Option<(Editor, Vec<String>, Step)> {
        let (header, command) = text
            .split_once('[')
            .map_or((text, None), |(h, c)| (h, Some(c)));
        let header = header.trim().trim_end_matches('∇').trim_end();
        if header.is_empty() {
            return None;
        }
        let mut editor = Editor::new(header, existing, stamp);
        let (shown, step) = match command {
            Some(command) => editor.take(&format!("[{command}")),
            None if text.trim_end().ends_with('∇') => (Vec::new(), Step::Close),
            None => (Vec::new(), Step::Open),
        };
        Some((editor, shown, step))
    }

    /// The header and the lines, in order.
    #[must_use]
    pub fn text(&self) -> Vec<String> {
        self.lines.values().cloned().collect()
    }

    /// The prompt for the next line: its number in brackets, in six
    /// columns.
    #[must_use]
    pub fn prompt(&self) -> String {
        format!("{:<6}", format!("[{}]", number(self.next)))
    }
}
