//! (E) '95's functions that look for items: index of, membership,
//! without and find, comparing items by match, and grade with a
//! collating sequence (Language Reference, chapter 5).

mod find;
mod grade;
mod index;

pub use find::{find, without};
pub use grade::grade;
pub use index::{index_of, member};
