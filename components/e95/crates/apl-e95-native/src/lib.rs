//! The functions (E) '95 does itself. Enclose, disclose, first, depth
//! and match are APL2's and always here. Any other function on a
//! simple array of one kind goes to the shared primitives; on a
//! nested or mixed array, the scalar functions and the structural
//! ones that see only items are done here, and what is not yet is a
//! DOMAIN ERROR.

mod element;
mod route;
mod structure;

pub use route::{dyad, monad};
