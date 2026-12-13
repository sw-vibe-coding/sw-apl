//! Functions derived by the primitive operators, from any function:
//! reduce, scan and n-wise reduce; replicate and expand with an array;
//! each; and the outer and inner products. A scalar primitive on a
//! simple array goes to the shared primitives; anything else is
//! (E)'s own, from the operand applied item by item.

use apl_e95_each::each;
use apl_e95_fold::{along, identity, inner, outer};
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

use crate::func::{Func, Operand, call};
use crate::prim::dyad_prim;

type Operands<'a> = (&'a Operand, Option<&'a Operand>);

/// A derived function applied to one argument.
pub(crate) fn monad_derived(
    op: char,
    ops: Operands,
    axis: Option<&Array>,
    r: &Array,
    st: &mut State,
) -> AplResult<Array> {
    match (op, ops.0) {
        ('/' | '⌿' | '\\' | '⍀', Operand::Arr(mask)) => dyad_prim(op, axis, mask, r, st),
        ('/' | '⌿' | '\\' | '⍀', Operand::Fun(f)) => folded(op, f, axis, None, r, st),
        ('¨', Operand::Fun(f)) => each(None, r, &mut |_, a, b| call(f, a, b, st)),
        _ => Err(AplError::new(ErrorKind::Syntax)),
    }
}

/// A derived function applied to two arguments.
pub(crate) fn dyad_derived(
    op: char,
    ops: Operands,
    axis: Option<&Array>,
    args: (&Array, &Array),
    st: &mut State,
) -> AplResult<Array> {
    let (l, r) = args;
    match (op, ops) {
        ('/' | '⌿', (Operand::Fun(f), None)) => folded(op, f, axis, Some(l), r, st),
        ('¨', (Operand::Fun(f), None)) => each(Some(l), r, &mut |_, a, b| call(f, a, b, st)),
        ('.', (Operand::Fun(f), Some(Operand::Fun(g)))) => products(f, g, l, r, st),
        _ => Err(AplError::new(ErrorKind::Syntax)),
    }
}

/// `f/r`, `f⌿r`, `f\r` or `f⍀r` along the axis, or with `n` the n-wise
/// reduction.
fn folded(
    op: char,
    f: &Func,
    axis: Option<&Array>,
    n: Option<&Array>,
    r: &Array,
    st: &mut State,
) -> AplResult<Array> {
    let (scan_it, first) = (matches!(op, '\\' | '⍀'), matches!(op, '⌿' | '⍀'));
    let prim = f.glyph().filter(|&g| apl_e95_fast::scalar(g));
    if let Some(z) = prim
        .filter(|_| n.is_none())
        .and_then(|g| apl_e95_fast::folded(g, (scan_it, first), axis, r, (st.io, st.ct)))
    {
        return z;
    }
    let (id, io) = (prim.and_then(identity), st.io);
    let mut apply = |_: usize, a: Option<&Array>, b: &Array| call(f, a, b, st);
    along((scan_it, first), axis, n, r, io, &mut apply, id.as_ref())
}

/// `l∘.g r` or `l f.g r`.
fn products(f: &Func, g: &Func, l: &Array, r: &Array, st: &mut State) -> AplResult<Array> {
    if let (Some(fc), Some(gc)) = (f.glyph(), g.glyph())
        && let Some(z) = apl_e95_fast::product(fc, gc, l, r, st.ct)
    {
        return z;
    }
    if f.glyph() == Some('∘') {
        return outer(l, r, &mut |_, a, b| call(g, a, b, st));
    }
    let id = f.glyph().and_then(identity);
    inner(
        l,
        r,
        &mut |w, a, b| call(if w == 0 { f } else { g }, a, b, st),
        id.as_ref(),
    )
}
