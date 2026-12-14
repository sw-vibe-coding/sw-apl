//! Enlist.

use apl_e95_value::{Array, Item};

/// `∊r`: every simple scalar in `r`, at any depth, in order, as a
/// vector. An empty one keeps the prototype's kind.
#[must_use]
pub fn enlist(r: &Array) -> Array {
    let mut items = Vec::new();
    gather(r, &mut items);
    let proto = r
        .proto
        .clone()
        .or_else(|| r.items.first().cloned().map(Box::new));
    let mut z = Array::vector(items);
    if z.items.is_empty() {
        z.proto = proto.map(|p| Box::new(leaf(&p)));
    }
    z
}

/// The simple scalars of `a` pushed onto `out`.
fn gather(a: &Array, out: &mut Vec<Item>) {
    for item in &a.items {
        match item {
            Item::Nest(b) => gather(b, out),
            simple => out.push(simple.clone()),
        }
    }
}

/// The first simple scalar of a prototype, its kind.
fn leaf(item: &Item) -> Item {
    match item {
        Item::Nest(b) => b
            .items
            .first()
            .or(b.proto.as_deref())
            .map_or(Item::Num(apl_e95_value::Number::Int(0)), leaf),
        simple => simple.clone(),
    }
}
