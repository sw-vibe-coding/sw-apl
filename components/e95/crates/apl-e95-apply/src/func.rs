//! Functions and operands.

use apl_e95_fns::quad as fn_quad;
pub use apl_e95_func::{Func, Operand};
use apl_e95_state::State;
use apl_e95_svar::quad;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

use crate::derived::{dyad_derived, monad_derived};
use crate::prim::{dyad_prim, monad_prim};

/// `f r`.
///
/// # Errors
/// Whatever the function reports, without a caret.
pub fn monad(f: &Func, r: &Array, st: &mut State) -> AplResult<Array> {
    match f {
        Func::Prim(g, axis) => monad_prim(*g, axis.as_ref(), r, st),
        Func::Sys(name) => fn_quad(name, None, r, st)
            .unwrap_or_else(|| quad(name, None, r, &mut st.shared, &mut st.vars)),
        Func::Defined(name) => (st.hooks.call)(name, None, None, Some(r), st)?
            .ok_or_else(|| AplError::new(ErrorKind::Value)),
        Func::Operator { name, left, right } => {
            (st.hooks.call)(name, Some((left, right.as_deref())), None, Some(r), st)?
                .ok_or_else(|| AplError::new(ErrorKind::Value))
        }
        Func::Derived {
            op,
            left,
            right,
            axis,
        } => monad_derived(*op, (left, right.as_deref()), axis.as_ref(), r, st),
    }
}

/// `l f r`.
///
/// # Errors
/// Whatever the function reports, without a caret.
pub fn dyad(f: &Func, l: &Array, r: &Array, st: &mut State) -> AplResult<Array> {
    match f {
        Func::Prim(g, axis) => dyad_prim(*g, axis.as_ref(), l, r, st),
        Func::Sys(name) => fn_quad(name, Some(l), r, st)
            .unwrap_or_else(|| quad(name, Some(l), r, &mut st.shared, &mut st.vars)),
        Func::Operator { name, left, right } => {
            (st.hooks.call)(name, Some((left, right.as_deref())), Some(l), Some(r), st)?
                .ok_or_else(|| AplError::new(ErrorKind::Value))
        }
        Func::Defined(name) => (st.hooks.call)(name, None, Some(l), Some(r), st)?
            .ok_or_else(|| AplError::new(ErrorKind::Value)),
        Func::Derived {
            op,
            left,
            right,
            axis,
        } => dyad_derived(*op, (left, right.as_deref()), axis.as_ref(), (l, r), st),
    }
}

/// `f r` with `f` applied directly, not by an operator: so an execute
/// may branch where it is leftmost, and is a SYNTAX ERROR for a branch
/// anywhere else.
///
/// # Errors
/// VALUE ERROR for an execute with no value; what the function reports.
pub fn direct(f: &Func, r: &Array, st: &mut State) -> AplResult<Array> {
    match f {
        Func::Prim('⍎', None) => (st.hooks.execute)(r, true, st)?
            .map(|(a, _)| a)
            .ok_or_else(|| AplError::new(ErrorKind::Value)),
        _ => monad(f, r, st),
    }
}

/// `f r`, or `l f r` with a left argument: an operator's operand.
///
/// # Errors
/// Whatever the function reports.
pub(crate) fn call(f: &Func, l: Option<&Array>, r: &Array, st: &mut State) -> AplResult<Array> {
    match l {
        Some(l) => dyad(f, l, r, st),
        None => monad(f, r, st),
    }
}
