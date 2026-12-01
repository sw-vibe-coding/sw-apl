//! The session.

use apl_e95_display::display;
use apl_e95_eval::{evaluate, statements};
use apl_e95_state::State;

use crate::command::command;
use crate::report::report;

/// What the session shows for a line, and whether it ended the session.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reply {
    pub lines: Vec<String>,
    pub off: bool,
}

/// A session: the active workspace and its name.
#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    pub st: State,
    pub wsid: String,
}

impl Default for Session {
    fn default() -> Self {
        Session {
            st: State::default(),
            wsid: "CLEAR WS".to_string(),
        }
    }
}

impl Session {
    /// Respond to one line typed at the keyboard.
    pub fn respond(&mut self, line: &str) -> Reply {
        if let Some(words) = line.trim_start().strip_prefix(')') {
            return command(self, words);
        }
        Reply {
            lines: self.run(line),
            off: false,
        }
    }

    /// Run the line's statements left to right: what each shows, up to
    /// the first error's report.
    fn run(&mut self, line: &str) -> Vec<String> {
        let mut lines = Vec::new();
        let list = match statements(line) {
            Ok(list) => list,
            Err(e) => return report(&e, line),
        };
        for toks in list {
            let result = evaluate(&toks, &mut self.st);
            self.show(&mut lines);
            match result {
                Ok(Some((a, false))) => lines.extend(display(&a, self.st.pp)),
                Ok(_) => {}
                Err(e) => return [lines, report(&e, line)].concat(),
            }
        }
        lines
    }

    /// What `⎕←` showed, displayed.
    fn show(&mut self, lines: &mut Vec<String>) {
        for a in std::mem::take(&mut self.st.shown) {
            lines.extend(display(&a, self.st.pp));
        }
    }
}
