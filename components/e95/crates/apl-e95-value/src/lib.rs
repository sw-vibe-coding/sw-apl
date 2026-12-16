//! (E) '95's value: APL2's array. Its items are numbers, characters
//! or arrays, so an array may be nested and may mix numbers with
//! characters (docs/mode-e.md, "Values"). A simple array crosses to
//! the shared flat array and back, so the shared primitives serve it
//! unchanged.

mod array;
mod bridge;
mod item;

pub use apl_e95_complex::Complex;
pub use apl_value::{AplError, AplResult, ErrorKind, Number};
pub use array::Array;
pub use bridge::{chars, flat, from_flat, numbers};
pub use item::Item;
