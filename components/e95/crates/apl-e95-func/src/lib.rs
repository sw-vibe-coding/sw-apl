//! What a function is in (E) '95: a primitive, a system function, a
//! defined function, or one an operator derives from its operands,
//! the operator a primitive or a defined one. Below the state, so that
//! a defined operator's function operands can be local names.

mod func;

pub use func::{Func, Operand, Operands, listed};
