//! A defined function called, as the APL2 Language Reference (1994)
//! chapter 7 describes it. The names its header gives, and its labels,
//! are local: their global meanings are put aside for the call and
//! given back after it, so a function it calls sees its locals
//! (dynamic scope). Its lines run from the first; a branch goes to the
//! line it names, and a line outside the function ends it. Its result
//! is the last value its result name was given.

mod body;
mod branch;
mod frame;

pub use branch::{Done, branch, statement};
pub use frame::call;

/// How deep calls may go before WS FULL.
pub const DEPTH: usize = 100;
