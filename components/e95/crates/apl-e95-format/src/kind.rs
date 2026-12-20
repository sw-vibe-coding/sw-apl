//! What kind of array is formatted.

use apl_e95_value::{Array, Item};

/// Whether `a` is simple: no item is itself an array.
pub(crate) fn simple(a: &Array) -> bool {
    !a.items.iter().any(|i| matches!(i, Item::Nest(_)))
}

/// Whether `a` and every item in it at any depth is a scalar or a
/// vector, so that its display is one line.
pub(crate) fn low(a: &Array) -> bool {
    a.shape.len() <= 1
        && a.items.iter().all(|i| match i {
            Item::Nest(inner) => low(inner),
            _ => true,
        })
}
