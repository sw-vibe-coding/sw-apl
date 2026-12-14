//! The positions in an array that a selective specification selects,
//! and the new items put there. A position is a path: an item's place
//! in the ravel of the array, then in the ravel of that item, and so
//! on. A selection is made on an array of tags standing for paths.

mod locate;
mod place;

pub use locate::Places;
pub use place::{descend, paired, put};
