//! A primitive across the bridge.

use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, flat, from_flat};
use apl_prims::{Env, apply_dyadic, apply_monadic};
use apl_value::Array as Flat;

/// `a` as the shared flat array.
///
/// # Errors
/// DOMAIN ERROR for a nested or mixed array, which the shared
/// primitives do not take.
pub fn simple(a: &Array) -> AplResult<Flat> {
    flat(a).ok_or_else(|| AplError::new(ErrorKind::Domain))
}

/// `g r` for a primitive `g`.
pub(crate) fn monad_prim(
    g: char,
    axis: Option<&Array>,
    r: &Array,
    st: &mut State,
) -> AplResult<Array> {
    if let Some(z) = apl_e95_native::monad(g, axis, r, st) {
        return z;
    }
    let axis = axis.map(simple).transpose()?;
    let mut env = Env {
        io: st.io,
        link: st.link,
        ct: st.ct,
    };
    let out = apply_monadic(g, &simple(r)?, axis.as_ref(), &mut env);
    st.link = env.link;
    out.map(from_flat)
}

/// `l g r` for a primitive `g`.
pub(crate) fn dyad_prim(
    g: char,
    axis: Option<&Array>,
    l: &Array,
    r: &Array,
    st: &mut State,
) -> AplResult<Array> {
    if let Some(x) = axis.filter(|_| apl_e95_fast::scalar(g)) {
        let (l, r) = apl_e95_each::stretch(l, x, r, st.io)?;
        return dyad_prim(g, None, &l, &r, st);
    }
    if let Some(z) = apl_e95_native::dyad(g, axis, l, r, st) {
        return z;
    }
    let axis = axis.map(simple).transpose()?;
    let mut env = Env {
        io: st.io,
        link: st.link,
        ct: st.ct,
    };
    let out = apply_dyadic(g, &simple(l)?, &simple(r)?, axis.as_ref(), &mut env);
    st.link = env.link;
    out.map(from_flat)
}

/// `a[i;j;...]`, an elided index as `None`.
///
/// # Errors
/// RANK, INDEX or DOMAIN ERROR from the indexing.
pub fn index(a: &Array, indexes: &[Option<Array>], io: i64) -> AplResult<Array> {
    if flat(a).is_none() || indexes.iter().flatten().any(|i| flat(i).is_none()) {
        return apl_e95_items::index(a, indexes, io);
    }
    let flat_indexes: Vec<Option<Flat>> = indexes
        .iter()
        .map(|i| i.as_ref().map(simple).transpose())
        .collect::<AplResult<_>>()?;
    apl_prims::index(&simple(a)?, &flat_indexes, io).map(from_flat)
}
