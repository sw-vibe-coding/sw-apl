//! Shared variables in (E) '95: a variable offered to a processor, and
//! coupled when the processor takes it up. Auxiliary processor 126 is
//! the one processor (E) has; it couples a control variable and a data
//! variable, `CTL` and `DAT` with the same suffix, up to seven pairs
//! (System Services Reference, chapter 21). An offer to any other
//! processor stays an offer, its variable an ordinary one.

mod offer;
mod quad;
mod share;

pub use apl_e95_gddm::{Mark, Picture};
pub use quad::{QUADS, quad};

use std::collections::BTreeMap;

use apl_e95_ap126::Ap126;

/// The workspace's shared variables: each name offered, to which
/// processor and whether it is coupled; and AP 126, which serves every
/// pair.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shared {
    pub(crate) offers: BTreeMap<String, (i64, bool)>,
    pub(crate) ap: Ap126,
}
