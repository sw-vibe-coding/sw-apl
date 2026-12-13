//! Pick.

use apl_e95_axis::integers;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item};

/// `l⊃r`: each item of `l` picks an item one level deeper, a scalar
/// from a vector, a vector of one index for each axis from any array.
/// An empty `l` picks `r` itself.
///
/// # Errors
/// RANK ERROR for `l` of rank above 1 or an index not one for each
/// axis; INDEX ERROR for an index outside its axis; DOMAIN ERROR for
/// one not a whole number.
pub fn pick(l: &Array, r: &Array, io: i64) -> AplResult<Array> {
    if l.shape.len() > 1 {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let mut a = r.clone();
    for path in &l.items {
        a = picked(&path.array(), &a, io)?.array();
    }
    Ok(a)
}

/// The item of `a` at the index `at`.
///
/// # Errors
/// As for pick.
fn picked(at: &Array, a: &Array, io: i64) -> AplResult<Item> {
    let index = integers(at)?;
    if at.shape.len() > 1
        || index.len() != a.shape.len()
        || (at.shape.is_empty() && a.shape.len() != 1)
    {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let mut offset = 0;
    for (&k, &n) in index.iter().zip(&a.shape) {
        let k = usize::try_from(k - io)
            .ok()
            .filter(|&k| k < n)
            .ok_or_else(|| AplError::new(ErrorKind::Index))?;
        offset = offset * n + k;
    }
    Ok(a.items[offset].clone())
}
