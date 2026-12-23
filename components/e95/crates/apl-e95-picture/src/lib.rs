//! Format by example, `L⍕R` with a character picture `L` (APL2
//! Language Reference, chapter 5, "Format by Example", and Figure 23):
//! numbers laid out in the picture's fields, with the decorations the
//! picture gives them, under the format control `⎕FC`. Reading the
//! picture is `apl-e95-field`'s.

mod field;
mod picture;
mod scaled;

pub use picture::{CLEAR, picture};
