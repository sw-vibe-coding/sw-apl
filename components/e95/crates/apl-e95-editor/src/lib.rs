//! Editor 1, the line editor of (E) '95, as the APL2 Language Reference
//! (1994) chapter 9 describes it. A definition is opened with the del,
//! each line is prompted for by its number in brackets, commands in
//! brackets display, replace, insert and delete lines, and a del
//! closes it. The editor edits text only: the session fixes the
//! function from it, or reports why it cannot.

mod lines;
mod open;
mod take;

use std::collections::BTreeMap;

/// Where a definition stands after a line: still open, closed to be
/// fixed, or abandoned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Open,
    Close,
    Quit,
}

/// A definition being edited: its lines by number (in ten-thousandths,
/// so that `[3.25]` falls between 3 and 4), the line to prompt for
/// next, and when it was last fixed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Editor {
    pub(crate) lines: BTreeMap<u64, String>,
    pub(crate) next: u64,
    pub(crate) stamp: String,
}
