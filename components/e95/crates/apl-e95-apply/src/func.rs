//! Functions and operands.

use apl_e95_fns::quad as fn_quad;
use apl_e95_state::State;
use apl_e95_svar::quad;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

use crate::derived::{dyad_derived, monad_derived};
use crate::prim::{dyad_prim, monad_prim};

/// A function: a primitive with its axis, if one was written; a system
/// function, by its name without the quad; a defined function, by its
/// name; or one an operator derived from its operands.
#[derive(Debug, Clone, PartialEq)]
pub enum Func {
    Prim(char, Option<Array>),
    Sys(String),
    Defined(String),
    Derived {
        op: char,
        left: Box<Operand>,
        right: Option<Box<Operand>>,
        axis: Option<Array>,
    },
}

/// An operator's operand: a function or an array.
#[derive(Debug, Clone, PartialEq)]
pub enum Operand {
    Fun(Func),
    Arr(Array),
}

/// `f r`.
///
/// # Errors
/// Whatever the function reports, without a caret.
pub fn monad(f: &Func, r: &Array, st: &mut State) -> AplResult<Array> {
    match f {
        Func::Prim(g, axis) => monad_prim(*g, axis.as_ref(), r, st),
        Func::Sys(name) => system(name, None, r, st),
        Func::Defined(name) => result((st.hooks.call)(name, None, Some(r), st)?),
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
        Func::Sys(name) => system(name, Some(l), r, st),
        Func::Defined(name) => result((st.hooks.call)(name, Some(l), Some(r), st)?),
        Func::Derived {
            op,
            left,
            right,
            axis,
        } => dyad_derived(*op, (left, right.as_deref()), axis.as_ref(), (l, r), st),
    }
}

/// A system function: one on names and definitions, or one on shared
/// variables.
fn system(name: &str, l: Option<&Array>, r: &Array, st: &mut State) -> AplResult<Array> {
    fn_quad(name, l, r, st).unwrap_or_else(|| quad(name, l, r, &mut st.shared, &mut st.vars))
}

/// A defined function's result, which must have a value where it is
/// used.
fn result(z: Option<Array>) -> AplResult<Array> {
    z.ok_or_else(|| AplError::new(ErrorKind::Value))
}
