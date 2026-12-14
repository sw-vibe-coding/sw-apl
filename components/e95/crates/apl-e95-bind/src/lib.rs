//! How (E) '95 binds a statement. Its cells are pushed from the right,
//! and after each push the stack is reduced by APL2's rules, strongest
//! first (Language Reference, chapter 3): brackets to what is on their
//! left; a dyadic operator to its right operand; arrays side by side
//! into a vector; operators to their left operands; then functions to
//! their arguments, a function taking a left argument whenever there is
//! an array to its left (docs/mode-e.md, "Syntax").

mod arrays;
mod calls;
mod operators;

pub use apl_e95_cell::{Cell, Op};
pub use calls::settle;
