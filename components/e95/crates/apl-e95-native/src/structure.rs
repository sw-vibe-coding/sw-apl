//! The structural functions (E) does itself on every array, simple or
//! not, so that each has one meaning, APL2's: with an axis, pick,
//! find, without, index of and membership by match, grade with a
//! collating sequence, enlist and index, and partition.

use apl_e95_state::State;
use apl_e95_value::{AplResult, Array};

/// `g r` or `g[x] r`, if it is one of these.
#[must_use]
pub(crate) fn monad(g: char, x: Option<&Array>, r: &Array, io: i64) -> Option<AplResult<Array>> {
    Some(match (g, x) {
        ('⊂', Some(x)) => apl_e95_part::enclose(x, r, io),
        ('⊃', Some(x)) => apl_e95_part::disclose(x, r, io),
        (',', Some(x)) => apl_e95_join::ravel(x, r, io),
        ('⌽' | '⊖', _) => apl_e95_reshape::reverse(x, g == '⊖', r, io),
        ('⍉', None) => apl_e95_select::transpose(None, r, io),
        ('∊', None) => Ok(apl_e95_index::enlist(r)),
        _ => return None,
    })
}

/// `l g r` or `l g[x] r`, if it is one of these.
#[must_use]
pub(crate) fn dyad(
    g: char,
    x: Option<&Array>,
    l: &Array,
    r: &Array,
    st: &State,
) -> Option<AplResult<Array>> {
    let (io, ct) = (st.io, st.ct);
    Some(match g {
        '↑' => apl_e95_reshape::take(l, x, r, io),
        '↓' => apl_e95_reshape::drop(l, x, r, io),
        '⌽' | '⊖' => apl_e95_reshape::rotate(l, x, g == '⊖', r, io),
        '/' | '⌿' => apl_e95_select::replicate(l, x, g == '⌿', r, io),
        '\\' | '⍀' => apl_e95_select::expand(l, x, g == '⍀', r, io),
        ',' | '⍪' => apl_e95_join::catenate(l, x, g == '⍪', r, io),
        '⌷' => apl_e95_index::squad(l, x, r, io),
        '⊂' => apl_e95_partition::partition(l, x, r, io),
        _ => return searched(g, x, l, r, (io, ct)),
    })
}

/// The dyadic functions that take no axis.
fn searched(
    g: char,
    x: Option<&Array>,
    l: &Array,
    r: &Array,
    (io, ct): (i64, f64),
) -> Option<AplResult<Array>> {
    if x.is_some() {
        return None;
    }
    Some(match g {
        '⍉' => apl_e95_select::transpose(Some(l), r, io),
        '⊃' => apl_e95_part::pick(l, r, io),
        '⍳' => apl_e95_search::index_of(l, r, ct, io),
        '∊' => apl_e95_search::member(l, r, ct),
        '~' => apl_e95_search::without(l, r, ct),
        '⍷' => apl_e95_search::find(l, r, ct),
        '⍋' | '⍒' => apl_e95_search::grade(l, r, g == '⍒', io),
        _ => return None,
    })
}
