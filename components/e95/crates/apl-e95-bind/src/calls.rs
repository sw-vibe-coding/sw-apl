//! The functions' rules, and the loop that applies every rule.

use apl_e95_apply::{dyad, monad};
use apl_e95_cell::{Cell, splice, top};
use apl_e95_state::State;
use apl_e95_value::AplResult;

use crate::arrays::bound;
use crate::operators::derived;

/// Reduce the stack until no rule applies. `dop_next` is whether the
/// token still to come on the left is a dyadic operator, whose right
/// operand the array on top is, so that it does not join a strand.
///
/// # Errors
/// What a function reports, with its caret.
pub fn settle(stack: &mut Vec<Cell>, st: &mut State, dop_next: bool) -> AplResult<()> {
    while bound(stack, st, dop_next)? || derived(stack) || applied(stack, st)? {}
    Ok(())
}

/// A function applied, if one is ready: dyadically when an array is on
/// its left, monadically when a function is, or the statement's left
/// end, a parenthesis or an assignment arrow.
fn applied(stack: &mut Vec<Cell>, st: &mut State) -> AplResult<bool> {
    Ok(dyadic(stack, st)? || monadic(stack, st)?)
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
        let (z, at) = (dyad(f, l, r, st).map_err(|e| e.at(*fat))?, *at);
        splice(stack, 1, 3, Cell::noun(z, at));
        return Ok(true);
    }
    Ok(false)
}

/// `f r`, with a function on the left of `f`, or the left end.
fn monadic(stack: &mut Vec<Cell>, st: &mut State) -> AplResult<bool> {
    if let Some([_, Cell::Fun(..), Cell::Fun(g, at), Cell::Noun { a: r, .. }]) =
        top(stack, 4).as_deref()
    {
        let (z, at) = (monad(g, r, st).map_err(|e| e.at(*at))?, *at);
        splice(stack, 2, 2, Cell::noun(z, at));
        return Ok(true);
    }
    if let Some(
        [
            Cell::Edge | Cell::LParen(_) | Cell::Asgn(_),
            Cell::Fun(f, at),
            Cell::Noun { a: r, .. },
        ],
    ) = top(stack, 3).as_deref()
    {
        let (z, at) = (monad(f, r, st).map_err(|e| e.at(*at))?, *at);
        splice(stack, 1, 2, Cell::noun(z, at));
        return Ok(true);
    }
    Ok(false)
}
