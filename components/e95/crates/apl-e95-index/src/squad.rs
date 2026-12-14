//! Index: `L⌷R` and `L⌷[X]R`.

use apl_e95_axis::axes;
use apl_e95_items::index;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

/// `l⌷r`, or `l⌷[x]r`: each item of `l` the index list for an axis of
/// `r`, the first axes or those `x` names; the other axes taken whole.
///
/// # Errors
/// RANK ERROR for `l` not a scalar or vector; LENGTH ERROR for more
/// lists than axes, or fewer without an axis; what indexing reports.
pub fn squad(l: &Array, x: Option<&Array>, r: &Array, io: i64) -> AplResult<Array> {
    if l.shape.len() > 1 {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let rank = r.shape.len();
    let which = match x {
        Some(x) => axes(x, rank, io)?,
        None => (0..l.items.len()).collect(),
    };
    if which.len() != l.items.len() || (x.is_none() && which.len() != rank) {
        return Err(AplError::new(if which.len() > rank {
            ErrorKind::Rank
        } else {
            ErrorKind::Length
        }));
    }
    let mut lists = vec![None; rank];
    for (k, item) in which.iter().zip(&l.items) {
        lists[*k] = Some(item.array());
    }
    index(r, &lists, io)
}
