//! Shape, reshape, ravel and catenate.

use apl_e95_axis::{prototype, shaped};
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number};

/// `⍴a`.
#[must_use]
pub fn shape(a: &Array) -> Array {
    Array::vector(
        a.shape
            .iter()
            .map(|&n| Item::Num(i64::try_from(n).map_or(Number::Float(f64::MAX), Number::Int)))
            .collect(),
    )
}

/// `l⍴r`: `r`'s items, cycled, in shape `l`.
///
/// # Errors
/// RANK ERROR unless `l` is a scalar or vector; DOMAIN ERROR unless
/// its items are non-negative integers.
pub fn reshape(l: &Array, r: &Array) -> AplResult<Array> {
    if l.shape.len() > 1 {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let shape = dimensions(l)?;
    let count = shape.iter().product::<usize>();
    let proto = prototype(r);
    let items = (0..count)
        .map(|k| {
            r.items
                .get(k % r.items.len().max(1))
                .cloned()
                .unwrap_or_else(|| proto.clone())
        })
        .collect();
    shaped(shape, items, &proto)
}

/// `,a`: the items as a vector.
#[must_use]
pub fn ravel(a: &Array) -> Array {
    Array::vector(a.items.clone())
}

/// A reshape's left argument as lengths.
fn dimensions(l: &Array) -> AplResult<Vec<usize>> {
    l.items
        .iter()
        .map(|i| match i {
            Item::Num(Number::Int(n)) => {
                usize::try_from(*n).map_err(|_| AplError::new(ErrorKind::Domain))
            }
            _ => Err(AplError::new(ErrorKind::Domain)),
        })
        .collect()
}
