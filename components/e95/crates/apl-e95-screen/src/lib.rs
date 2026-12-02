//! (E)'s full-screen session as a model: the lines the 3279 shows, each
//! marked input, output or an error's message, and the input line under
//! them with its keys. `sw-apl2 --tui` draws it; nothing here needs a
//! terminal, so all of it is tested.

mod edit;
mod screen;
mod view;

pub use screen::{Kind, Line, Screen};

/// The 3279 Model 3's screen: 32 rows of 80 columns.
pub const ROWS: usize = 32;
/// The 3279 Model 3's screen: 32 rows of 80 columns.
pub const COLUMNS: usize = 80;

/// The six-space indent APL2 takes input at.
pub const INDENT: &str = "      ";
