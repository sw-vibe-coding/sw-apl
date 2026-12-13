//! Axis arguments. A bad axis is an INDEX ERROR, as the shared
//! primitives report it, where APL2 has AXIS ERROR.

use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number};

/// A simple array's items as whole numbers.
///
/// # Errors
/// DOMAIN ERROR for an item that is not one.
pub fn integers(a: &Array) -> AplResult<Vec<i64>> {
    a.items
        .iter()
        .map(|i| match i {
            Item::Num(Number::Int(k)) => Ok(*k),
            Item::Num(Number::Float(f)) => match Number::from_f64(*f) {
                Number::Int(k) => Ok(k),
                Number::Float(_) => Err(AplError::new(ErrorKind::Domain)),
            },
            _ => Err(AplError::new(ErrorKind::Domain)),
        })
        .collect()
}

/// The axes `x` names in origin `io`, each one of `rank`, none twice.
///
/// # Errors
/// RANK ERROR for an axis argument of rank above 1; INDEX ERROR for
/// an axis out of range or named twice.
pub fn axes(x: &Array, rank: usize, io: i64) -> AplResult<Vec<usize>> {
    if x.shape.len() > 1 {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let ks = integers(x)?
        .iter()
        .map(|&k| {
            usize::try_from(k - io)
                .ok()
                .filter(|&k| k < rank)
                .ok_or_else(|| AplError::new(ErrorKind::Index))
        })
        .collect::<AplResult<Vec<usize>>>()?;
    let mut once = ks.clone();
    once.sort_unstable();
    once.dedup();
    if once.len() == ks.len() {
        Ok(ks)
    } else {
        Err(AplError::new(ErrorKind::Index))
    }
}

/// The one axis `x` names, or `default` when there is no axis.
///
/// # Errors
/// INDEX ERROR unless `x` names exactly one axis of `rank`.
pub fn axis(x: Option<&Array>, default: usize, rank: usize, io: i64) -> AplResult<usize> {
    let Some(x) = x else {
        return Ok(default);
    };
    match axes(x, rank, io)?.as_slice() {
        [k] => Ok(*k),
        _ => Err(AplError::new(ErrorKind::Index)),
    }
}

/// For a fractional axis, where the new axis it makes goes among the
/// `rank` axes there are: `,[1.5]` in origin 1 puts it second. `None`
/// for a whole number.
///
/// # Errors
/// INDEX ERROR for a fraction outside the axes, or more than one.
pub fn between(x: &Array, rank: usize, io: i64) -> AplResult<Option<usize>> {
    let bad = || AplError::new(ErrorKind::Index);
    let [Item::Num(n)] = x.items.as_slice() else {
        return Ok(None);
    };
    let f = n.as_f64() - Number::Int(io).as_f64();
    if f.fract() == 0.0 {
        return Ok(None);
    }
    match Number::from_f64(f.ceil()) {
        Number::Int(k) => usize::try_from(k)
            .ok()
            .filter(|&k| k <= rank)
            .map(Some)
            .ok_or_else(bad),
        Number::Float(_) => Err(bad()),
    }
}
