//! (E) '95's functions applied: a primitive, or a function an
//! operator derives. On simple arrays of numbers or of characters the
//! shared primitives do the work, unchanged, across the bridge; what
//! APL2 does on nested and mixed arrays is (E)'s own and comes in its
//! steps (docs/mode-e.md, "Primitive functions and operators").

mod derived;
mod func;
mod prim;

pub use func::{Func, Operand, direct, dyad, monad};
pub use prim::{index, simple};
