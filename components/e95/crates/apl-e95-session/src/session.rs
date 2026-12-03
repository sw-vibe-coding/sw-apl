//! The session.

use apl_e95_display::display;
use apl_e95_eval::{evaluate, statements};
use apl_e95_state::State;
use apl_e95_svar::Picture;

use crate::command::command;
use crate::report::report;

/// What the session shows for a line, whether it ended the session,
/// and the graphics a request asked the screen to show.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reply {
    pub lines: Vec<String>,
    pub off: bool,
    pub picture: Option<Picture>,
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
        let lines = self.run(line);
        Reply {
            lines,
            off: false,
            picture: self.st.shared.shown(),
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
