//! Index of and membership.

use apl_e95_nest::matches;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number};

/// `l⍳r`: for each item of `r`, where it first is in the vector `l`,
/// or one past `l`'s end.
///
/// # Errors
/// RANK ERROR unless `l` is a vector.
pub fn index_of(l: &Array, r: &Array, ct: f64, io: i64) -> AplResult<Array> {
    if l.shape.len() != 1 {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let items = r
        .items
        .iter()
        .map(|y| {
            let at = l
                .items
                .iter()
                .position(|x| same(x, y, ct))
                .unwrap_or(l.items.len());
            Item::Num(Number::Int(i64::try_from(at).unwrap_or(i64::MAX) + io))
        })
        .collect();
    Array::new(r.shape.clone(), items)
}

/// `l∊r`: for each item of `l`, whether it is an item of `r`.
///
/// # Errors
/// None arise.
pub fn member(l: &Array, r: &Array, ct: f64) -> AplResult<Array> {
    let items = l
        .items
        .iter()
        .map(|x| {
            Item::Num(Number::Int(i64::from(
                r.items.iter().any(|y| same(x, y, ct)),
            )))
        })
        .collect();
    Array::new(l.shape.clone(), items)
}

/// Whether two items match.
#[must_use]
pub(crate) fn same(x: &Item, y: &Item, ct: f64) -> bool {
    matches(&x.array(), &y.array(), ct)
}
