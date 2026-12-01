//! Which functions are (E)'s own, for which arguments.

use apl_e95_items::{catenate, ravel, reshape, shape};
use apl_e95_nest::{depth, disclose, enclose, first, matches};
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number, flat};
use apl_prims_scalar::{DYADIC, MONADIC};

use crate::element::{one, two};

/// `g r` if (E) does it, else `None` for the shared primitives.
#[must_use]
pub fn monad(g: char, r: &Array, st: &mut State) -> Option<AplResult<Array>> {
    Some(match g {
        '⊂' => Ok(enclose(r)),
        '⊃' => disclose(r),
        '↑' => Ok(first(r)),
        '≡' => Ok(Array::number(
            i64::try_from(depth(r)).map_or(Number::Float(f64::MAX), Number::Int),
        )),
        _ if flat(r).is_some() => return None,
        '⍴' => Ok(shape(r)),
        ',' => Ok(ravel(r)),
        _ if MONADIC.contains(g) => apl_e95_nest::monadic(r, &mut |x| one(g, x, st)),
        _ => Err(AplError::new(ErrorKind::Domain)),
    })
}

/// `l g r` if (E) does it, else `None` for the shared primitives.
#[must_use]
pub fn dyad(g: char, l: &Array, r: &Array, st: &mut State) -> Option<AplResult<Array>> {
    Some(match g {
        '≡' => Ok(Array::number(Number::Int(i64::from(matches(l, r, st.ct))))),
        _ if flat(l).is_some() && flat(r).is_some() => return None,
        '⍴' => reshape(l, r),
        ',' => catenate(l, r),
        _ if DYADIC.contains(g) => apl_e95_nest::dyadic(l, r, &mut |x, y| two(g, x, y, st)),
        _ => Err(AplError::new(ErrorKind::Domain)),
    })
}

/// Whether `a` holds a character, for the comparisons.
pub(crate) fn char_item(i: &Item) -> bool {
    matches!(i, Item::Char(_))
}
