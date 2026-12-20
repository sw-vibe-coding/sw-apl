//! (E) '95's workspace state: its variables, its defined functions and
//! the system variables the language reads, with a clear workspace's
//! values (docs/mode-e.md, "System functions and variables").

mod defined;
mod state;
mod sys;

pub use defined::{Caller, Executor, Hooks};
pub use state::State;
