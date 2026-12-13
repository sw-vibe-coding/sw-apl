//! The operators' work the shared primitives already do: a scalar
//! primitive reduced, scanned, or in an outer or inner product, on
//! simple arrays of numbers or of characters. Anything else is (E)'s
//! own (apl-e95-fold).

mod shared;

pub use shared::{folded, product, scalar};
