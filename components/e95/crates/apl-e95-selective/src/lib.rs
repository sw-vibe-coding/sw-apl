//! Selective specification, as the APL2 Language Reference (1994)
//! gives it in chapter 3: an expression on the left of the arrow
//! selects positions in the array its rightmost name names, and the
//! items on the right replace what is there. `V[I]←N` is the same, a
//! bracket the selection.

mod assign;
mod side;
mod target;

pub use assign::Eval;
pub use side::specify;
