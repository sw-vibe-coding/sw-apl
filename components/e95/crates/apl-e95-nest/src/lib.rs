//! (E) '95's functions on structure: enclose, disclose and first;
//! depth and match; and the scalar functions reaching into nested
//! items, pairing them by structure with scalar extension at each
//! level (docs/mode-e.md, "Values"; Language Reference, chapter 5).

mod depth;
mod enclose;
mod pervade;

pub use apl_e95_axis::fill;
pub use depth::{depth, matches};
pub use enclose::{disclose, enclose, first};
pub use pervade::{dyadic, monadic};
