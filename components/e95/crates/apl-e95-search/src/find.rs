//! Without and find.

use apl_e95_axis::{prototype, shaped};
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number};

use crate::index::same;

/// `l~r`: the items of `l` that are not items of `r`, as a vector.
///
/// # Errors
/// RANK ERROR for `l` of rank above 1.
pub fn without(l: &Array, r: &Array, ct: f64) -> AplResult<Array> {
    if l.shape.len() > 1 {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let items: Vec<Item> = l
        .items
        .iter()
        .filter(|x| !r.items.iter().any(|y| same(x, y, ct)))
        .cloned()
        .collect();
    shaped(vec![items.len()], items, &prototype(l))
}

/// `l⍷r`: 1 where `l` is found in `r` beginning there, its items
/// matching `r`'s; `l` of lower rank has leading axes of length 1, and
/// of higher rank is found nowhere.
///
/// # Errors
/// None arise.
pub fn find(l: &Array, r: &Array, ct: f64) -> AplResult<Array> {
    let rank = r.shape.len();
    let at = |a: &Array| -> Option<Vec<usize>> {
        let lead = rank.checked_sub(a.shape.len())?;
        Some([vec![1; lead], a.shape.clone()].concat())
    };
    let items = (0..r.items.len())
        .map(|z| {
            let found = at(l).is_some_and(|shape| begins(&shape, l, r, z, ct));
            Item::Num(Number::Int(i64::from(found)))
        })
        .collect();
    Array::new(r.shape.clone(), items)
}

/// Whether `l`, seen in `shape`, is in `r` beginning at its item `z`.
fn begins(shape: &[usize], l: &Array, r: &Array, z: usize, ct: f64) -> bool {
    let start = digits(z, &r.shape);
    if start
        .iter()
        .zip(shape)
        .zip(&r.shape)
        .any(|((s, n), m)| s + n > *m)
    {
        return false;
    }
    l.items.iter().enumerate().all(|(k, x)| {
        let off = digits(k, shape)
            .iter()
            .zip(&start)
            .zip(&r.shape)
            .fold(0, |o, ((d, s), m)| o * m + d + s);
        same(x, &r.items[off], ct)
    })
}

/// The index of item `z` of an array of shape `shape`, one per axis.
fn digits(mut z: usize, shape: &[usize]) -> Vec<usize> {
    let mut at = vec![0; shape.len()];
    for (k, &n) in shape.iter().enumerate().rev() {
        at[k] = z % n.max(1);
        z /= n.max(1);
    }
    at
}
