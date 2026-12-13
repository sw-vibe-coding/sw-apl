//! (E) '95's replicate, expand and transpose, on any array, the
//! positions an expand or a negative count inserts filled with the
//! prototype (Language Reference, chapter 5).

mod expand;
mod replicate;
mod transpose;

pub use expand::expand;
pub use replicate::replicate;
pub use transpose::transpose;
