//! (E) '95's catenate and laminate along any axis, and ravel with an
//! axis, on any array (Language Reference, chapter 5).

mod catenate;
mod ravel;

pub use catenate::catenate;
pub use ravel::ravel;
