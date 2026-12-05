//! The line editor in the session: a definition opened with the del,
//! its lines taken, and the function fixed when it is closed.

use apl_e95_defn::Header;
use apl_e95_editor::{Editor, Step};
use apl_e95_fns::fix;

use crate::session::{Reply, Session};

impl Session {
    /// `∇` and `text`: open the definition it names, or DEFN ERROR.
    pub(crate) fn open(&mut self, text: &str) -> Reply {
        let Some((existing, stamp)) = self.existing(text) else {
            return Reply::text(vec!["DEFN ERROR".to_string()]);
        };
        match Editor::open(text, &existing, &stamp) {
            Some((editor, shown, step)) => self.step(editor, shown, step),
            None => Reply::text(vec!["DEFN ERROR".to_string()]),
        }
    }

    /// A line typed while the definition is open.
    pub(crate) fn edit(&mut self, line: &str) -> Reply {
        let Some(mut editor) = self.editor.take() else {
            return Reply::default();
        };
        let (shown, step) = editor.take(line);
        self.step(editor, shown, step)
    }

    /// The definition after a step: kept open, abandoned, or fixed --
    /// and, if it cannot be, DEFN ERROR with the definition still open.
    fn step(&mut self, editor: Editor, mut shown: Vec<String>, step: Step) -> Reply {
        match step {
            Step::Open => self.editor = Some(editor),
            Step::Quit => {}
            Step::Close => {
                if fix(&editor.text(), &mut self.st).is_err() {
                    shown.push("DEFN ERROR".to_string());
                    self.editor = Some(editor);
                }
            }
        }
        Reply::text(shown)
    }

    /// The function the header in `text` names: its lines and stamp,
    /// or none for a new one; `None` when it cannot be opened -- the
    /// name is a variable's, or a whole header names a function that
    /// is already defined.
    fn existing(&self, text: &str) -> Option<(Vec<String>, String)> {
        let head = text
            .split('[')
            .next()?
            .trim()
            .trim_end_matches('∇')
            .trim_end();
        let header = Header::parse(head)?;
        let bare = header.text() == header.name;
        if self.st.vars.contains_key(&header.name) {
            return None;
        }
        match self.st.fns.get(&header.name) {
            Some(d) if bare => Some((d.cr(), d.stamp.clone())),
            Some(_) => None,
            None => Some((Vec::new(), String::new())),
        }
    }
}
