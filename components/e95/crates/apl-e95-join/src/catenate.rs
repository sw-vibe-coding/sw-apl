//! Catenate and laminate along an axis.

use apl_e95_axis::{axis, between, lines, prototype, unlines};
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item};

use crate::ravel::inserted;

/// `l,r`, `l⍪r` or with an axis: joined along the axis, the last one
/// or for `⍪` the first. A fractional axis laminates them, along a
/// new axis there.
///
/// # Errors
/// RANK or LENGTH ERROR when they do not fit together; INDEX ERROR for
/// an axis out of range.
pub fn catenate(l: &Array, x: Option<&Array>, first: bool, r: &Array, io: i64) -> AplResult<Array> {
    let rank = l.shape.len().max(r.shape.len());
    if let Some(p) = x.map(|x| between(x, rank, io)).transpose()?.flatten() {
        let (l, r) = (extended(l, r), extended(r, l));
        return joined(&inserted(&l, p), &inserted(&r, p), p);
    }
    let rank = rank.max(1);
    let k = axis(x, if first { 0 } else { rank - 1 }, rank, io)?;
    joined(&fitted(l, r, k)?, &fitted(r, l, k)?, k)
}

/// A scalar `a` made the shape of `b`, for a laminate.
fn extended(a: &Array, b: &Array) -> Array {
    if a.shape.is_empty() && !b.shape.is_empty() {
        Array {
            shape: b.shape.clone(),
            items: vec![a.items[0].clone(); b.items.len()],
            proto: None,
        }
    } else {
        a.clone()
    }
}

/// `a` made the rank of `b` to join it along axis `k`: a scalar as `b`
/// with one item along `k`; an array of one rank less with a new axis
/// of length 1 at `k`.
///
/// # Errors
/// RANK ERROR when the ranks differ by more.
fn fitted(a: &Array, b: &Array, k: usize) -> AplResult<Array> {
    let rank = a.shape.len().max(b.shape.len()).max(1);
    if a.shape.is_empty() {
        let mut shape = if b.shape.is_empty() {
            vec![1]
        } else {
            b.shape.clone()
        };
        shape[k] = 1;
        let n = shape.iter().product();
        return Array::new(shape, vec![a.items[0].clone(); n]);
    }
    match rank - a.shape.len() {
        0 => Ok(a.clone()),
        1 => Ok(inserted(a, k)),
        _ => Err(AplError::new(ErrorKind::Rank)),
    }
}

/// `l` and `r`, of one rank, joined line by line along axis `k`.
///
/// # Errors
/// LENGTH ERROR when their other axes differ.
fn joined(l: &Array, r: &Array, k: usize) -> AplResult<Array> {
    let others = |a: &Array| [&a.shape[..k], &a.shape[k + 1..]].concat();
    if l.shape.len() != r.shape.len() || others(l) != others(r) {
        return Err(AplError::new(ErrorKind::Length));
    }
    let new: Vec<Vec<Item>> = lines(l, k)
        .into_iter()
        .zip(lines(r, k))
        .map(|(a, b)| [a, b].concat())
        .collect();
    let proto = prototype(if l.items.is_empty() { r } else { l });
    unlines(&l.shape, k, l.shape[k] + r.shape[k], &new, &proto)
}
