//! Enclose, disclose and first.

use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number};

use crate::depth::fill;

/// `⊂a`: a scalar holding `a`; a simple scalar is itself.
#[must_use]
pub fn enclose(a: &Array) -> Array {
    Array::scalar(Item::of(a.clone()))
}

/// `↑a`: the first item, as an array; an empty array's prototype.
#[must_use]
pub fn first(a: &Array) -> Array {
    a.items
        .first()
        .map_or_else(|| Array::number(Number::Int(0)), Item::array)
}

/// `⊃a`: the items laid out along new last axes, each padded with its
/// own fill to the largest item's shape; an item of lower rank counts
/// as having leading axes of length one.
///
/// # Errors
/// None yet; DOMAIN ERROR is kept for what APL2 refuses.
pub fn disclose(a: &Array) -> AplResult<Array> {
    let parts: Vec<Array> = a.items.iter().map(Item::array).collect();
    let rank = parts.iter().map(|p| p.shape.len()).max().unwrap_or(0);
    let shaped = |p: &Array| [vec![1; rank - p.shape.len()], p.shape.clone()].concat();
    let inner: Vec<usize> = (0..rank)
        .map(|k| parts.iter().map(|p| shaped(p)[k]).max().unwrap_or(0))
        .collect();
    let mut items = Vec::new();
    for p in &parts {
        let padding = p.items.first().map_or(Item::Num(Number::Int(0)), fill);
        let own = shaped(p);
        for at in 0..inner.iter().product() {
            items.push(
                position(at, &inner, &own).map_or_else(|| padding.clone(), |k| p.items[k].clone()),
            );
        }
    }
    Array::new([a.shape.clone(), inner].concat(), items)
        .map_err(|_| AplError::new(ErrorKind::Domain))
}

/// Where the cell `at` of `outer` falls in an array of shape `own`,
/// if it falls inside it.
fn position(mut at: usize, outer: &[usize], own: &[usize]) -> Option<usize> {
    let mut index = 0;
    let mut stride = 1;
    for (&n, &m) in outer.iter().zip(own).rev() {
        let k = at % n;
        at /= n;
        if k >= m {
            return None;
        }
        index += k * stride;
        stride *= m;
    }
    Some(index)
}
