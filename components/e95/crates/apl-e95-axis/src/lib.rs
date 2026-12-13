//! What (E) '95's structural functions share: an array seen as the
//! lines along one of its axes, the axes an axis argument names, and
//! the prototype that fills an overtake, an expand or an empty array
//! (Language Reference, chapter 5, "Axis" and "Fill Item").

mod frame;
mod proto;
mod which;

pub use frame::{Liner, lines, relined, split, unlines};
pub use proto::{fill, prototype, shaped};
pub use which::{axes, axis, between, integers};
