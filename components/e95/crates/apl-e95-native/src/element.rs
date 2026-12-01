//! A scalar function on one or two simple items, by the shared
//! primitives.

use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number, flat, from_flat};
use apl_prims::{Env, apply_dyadic, apply_monadic};

use crate::route::char_item;

/// `g x` for a simple item.
pub(crate) fn one(g: char, x: &Item, st: &mut State) -> AplResult<Item> {
    let mut env = Env {
        io: st.io,
        link: st.link,
        ct: st.ct,
    };
    let x = flat(&Array::scalar(x.clone())).ok_or_else(|| AplError::new(ErrorKind::Domain))?;
    let z = apply_monadic(g, &x, None, &mut env);
    st.link = env.link;
    z.map(|z| Item::of(from_flat(z)))
}

/// `x g y` for simple items. A number is never equal to a character.
pub(crate) fn two(g: char, x: &Item, y: &Item, st: &mut State) -> AplResult<Item> {
    if char_item(x) != char_item(y) && matches!(g, '=' | '≠') {
        return Ok(Item::Num(Number::Int(i64::from(g == '≠'))));
    }
    let mut env = Env {
        io: st.io,
        link: st.link,
        ct: st.ct,
    };
    let x = flat(&Array::scalar(x.clone())).ok_or_else(|| AplError::new(ErrorKind::Domain))?;
    let y = flat(&Array::scalar(y.clone())).ok_or_else(|| AplError::new(ErrorKind::Domain))?;
    let z = apply_dyadic(g, &x, &y, None, &mut env);
    st.link = env.link;
    z.map(|z| Item::of(from_flat(z)))
}
