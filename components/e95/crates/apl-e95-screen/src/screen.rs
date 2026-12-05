//! The screen's state, and a line entered into the session.

use apl_e95_session::Session;

use crate::COLUMNS;

/// What a line on the screen is, for its color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    In,
    Out,
    Err,
}

/// A row of the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub kind: Kind,
    pub text: String,
}

/// The session on the 3279: what it has shown, the input being typed
/// and where in it the cursor is, and the lines entered before.
pub struct Screen {
    pub(crate) session: Session,
    pub(crate) lines: Vec<Line>,
    pub(crate) input: Vec<char>,
    pub(crate) cursor: usize,
    pub(crate) history: Vec<String>,
    pub(crate) back: usize,
    pub(crate) off: bool,
}

impl Default for Screen {
    fn default() -> Self {
        Self {
            session: Session::default(),
            lines: vec![Line {
                kind: Kind::Out,
                text: "CLEAR WS".to_string(),
            }],
            input: Vec::new(),
            cursor: 0,
            history: Vec::new(),
            back: 0,
            off: false,
        }
    }
}

impl Screen {
    /// Enter the input line: echo it after its prompt, answer it, and
    /// start a new one.
    pub(crate) fn enter(&mut self) {
        let line: String = self.input.drain(..).collect();
        self.cursor = 0;
        self.back = 0;
        self.push(Kind::In, &format!("{}{line}", self.session.prompt()));
        if !line.trim().is_empty() {
            self.history.push(line.clone());
        }
        let reply = self.session.respond(&line);
        for (k, text) in reply.lines.iter().enumerate() {
            let error = k == 0 && is_error(text);
            self.push(if error { Kind::Err } else { Kind::Out }, text);
        }
        self.off |= reply.off;
    }

    /// Show `text`, cut at the screen's width and continued below.
    fn push(&mut self, kind: Kind, text: &str) {
        let chars: Vec<char> = text.chars().collect();
        for row in chars.chunks(COLUMNS) {
            let text = row.iter().collect();
            self.lines.push(Line { kind, text });
        }
        if chars.is_empty() {
            self.lines.push(Line {
                kind,
                text: String::new(),
            });
        }
    }
}

/// A reply's first line is an error's message.
fn is_error(text: &str) -> bool {
    text.ends_with("ERROR") || text.starts_with("SYSTEM LIMIT") || text == "INCORRECT COMMAND"
}
