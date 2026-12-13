//! Which reduction a derived function is, n-wise reduction, and the
//! identities of the scalar functions.

use apl_e95_axis::{axis, integers, prototype, relined};
use apl_e95_each::Apply;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number};

use crate::fold::{fold, like, reduce, scan};

/// `count f/r` along axis `k`: `f/` of each `count` items in a row, a
/// negative count taking each window reversed. Zero gives the identity, one more
/// time than there are items.
///
/// # Errors
/// RANK or DOMAIN ERROR for `n` not a single whole number; LENGTH
/// ERROR when a window is longer than the line by more than one.
pub fn windows(
    count: &Array,
    k: usize,
    r: &Array,
    f: &mut Apply,
    id: Option<&Item>,
) -> AplResult<Array> {
    let sizes = integers(count)?;
    if sizes.len() != 1 || count.shape.len() > 1 {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let size = &sizes[0];
    let span = usize::try_from(size.unsigned_abs()).unwrap_or(usize::MAX);
    let len = r.shape[k];
    if span > len + 1 {
        return Err(AplError::new(ErrorKind::Length));
    }
    let proto = prototype(r);
    relined(r, k, len + 1 - span, &mut |_, line| {
        (0..=len - span)
            .map(|j| window(&line[j..j + span], *size < 0, f, &proto, id))
            .collect()
    })
}

/// One window reduced, reversed first for a negative size; an empty
/// one is the identity.
///
/// # Errors
/// What `f` reports; DOMAIN ERROR for an empty window and no identity.
fn window(
    items: &[Item],
    reversed: bool,
    f: &mut Apply,
    proto: &Item,
    id: Option<&Item>,
) -> AplResult<Item> {
    if items.is_empty() {
        return id
            .map(|id| like(proto, id))
            .ok_or_else(|| AplError::new(ErrorKind::Domain));
    }
    let mut w = items.to_vec();
    if reversed {
        w.reverse();
    }
    fold(&w, f, proto, id)
}

/// The identity of a dyadic scalar function, which a reduction of an
/// empty array gives (Language Reference, "Identity Elements"); `None`
/// for one that has none.
#[must_use]
pub fn identity(g: char) -> Option<Item> {
    let n = match g {
        '+' | '-' | '|' | '∨' | '<' | '>' | '≠' => Number::Int(0),
        '×' | '÷' | '*' | '!' | '∧' | '≤' | '=' | '≥' => Number::Int(1),
        '⌊' => Number::Float(f64::MAX),
        '⌈' => Number::Float(-f64::MAX),
        _ => return None,
    };
    Some(Item::Num(n))
}

/// `f/r`, `f\\r` (`scan`), or with `count` the n-wise reduction, along
/// the axis `x` names, else the last or with `first` the first. A
/// scalar is a vector of one.
///
/// # Errors
/// What `f` and the axis report; SYNTAX ERROR for a scan with a count.
pub fn along(
    (scan_it, first): (bool, bool),
    x: Option<&Array>,
    count: Option<&Array>,
    r: &Array,
    io: i64,
    f: &mut Apply,
    id: Option<&Item>,
) -> AplResult<Array> {
    let r = if r.shape.is_empty() {
        Array::vector(r.items.clone())
    } else {
        r.clone()
    };
    let rank = r.shape.len();
    let k = axis(x, if first { 0 } else { rank - 1 }, rank, io)?;
    match (scan_it, count) {
        (false, Some(count)) => windows(count, k, &r, f, id),
        (false, None) => reduce(k, &r, f, id),
        (true, None) => scan(k, &r, f),
        (true, Some(_)) => Err(AplError::new(ErrorKind::Syntax)),
    }
}
