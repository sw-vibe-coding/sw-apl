//! A line in immediate execution: each statement's value shown, left
//! to right, up to the first error, whose report names the function
//! and line it was in when it was in one (docs/mode-e.md).

mod line;
mod report;

pub use line::run;
pub use report::report;
