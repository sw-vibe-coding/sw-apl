//! (E) '95's lexer: a line of APL2 to tokens, each with the column
//! it began at, for the caret. Names may hold lower-case letters,
//! digits, `¯` and `_` after the first character; a comment runs from
//! `⍝` to the end of the line; `⋄` separates statements
//! (docs/mode-e.md, "Names and characters", "Syntax").

mod scan;
mod token;
mod words;

pub use scan::lex;
pub use token::{FUNCTIONS, Kind, OPERATORS, Tok};
