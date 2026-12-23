//! Which functions are (E)'s own, for which arguments.

use apl_e95_items::{ravel, reshape, shape};
use apl_e95_nest::{depth, disclose, enclose, first, matches};
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number, flat};
use apl_prims_scalar::{DYADIC, MONADIC};

use apl_e95_cscalar::LEAVES;

use crate::element::{one, two, whole};

/// `g r`, or `g[x] r`, if (E) does it, else `None` for the shared
/// primitives.
#[must_use]
pub fn monad(g: char, x: Option<&Array>, r: &Array, st: &mut State) -> Option<AplResult<Array>> {
    if x.is_some() {
        return crate::structure::monad(g, x, r, st.io);
    }
    if let Some(z) = crate::structure::monad(g, None, r, st.io).or_else(|| any(g, r, st)) {
        return Some(z);
    }
    Some(match g {
        '⊂' => Ok(enclose(r)),
        '⊃' => disclose(r),
        '↑' => Ok(first(r)),
        '≡' => Ok(Array::number(
            i64::try_from(depth(r)).map_or(Number::Float(f64::MAX), Number::Int),
        )),
        _ if flat(r).is_some() && !LEAVES.contains(g) => return None,
        '⍴' => Ok(shape(r)),
        ',' => Ok(ravel(r)),
        '⌹' => apl_e95_cmatrix::matrix_inverse(r),
        _ if MONADIC.contains(g) => whole(g, None, r, st)
            .unwrap_or_else(|| apl_e95_nest::monadic(r, &mut |x| one(g, x, st))),
        _ => Err(AplError::new(ErrorKind::Domain)),
    })
}

/// `l g r`, or `l g[x] r`, if (E) does it, else `None` for the shared
/// primitives.
#[must_use]
pub fn dyad(
    g: char,
    x: Option<&Array>,
    l: &Array,
    r: &Array,
    st: &mut State,
) -> Option<AplResult<Array>> {
    if let Some(z) = crate::structure::dyad(g, x, l, r, st) {
        return Some(z);
    }
    Some(match g {
        _ if x.is_some() => return None,
        '≡' => Ok(Array::number(Number::Int(i64::from(matches(l, r, st.ct))))),
        '⍕' => apl_e95_layout::dyadic(l, r, &st.fc),
        _ if flat(l).is_some() && flat(r).is_some() && !LEAVES.contains(g) => return None,
        '⍴' => reshape(l, r),
        '⊥' => apl_e95_cbase::decode(l, r),
        '⊤' => apl_e95_cbase::encode(l, r),
        '⌹' => apl_e95_cmatrix::matrix_divide(l, r),
        _ if DYADIC.contains(g) => whole(g, Some(l), r, st)
            .unwrap_or_else(|| apl_e95_nest::dyadic(l, r, &mut |x, y| two(g, x, y, st))),
        _ => Err(AplError::new(ErrorKind::Domain)),
    })
}

/// Format and execute, which (E) does for any argument. An execute
/// here is one an operator applies, or one with nowhere for no value
/// to go.
fn any(g: char, r: &Array, st: &mut State) -> Option<AplResult<Array>> {
    match g {
        '⍕' => Some(Ok(apl_e95_format::format(r, st.pp))),
        '⍎' => Some((st.hooks.execute)(r, false, st).and_then(|z| {
            z.map(|(a, _)| a)
                .ok_or_else(|| AplError::new(ErrorKind::Value))
        })),
        _ => None,
    }
}

/// Whether `a` holds a character, for the comparisons.
pub(crate) fn char_item(i: &Item) -> bool {
    matches!(i, Item::Char(_))
}
