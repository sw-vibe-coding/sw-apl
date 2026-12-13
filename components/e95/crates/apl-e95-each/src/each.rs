//! Each.

use apl_e95_axis::{fill, prototype, shaped};
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number};

use crate::Apply;

/// `f¨r` or `l f¨r`: `f` on each item, or each pair of items, a scalar
/// or one-item vector paired with every item of the other. An empty
/// result's prototype is `f` on the prototypes, filled.
///
/// # Errors
/// RANK or LENGTH ERROR when the shapes do not conform; what `f`
/// reports.
pub fn each(l: Option<&Array>, r: &Array, f: &mut Apply) -> AplResult<Array> {
    let shape = match l {
        Some(l) => conform(l, r)?,
        None => r.shape.clone(),
    };
    let count: usize = shape.iter().product();
    let pick = |a: &Array, k: usize| a.items[if a.items.len() == count { k } else { 0 }].array();
    let items = (0..count)
        .map(|k| {
            let left = l.map(|l| pick(l, k));
            f(0, left.as_ref(), &pick(r, k)).map(Item::of)
        })
        .collect::<AplResult<Vec<Item>>>()?;
    let proto = if count == 0 {
        filled(l, r, f)
    } else {
        Item::Num(Number::Int(0))
    };
    shaped(shape, items, &proto)
}

/// The prototype of an empty each: `f` on the arguments' prototypes,
/// filled; 0 if `f` will not take them.
fn filled(l: Option<&Array>, r: &Array, f: &mut Apply) -> Item {
    let left = l.map(|l| prototype(l).array());
    f(0, left.as_ref(), &prototype(r).array())
        .map_or(Item::Num(Number::Int(0)), |z| fill(&Item::of(z)))
}

/// The shape of `l f¨r`: theirs when they agree, the other's when one
/// is a scalar or a one-item vector.
///
/// # Errors
/// RANK or LENGTH ERROR otherwise.
fn conform(l: &Array, r: &Array) -> AplResult<Vec<usize>> {
    let single = |a: &Array| a.items.len() == 1 && a.shape.len() <= 1;
    if l.shape == r.shape {
        Ok(l.shape.clone())
    } else if single(l) {
        Ok(r.shape.clone())
    } else if single(r) {
        Ok(l.shape.clone())
    } else if l.shape.len() == r.shape.len() {
        Err(AplError::new(ErrorKind::Length))
    } else {
        Err(AplError::new(ErrorKind::Rank))
    }
}
