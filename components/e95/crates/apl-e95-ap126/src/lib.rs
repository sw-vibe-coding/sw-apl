//! Auxiliary processor 126, the GDDM processor, as the APL2 System
//! Services Reference (1994) chapter 21 describes it: a program shares
//! a control variable and a data variable with it, assigns a request's
//! characters to the data variable and its code and numbers to the
//! control variable, and reads back the return code vector
//! `hrc rc rs nnp lcd np`. The reason codes are its Figure 76's; the
//! commands, codes ¯1 to ¯10, its Figure 71's.

mod command;
mod request;
mod split;

use apl_e95_gddm::Gddm;
use apl_e95_value::Number;

/// What one request gave: its numeric results and characters, or its
/// return and reason codes.
pub(crate) type Done = Result<(Vec<Number>, String), (i64, i64)>;

/// The processor for one pair of shared variables: GDDM, and the four
/// options of commands ¯2 to ¯7.
#[derive(Clone, Debug, PartialEq)]
pub struct Ap126 {
    pub gddm: Gddm,
    pub(crate) options: [i64; 4],
}

impl Default for Ap126 {
    /// The options as Figure 69 shows them queried: error threshold 8,
    /// protection key 0, translation 1, buffer size 512.
    fn default() -> Self {
        Ap126 {
            gddm: Gddm::default(),
            options: [8, 0, 1, 512],
        }
    }
}
