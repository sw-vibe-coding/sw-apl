//! (E) '95's take, drop, reverse and rotate, on any array and along
//! any axis an axis argument names, an overtake filled with the
//! prototype (Language Reference, chapter 5).

mod sweep;
mod take;
mod turn;

pub use take::{drop, take};
pub use turn::{reverse, rotate};
