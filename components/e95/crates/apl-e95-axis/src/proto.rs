//! Prototypes: what an overtake or an expand fills with, and what an
//! empty array holds.

use apl_e95_value::{AplResult, Array, Item, Number};

/// The fill of an item: every number made 0 and every character a
/// blank, the structure kept.
#[must_use]
pub fn fill(item: &Item) -> Item {
    match item {
        Item::Num(_) | Item::Cplx(_) => Item::Num(Number::Int(0)),
        Item::Char(_) => Item::Char(' '),
        Item::Nest(a) => Item::Nest(Box::new(Array {
            shape: a.shape.clone(),
            items: a.items.iter().map(fill).collect(),
            proto: a.proto.clone(),
        })),
    }
}

/// `a`'s prototype: the fill of its first item, or an empty array's
/// own, 0 when it has none.
#[must_use]
pub fn prototype(a: &Array) -> Item {
    a.items
        .first()
        .map(fill)
        .or_else(|| a.proto.as_deref().cloned())
        .unwrap_or(Item::Num(Number::Int(0)))
}

/// `items` in `shape`, keeping `proto` as the prototype when there are
/// none.
///
/// # Errors
/// LENGTH ERROR when the items do not fill the shape.
pub fn shaped(shape: Vec<usize>, items: Vec<Item>, proto: &Item) -> AplResult<Array> {
    let mut a = Array::new(shape, items)?;
    if a.items.is_empty() && !matches!(proto, Item::Num(_)) {
        a.proto = Some(Box::new(proto.clone()));
    }
    Ok(a)
}
