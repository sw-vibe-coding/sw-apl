//! (E) '95's session: a line in, and what APL2 shows back -- the
//! values of its statements, an error's report, a system command's
//! answer, or, while a definition is open, the line editor's
//! (docs/mode-e.md).

mod command;
mod define;
mod session;

pub use session::{Reply, Session};
