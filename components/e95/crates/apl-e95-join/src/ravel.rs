//! Ravel with an axis.

use apl_e95_axis::{axes, between};
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

/// `,[x]r`: a fraction puts in a new axis of length 1 there; no axes,
/// a new last axis of length 1; contiguous axes in order, those axes
/// made one; a single whole axis leaves `r` as it is.
///
/// # Errors
/// INDEX ERROR for axes out of range or not contiguous and in order.
pub fn ravel(x: &Array, r: &Array, io: i64) -> AplResult<Array> {
    let rank = r.shape.len();
    if let Some(p) = between(x, rank, io)? {
        return Ok(inserted(r, p));
    }
    if x.items.is_empty() {
        return Ok(inserted(r, rank));
    }
    let ks = axes(x, rank, io)?;
    if ks.windows(2).any(|w| w[1] != w[0] + 1) {
        return Err(AplError::new(ErrorKind::Index));
    }
    let (from, to) = (ks[0], ks[ks.len() - 1]);
    let mut z = r.clone();
    z.shape = [
        &r.shape[..from],
        &[r.shape[from..=to].iter().product()],
        &r.shape[to + 1..],
    ]
    .concat();
    Ok(z)
}

/// `a` with a new axis of length 1 at position `p`.
#[must_use]
pub(crate) fn inserted(a: &Array, p: usize) -> Array {
    let mut z = a.clone();
    z.shape.insert(p, 1);
    z
}
