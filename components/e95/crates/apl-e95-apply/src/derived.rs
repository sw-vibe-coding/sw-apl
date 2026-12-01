//! Functions derived by the primitive operators: reduce and scan with
//! a function, replicate and expand with an array, and the outer and
//! inner products.

use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, from_flat};
use apl_prims::{axis_index, inner, outer, reduce, scan};

use crate::func::{Func, Operand};
use crate::prim::{dyad_prim, simple};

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
        ('/' | '⌿' | '\\' | '⍀', Operand::Fun(Func::Prim(g, None))) => {
            folded(op, *g, axis, r, st)
        }
        ('/' | '⌿' | '\\' | '⍀', Operand::Arr(mask)) => dyad_prim(op, axis, mask, r, st),
        _ => Err(AplError::new(ErrorKind::Syntax)),
    }
}

/// `g/r`, `g⌿r`, `g\r` or `g⍀r`: reduction or scan along the axis.
fn folded(op: char, g: char, axis: Option<&Array>, r: &Array, st: &State) -> AplResult<Array> {
    let flat = simple(r)?;
    let axis = axis.map(simple).transpose()?;
    let k = axis_index(
        axis.as_ref(),
        matches!(op, '⌿' | '⍀'),
        flat.shape.len(),
        st.io,
    )?;
    let out = if matches!(op, '/' | '⌿') {
        reduce(g, &flat, k, st.ct)
    } else {
        scan(g, &flat, k, st.ct)
    };
    out.map(from_flat)
}

/// A derived function applied to two arguments: the products.
pub(crate) fn dyad_derived(
    op: char,
    ops: Operands,
    _axis: Option<&Array>,
    args: (&Array, &Array),
    st: &mut State,
) -> AplResult<Array> {
    let (l, r) = (simple(args.0)?, simple(args.1)?);
    let out = match (op, ops) {
        ('.', (Operand::Fun(Func::Prim('∘', None)), Some(Operand::Fun(Func::Prim(g, None))))) => {
            outer(*g, &l, &r, st.ct)
        }
        ('.', (Operand::Fun(Func::Prim(f, None)), Some(Operand::Fun(Func::Prim(g, None))))) => {
            inner(*f, *g, &l, &r, st.ct)
        }
        _ => Err(AplError::new(ErrorKind::Syntax)),
    };
    out.map(from_flat)
}
