//! Across to the shared primitives. A function that can leave the
//! reals and finds a real argument outside its domain there goes the
//! long way instead, to (E)'s complex functions.

use apl_e95_cscalar::LEAVES;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, flat, from_flat};
use apl_prims_scalar::DYADIC;

/// Whether `g` is a dyadic scalar primitive.
#[must_use]
pub fn scalar(g: char) -> bool {
    DYADIC.contains(g)
}

/// `g/r` or `g\r` (`scan`) along the axis `x`, or the first axis with
/// `first`, if `g` is scalar and `r` simple.
#[must_use]
pub fn folded(
    g: char,
    (scan, first): (bool, bool),
    x: Option<&Array>,
    r: &Array,
    (io, ct): (i64, f64),
) -> Option<AplResult<Array>> {
    let r = flat(r).filter(|_| scalar(g))?;
    let x = match x.map(flat) {
        Some(None) => return None,
        Some(Some(x)) => Some(x),
        None => None,
    };
    let out = apl_prims::axis_index(x.as_ref(), first, r.shape.len(), io).and_then(|k| {
        if scan {
            apl_prims::scan(g, &r, k, ct)
        } else {
            apl_prims::reduce(g, &r, k, ct)
        }
    });
    kept(out, &[g]).map(|z| z.map(from_flat))
}

/// `l∘.g r` (`f` the jot) or `l f.g r`, if the functions are scalar
/// and the arrays simple.
#[must_use]
pub fn product(f: char, g: char, l: &Array, r: &Array, ct: f64) -> Option<AplResult<Array>> {
    if !scalar(g) || !(f == '∘' || scalar(f)) {
        return None;
    }
    let (l, r) = (flat(l)?, flat(r)?);
    let out = if f == '∘' {
        apl_prims::outer(g, &l, &r, ct)
    } else {
        apl_prims::inner(f, g, &l, &r, ct)
    };
    kept(out, &[f, g]).map(|z| z.map(from_flat))
}

/// `out`, unless it is a DOMAIN ERROR from one of `fns` that can leave
/// the reals.
fn kept<T>(out: AplResult<T>, fns: &[char]) -> Option<AplResult<T>> {
    match out {
        Err(AplError {
            kind: ErrorKind::Domain,
            ..
        }) if fns.iter().any(|&g| LEAVES.contains(g)) => None,
        out => Some(out),
    }
}
