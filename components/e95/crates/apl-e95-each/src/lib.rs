//! (E) '95's each, applying any function to every item, and an axis
//! on a dyadic scalar function, which matches the lower-rank argument
//! to the axes named of the other (Language Reference, chapter 5).

mod each;
mod stretch;

pub use each::each;
pub use stretch::stretch;

use apl_e95_value::{AplResult, Array};

/// An operator's operand applied: operand 0 or 1 (an inner product's
/// left or right), to an optional left argument and a right one.
pub type Apply<'a> = dyn FnMut(usize, Option<&Array>, &Array) -> AplResult<Array> + 'a;
