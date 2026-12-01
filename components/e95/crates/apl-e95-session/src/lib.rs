//! (E) '95's session: a line in, and what APL2 shows back -- the
//! values of its statements, an error's report, or a system command's
//! answer (docs/mode-e.md).

mod command;
mod report;
mod session;

pub use session::{Reply, Session};
