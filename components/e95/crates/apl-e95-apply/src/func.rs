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

impl Func {
    /// The glyph of a primitive written without an axis.
    #[must_use]
    pub fn glyph(&self) -> Option<char> {
        match self {
            Func::Prim(g, None) => Some(*g),
            _ => None,
        }
    }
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
        Func::Sys(name) => fn_quad(name, None, r, st)
            .unwrap_or_else(|| quad(name, None, r, &mut st.shared, &mut st.vars)),
        Func::Defined(name) => {
            (st.hooks.call)(name, None, Some(r), st)?.ok_or_else(|| AplError::new(ErrorKind::Value))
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
        Func::Defined(name) => (st.hooks.call)(name, Some(l), Some(r), st)?
            .ok_or_else(|| AplError::new(ErrorKind::Value)),
        Func::Derived {
            op,
            left,
            right,
            axis,
        } => dyad_derived(*op, (left, right.as_deref()), axis.as_ref(), (l, r), st),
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
