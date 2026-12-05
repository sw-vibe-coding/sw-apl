//! (E) '95's system functions on names and definitions, as the APL2
//! Language Reference (1994) chapter 6 describes them: `⎕FX` fixes a
//! function from its lines, `⎕CR` gives them back, `⎕NC` says what a
//! name is, and `⎕EX` expunges it.

mod class;
mod fix;
mod text;

pub use fix::{fix, quad};

/// The system functions this crate answers, by name without the quad.
pub const FNQUADS: [&str; 4] = ["FX", "CR", "NC", "EX"];
