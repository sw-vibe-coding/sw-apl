//! The pieces (E) '95's display is laid out with: an item as text,
//! a simple vector's line, a column made one width, and the blank
//! lines between planes (`apl-e95-display` lays them out).

mod cell;
mod column;
mod jcol;

pub use cell::{cell, line};
pub use column::{align, gaps, widest};
