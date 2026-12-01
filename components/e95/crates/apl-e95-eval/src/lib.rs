//! (E) '95's statements: a line lexed, split at its diamonds, and each
//! statement evaluated by pushing its cells from the right and binding
//! them as APL2 does (`apl-e95-bind`).

mod bracket;
mod push;
mod statement;

pub use statement::{evaluate, statements};
