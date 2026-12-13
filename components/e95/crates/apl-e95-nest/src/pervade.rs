//! A scalar function through nested arrays.

use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item};

/// `f a`, `f` applied to every simple item at any depth.
///
/// # Errors
/// What `f` reports.
pub fn monadic(a: &Array, f: &mut dyn FnMut(&Item) -> AplResult<Item>) -> AplResult<Array> {
    let items = a
        .items
        .iter()
        .map(|i| match i {
            Item::Nest(b) => monadic(b, f).map(Item::of),
            simple => f(simple),
        })
        .collect::<AplResult<_>>()?;
    Ok(Array {
        shape: a.shape.clone(),
        items,
        proto: a.proto.clone(),
    })
}

/// `l f r`, items paired by position, a scalar or one-item vector
/// extended to the other's shape, at every level.
///
/// # Errors
/// RANK or LENGTH ERROR when the shapes do not conform; what `f`
/// reports.
pub fn dyadic(
    l: &Array,
    r: &Array,
    f: &mut dyn FnMut(&Item, &Item) -> AplResult<Item>,
) -> AplResult<Array> {
    let shape = conform(l, r)?;
    let count: usize = shape.iter().product();
    let pick = |a: &Array, k: usize| {
        if a.items.len() == count {
            a.items[k].clone()
        } else {
            a.items[0].clone()
        }
    };
    let items = (0..count)
        .map(|k| pair(&pick(l, k), &pick(r, k), f))
        .collect::<AplResult<_>>()?;
    Ok(Array {
        shape,
        items,
        proto: None,
    })
}

/// Two items: `f` on simple ones, the function again on nested ones.
fn pair(x: &Item, y: &Item, f: &mut dyn FnMut(&Item, &Item) -> AplResult<Item>) -> AplResult<Item> {
    if x.simple() && y.simple() {
        f(x, y)
    } else {
        dyadic(&x.array(), &y.array(), f).map(Item::of)
    }
}

/// The shape of `l f r`: theirs when they agree, the other's when one
/// is a scalar or a one-item vector.
fn conform(l: &Array, r: &Array) -> AplResult<Vec<usize>> {
    let single = |a: &Array| a.items.len() == 1 && a.shape.len() <= 1;
    if l.shape == r.shape {
        Ok(l.shape.clone())
    } else if single(l) {
        Ok(r.shape.clone())
    } else if single(r) {
        Ok(l.shape.clone())
    } else {
        let kind = if l.shape.len() == r.shape.len() {
            ErrorKind::Length
        } else {
            ErrorKind::Rank
        };
        Err(AplError::new(kind))
    }
}
