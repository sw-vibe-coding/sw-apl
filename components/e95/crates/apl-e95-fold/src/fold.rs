//! Reduction and scan along an axis.

use apl_e95_axis::{lines, prototype, shaped};
use apl_e95_each::Apply;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item};

/// `f/r` along axis `k`: each line folded from the right. `id` is the
/// identity of a scalar function, for an empty line.
///
/// # Errors
/// What `f` reports; DOMAIN ERROR for an empty line and no identity.
pub fn reduce(k: usize, r: &Array, f: &mut Apply, id: Option<&Item>) -> AplResult<Array> {
    let proto = prototype(r);
    let items = lines(r, k)
        .iter()
        .map(|line| fold(line, f, &proto, id))
        .collect::<AplResult<Vec<Item>>>()?;
    let mut shape = r.shape.clone();
    shape.remove(k);
    shaped(shape, items, &proto)
}

/// `f\r` along axis `k`: each item the reduction of the items up to it.
///
/// # Errors
/// What `f` reports.
pub fn scan(k: usize, r: &Array, f: &mut Apply) -> AplResult<Array> {
    let proto = prototype(r);
    let mut out = Vec::new();
    for line in lines(r, k) {
        let scanned = (1..=line.len())
            .map(|n| fold(&line[..n], f, &proto, None))
            .collect::<AplResult<Vec<Item>>>()?;
        out.push(scanned);
    }
    apl_e95_axis::unlines(&r.shape, k, r.shape[k], &out, &proto)
}

/// One line folded from the right: `a f (b f (... f z))`, as an item.
///
/// # Errors
/// What `f` reports; DOMAIN ERROR for an empty line and no identity.
pub(crate) fn fold(
    line: &[Item],
    f: &mut Apply,
    proto: &Item,
    id: Option<&Item>,
) -> AplResult<Item> {
    let Some((last, rest)) = line.split_last() else {
        return id
            .map(|id| like(proto, id))
            .ok_or_else(|| AplError::new(ErrorKind::Domain));
    };
    let mut z = last.array();
    for x in rest.iter().rev() {
        z = f(0, Some(&x.array()), &z)?;
    }
    Ok(Item::of(z))
}

/// The identity `id` in the structure of the prototype: `×/` of an
/// empty vector of pairs is a pair of ones.
#[must_use]
pub(crate) fn like(proto: &Item, id: &Item) -> Item {
    match proto {
        Item::Nest(a) => Item::Nest(Box::new(Array {
            shape: a.shape.clone(),
            items: a.items.iter().map(|i| like(i, id)).collect(),
            proto: None,
        })),
        Item::Num(_) | Item::Cplx(_) | Item::Char(_) => id.clone(),
    }
}
