//! The session.

use apl_e95_editor::Editor;
use apl_e95_run::run;
use apl_e95_state::{Hooks, State};
use apl_e95_svar::Picture;
use apl_e95_wscmd::Wsid;

use crate::command::command;

/// Library 1 in a page: the browser's storage.
#[cfg(target_arch = "wasm32")]
pub type User = apl_e95_storage::Browser;
/// Library 1 at the terminal: the directory `work`.
#[cfg(not(target_arch = "wasm32"))]
pub type User = apl_e95_library::Dir;

/// What the session shows for a line, whether it ended the session,
/// and the graphics a request asked the screen to show.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reply {
    pub lines: Vec<String>,
    pub off: bool,
    pub picture: Option<Picture>,
}

impl Reply {
    /// A reply of `lines` alone.
    #[must_use]
    pub fn text(lines: Vec<String>) -> Reply {
        Reply {
            lines,
            ..Reply::default()
        }
    }
}

/// A session: the active workspace, its name, library 1, and the
/// definition open in the line editor, if one is.
#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    pub st: State,
    pub wsid: Wsid,
    pub user: User,
    pub editor: Option<Editor>,
}

impl Default for Session {
    /// A clear workspace, whose defined functions are called and
    /// stamped by this interpreter's caller and clock.
    fn default() -> Self {
        let st = State {
            hooks: Hooks {
                call: apl_e95_call::call,
                execute: apl_e95_execute::execute,
                clock: apl_e95_clock::stamp,
            },
            ..State::default()
        };
        Session {
            st,
            wsid: Wsid::default(),
            #[cfg(target_arch = "wasm32")]
            user: apl_e95_storage::Browser,
            #[cfg(not(target_arch = "wasm32"))]
            user: apl_e95_library::Dir("work".into()),
            editor: None,
        }
    }
}

impl Session {
    /// Respond to one line typed at the keyboard.
    pub fn respond(&mut self, line: &str) -> Reply {
        if self.editor.is_some() {
            return self.edit(line);
        }
        if let Some(text) = line.trim_start().strip_prefix('∇') {
            return self.open(text);
        }
        if let Some(words) = line.trim_start().strip_prefix(')') {
            return command(self, words);
        }
        let lines = run(line, &mut self.st);
        Reply {
            lines,
            off: false,
            picture: self.st.shared.shown(),
        }
    }

    /// What the keyboard is prompted with: the six-space indent, or
    /// the bracketed number of the line the editor asks for.
    #[must_use]
    pub fn prompt(&self) -> String {
        self.editor
            .as_ref()
            .map_or_else(|| "      ".to_string(), Editor::prompt)
    }
}
