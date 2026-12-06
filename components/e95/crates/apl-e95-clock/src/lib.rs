//! The time a definition is stamped with when it is fixed, as APL2's
//! line editor shows it after the closing del of a display:
//! `1993-03-27 7.47.10 (GMT-4)`. Ours is Greenwich time, `(GMT)`.

mod civil;
mod now;

pub use civil::{stamp, stamp_at};
