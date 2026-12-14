//! The cells of a statement (E) '95 is binding, and the stack they
//! are pushed onto from the right (`apl-e95-bind` has the rules).

mod cell;
mod stack;

pub use cell::{Cell, Op};
pub use stack::{operand, splice, strand, top};
