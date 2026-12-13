//! Enclose, disclose and first.

use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number};

use apl_e95_axis::{fill, prototype};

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
        .map_or_else(|| prototype(a).array(), Item::array)
}

/// `⊃a`: the items laid out along new last axes, each padded with its
/// own fill to the largest item's shape; a scalar item counts as
/// having axes of length one.
///
/// # Errors
/// RANK ERROR when items that are not scalars differ in rank.
pub fn disclose(a: &Array) -> AplResult<Array> {
    let parts: Vec<Array> = a.items.iter().map(Item::array).collect();
    let rank = parts.iter().map(|p| p.shape.len()).max().unwrap_or(0);
    if parts
        .iter()
        .any(|p| !p.shape.is_empty() && p.shape.len() != rank)
    {
        return Err(AplError::new(ErrorKind::Rank));
    }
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
