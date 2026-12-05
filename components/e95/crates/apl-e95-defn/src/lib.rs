//! A defined function in (E) '95, as the APL2 Language Reference (1994)
//! chapter 7 describes it: a header naming the function, its result,
//! its arguments and its local names; then the lines of its body, each
//! of which may begin with a label. Defined operators are not here yet.

mod defn;
mod header;
mod label;

pub use defn::Defn;
pub use header::Header;
pub use label::{is_name, label};
