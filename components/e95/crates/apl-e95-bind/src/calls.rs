//! The functions' rules, and the loop that applies every rule.

use apl_e95_apply::{Func, direct, dyad};
use apl_e95_cell::{Cell, splice, top};
use apl_e95_state::State;
use apl_e95_value::{AplResult, Array};

use crate::arrays::bound;
use crate::operators::derived;

/// Reduce the stack until no rule applies. `dop_next` is whether the
/// token still to come on the left is a dyadic operator, whose right
/// operand the array on top is, so that it does not join a strand.
///
/// # Errors
/// What a function reports, with its caret.
pub fn settle(stack: &mut Vec<Cell>, st: &mut State, dop_next: bool) -> AplResult<()> {
    while bound(stack, st, dop_next)? || derived(stack) || dyadic(stack, st)? || monadic(stack, st)?
    {
    }
    Ok(())
}

/// `l f r`, or `f r` without `l`. At the statement's left end, where
/// nothing uses the value, a defined function or an execute may give
/// none. An execute applied here is applied directly, not by an
/// operator.
fn apply(
    f: &Func,
    l: Option<&Array>,
    r: &Array,
    st: &mut State,
    edge: bool,
) -> AplResult<Option<Array>> {
    match (f, l) {
        (Func::Prim('⍎', None), None) if edge => {
            Ok((st.hooks.execute)(r, true, st)?.map(|(a, _)| a))
        }
        (Func::Defined(name), l) if edge => (st.hooks.call)(name, None, l, Some(r), st),
        (Func::Operator { name, left, right }, l) if edge => {
            (st.hooks.call)(name, Some((left, right.as_deref())), l, Some(r), st)
        }
        (f, Some(l)) => dyad(f, l, r, st).map(Some),
        (f, None) => direct(f, r, st).map(Some),
    }
}

/// `l f r`, when what is on the left of `l` does not continue it.
fn dyadic(stack: &mut Vec<Cell>, st: &mut State) -> AplResult<bool> {
    if let Some(
        [
            s0,
            Cell::Noun { a: l, at, .. },
            Cell::Fun(f, fat),
            Cell::Noun { a: r, .. },
        ],
    ) = top(stack, 4).as_deref()
        && matches!(
            s0,
            Cell::Edge | Cell::LParen(_) | Cell::Asgn(_) | Cell::Fun(..) | Cell::Mop(..)
        )
    {
        let edge = matches!(s0, Cell::Edge);
        let (z, at) = (apply(f, Some(l), r, st, edge).map_err(|e| e.at(*fat))?, *at);
        let t = stack.len() - 1;
        stack.splice(t - 3..t, z.map(|z| Cell::noun(z, at)));
        return Ok(true);
    }
    Ok(false)
}

/// `f r`, with a function on the left of `f`, or the left end.
fn monadic(stack: &mut Vec<Cell>, st: &mut State) -> AplResult<bool> {
    if let Some([_, Cell::Fun(..), Cell::Fun(g, at), Cell::Noun { a: r, .. }]) =
        top(stack, 4).as_deref()
    {
        let (z, at) = (direct(g, r, st).map_err(|e| e.at(*at))?, *at);
        splice(stack, 2, 2, Cell::noun(z, at));
        return Ok(true);
    }
    if let Some(
        [
            s0 @ (Cell::Edge | Cell::LParen(_) | Cell::Asgn(_)),
            Cell::Fun(f, at),
            Cell::Noun { a: r, .. },
        ],
    ) = top(stack, 3).as_deref()
    {
        let edge = matches!(s0, Cell::Edge);
        let (z, at) = (apply(f, None, r, st, edge).map_err(|e| e.at(*at))?, *at);
        let t = stack.len() - 1;
        stack.splice(t - 2..t, z.map(|z| Cell::noun(z, at)));
        return Ok(true);
    }
    Ok(false)
}
