//! (E) '95's reduction, scan and n-wise reduction, and the outer and
//! inner products, with any functions on any arrays. A reduction
//! goes from the right, each step's result the next one's right
//! argument, and the result is enclosed; an empty one is the
//! function's identity in its argument's prototype (Language
//! Reference, chapter 5).

mod fold;
mod product;
mod window;

pub use fold::{reduce, scan};
pub use product::{inner, outer};
pub use window::{along, identity, windows};
