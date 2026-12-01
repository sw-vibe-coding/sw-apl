//! The operators' rules.

use apl_e95_apply::Func;
use apl_e95_cell::{Cell, operand, splice, top};

/// An operator bound to its operands, if one is ready: a dyadic
/// operator first, as its right operand binds more strongly than any
/// left operand.
pub(crate) fn derived(stack: &mut Vec<Cell>) -> bool {
    dyadic(stack) || monadic(stack)
}

/// A dyadic operator with its left operand and its right.
fn dyadic(stack: &mut Vec<Cell>) -> bool {
    if let Some([s0, s1, Cell::Dop(op, _), s3]) = top(stack, 4).as_deref()
        && !unfinished(s0, s1)
        && let (Some(left), Some(right)) = (operand(s1), operand(s3))
    {
        let f = Func::Derived {
            op: *op,
            left: Box::new(left),
            right: Some(Box::new(right)),
            axis: None,
        };
        let at = s1.at();
        splice(stack, 1, 3, Cell::Fun(f, at));
        return true;
    }
    false
}

/// A monadic operator with its left operand, when that operand is
/// whole and is not a dyadic operator's right operand.
fn monadic(stack: &mut Vec<Cell>) -> bool {
    if let Some([s0, s1, Cell::Mop(op, axis, _)]) = top(stack, 3).as_deref()
        && !unfinished(s0, s1)
        && !matches!(s0, Cell::Dop(..))
        && let Some(left) = operand(s1)
    {
        let f = Func::Derived {
            op: *op,
            left: Box::new(left),
            right: None,
            axis: axis.clone(),
        };
        let at = s1.at();
        splice(stack, 1, 2, Cell::Fun(f, at));
        return true;
    }
    false
}

/// Whether a left operand may not be whole yet: an array with an
/// array still on its left, held apart only for an operator's right
/// operand.
fn unfinished(s0: &Cell, s1: &Cell) -> bool {
    matches!((s0, s1), (Cell::Noun { .. }, Cell::Noun { .. }))
}
