//! A path followed down, and the new items paired with the positions
//! and put there.

use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number};

use crate::Places;

/// The paths `tags` selects, each with the item of `n` it takes: all
/// one item if `n` has one, else `n`'s items in order when its shape
/// is `tags`'s, ones aside. A fill (tag 0) takes nothing.
///
/// # Errors
/// DOMAIN ERROR for a selection that is not tags; RANK ERROR or LENGTH
/// ERROR for `n` not conforming.
pub fn paired(tags: &Array, n: &Array, places: &Places) -> AplResult<Vec<(Vec<usize>, Item)>> {
    let one = conform(tags, n)?;
    let mut pairs = Vec::new();
    for (k, tag) in tags.items.iter().enumerate() {
        let Item::Num(Number::Int(t)) = tag else {
            return Err(AplError::new(ErrorKind::Domain));
        };
        let Some(path) = usize::try_from(*t - 1)
            .ok()
            .and_then(|t| places.paths.get(t))
        else {
            continue;
        };
        pairs.push((path.clone(), n.items[if one { 0 } else { k }].clone()));
    }
    Ok(pairs)
}

/// `a` with `item` at `path`. A path that ends in a simple scalar's
/// own place puts the item there.
pub fn put(a: &mut Array, path: &[usize], item: Item) {
    let Some((&k, rest)) = path.split_first() else {
        *a = item.array();
        return;
    };
    match (&mut a.items[k], rest) {
        (slot, []) => *slot = item,
        (Item::Nest(b), rest) => put(b, rest, item),
        (slot, _) => *slot = item,
    }
}

/// Whether `n` is one item for every position; else that it has the
/// selection's shape, ones aside.
///
/// # Errors
/// RANK ERROR or LENGTH ERROR for `n` not conforming.
fn conform(tags: &Array, n: &Array) -> AplResult<bool> {
    let ones = |s: &[usize]| s.iter().copied().filter(|&d| d != 1).collect::<Vec<_>>();
    let (want, have) = (ones(&tags.shape), ones(&n.shape));
    if n.items.len() == 1 && have.is_empty() {
        return Ok(true);
    }
    if want == have {
        return Ok(false);
    }
    let kind = if want.len() == have.len() {
        ErrorKind::Length
    } else {
        ErrorKind::Rank
    };
    Err(AplError::new(kind))
}

/// The item of `a` at `index`, one per axis (a scalar for a vector),
/// as an array, and its place in `a`'s ravel: one step of pick.
///
/// # Errors
/// RANK ERROR for the wrong number of indexes; INDEX ERROR for one
/// outside its axis; DOMAIN ERROR for one not an integer.
pub fn descend(a: &Array, index: &Array, io: i64) -> AplResult<(Array, usize)> {
    let at = |i: &Item| match i {
        Item::Num(Number::Int(n)) => Ok(*n - io),
        _ => Err(AplError::new(ErrorKind::Domain)),
    };
    let ks: Vec<i64> = index.items.iter().map(at).collect::<AplResult<_>>()?;
    if ks.len() != a.shape.len() || index.shape.len() > 1 {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let mut place = 0;
    for (k, &n) in ks.iter().zip(&a.shape) {
        let k = usize::try_from(*k).ok().filter(|k| *k < n);
        place = place * n + k.ok_or_else(|| AplError::new(ErrorKind::Index))?;
    }
    Ok((a.items[place].array(), place))
}
