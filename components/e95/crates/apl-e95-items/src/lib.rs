//! (E) '95's structural functions on any array, whose items may be
//! numbers, characters or arrays alike: shape, reshape, ravel,
//! catenate and indexing. A simple array of one kind goes to the
//! shared primitives instead; these serve the rest.

mod index;
mod join;
mod shape;

pub use index::index;
pub use join::catenate;
pub use shape::{ravel, reshape, shape};
