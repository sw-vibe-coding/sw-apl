//! Depth and match.

use apl_e95_value::{Array, Item, Number};

/// `≡a`: 0 for a simple scalar, else one more than its deepest item.
#[must_use]
pub fn depth(a: &Array) -> usize {
    if a.shape.is_empty() && a.items.first().is_some_and(Item::simple) {
        return 0;
    }
    1 + a
        .items
        .iter()
        .map(|i| match i {
            Item::Nest(b) => depth(b),
            _ => 0,
        })
        .max()
        .unwrap_or(0)
}

/// `a≡b`: the same shape, and every item the same, numbers within the
/// comparison tolerance `ct`.
#[must_use]
pub fn matches(a: &Array, b: &Array, ct: f64) -> bool {
    a.shape == b.shape
        && a.items.len() == b.items.len()
        && a.items.iter().zip(&b.items).all(|(x, y)| same(x, y, ct))
}

/// Whether two items are the same.
fn same(x: &Item, y: &Item, ct: f64) -> bool {
    match (x, y) {
        (Item::Num(m), Item::Num(n)) => m.tolerant_eq(*n, ct),
        (Item::Char(c), Item::Char(d)) => c == d,
        (Item::Nest(a), Item::Nest(b)) => matches(a, b, ct),
        _ => false,
    }
}

/// The fill of an item: every number made 0 and every character a
/// blank, the structure kept.
#[must_use]
pub fn fill(item: &Item) -> Item {
    match item {
        Item::Num(_) => Item::Num(Number::Int(0)),
        Item::Char(_) => Item::Char(' '),
        Item::Nest(a) => Item::Nest(Box::new(Array {
            shape: a.shape.clone(),
            items: a.items.iter().map(fill).collect(),
        })),
    }
}
