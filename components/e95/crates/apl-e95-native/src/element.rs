//! A scalar function on one or two simple items, by the shared
//! primitives, or on complex numbers by (E)'s own: for a nonreal
//! argument, and for a real one the shared primitives find outside
//! their domain -- a root or a logarithm of a negative number, a
//! circle function beyond the real ones.

use apl_e95_cscalar::{LEAVES, dyadic, monadic};
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number, flat, from_flat};
use apl_prims::{Env, apply_dyadic, apply_monadic};

use crate::route::char_item;

/// `g x` for a simple item.
pub(crate) fn one(g: char, x: &Item, st: &mut State) -> AplResult<Item> {
    if matches!(x, Item::Cplx(_)) {
        return monadic(g, x, st.ct);
    }
    let mut env = Env {
        io: st.io,
        link: st.link,
        ct: st.ct,
    };
    let x = flat(&Array::scalar(x.clone())).ok_or_else(|| AplError::new(ErrorKind::Domain))?;
    let z = apply_monadic(g, &x, None, &mut env);
    st.link = env.link;
    match z {
        Err(e) if leaves(g, &e) => monadic(g, &Item::of(from_flat(x)), st.ct),
        z => z.map(|z| Item::of(from_flat(z))),
    }
}

/// `x g y` for simple items. A number is never equal to a character.
pub(crate) fn two(g: char, x: &Item, y: &Item, st: &mut State) -> AplResult<Item> {
    if char_item(x) != char_item(y) && matches!(g, '=' | '≠') {
        return Ok(Item::Num(Number::Int(i64::from(g == '≠'))));
    }
    if matches!(x, Item::Cplx(_)) || matches!(y, Item::Cplx(_)) {
        return dyadic(g, x, y, st.ct);
    }
    let domain = || AplError::new(ErrorKind::Domain);
    let left = flat(&Array::scalar(x.clone())).ok_or_else(domain)?;
    let right = flat(&Array::scalar(y.clone())).ok_or_else(domain)?;
    let mut env = Env {
        io: st.io,
        link: st.link,
        ct: st.ct,
    };
    let out = apply_dyadic(g, &left, &right, None, &mut env);
    st.link = env.link;
    match out {
        Err(err) if leaves(g, &err) => dyadic(g, x, y, st.ct),
        out => out.map(|z| Item::of(from_flat(z))),
    }
}

/// `g` on simple arrays, the left one if any, by the shared
/// primitives, unless they find the arguments outside their domain and
/// `g` can leave the reals; `None` then, to go an item at a time.
pub(crate) fn whole(
    g: char,
    l: Option<&Array>,
    r: &Array,
    st: &mut State,
) -> Option<AplResult<Array>> {
    let right = flat(r)?;
    let left = l.map(flat);
    let mut env = Env {
        io: st.io,
        link: st.link,
        ct: st.ct,
    };
    let out = match &left {
        Some(Some(left)) => apply_dyadic(g, left, &right, None, &mut env),
        Some(None) => return None,
        None => apply_monadic(g, &right, None, &mut env),
    };
    st.link = env.link;
    match out {
        Err(err) if leaves(g, &err) => None,
        out => Some(out.map(from_flat)),
    }
}

/// Whether `e` from `g` on real numbers sends them to the complex
/// functions.
fn leaves(g: char, e: &AplError) -> bool {
    e.kind == ErrorKind::Domain && LEAVES.contains(g)
}
