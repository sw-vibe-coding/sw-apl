//! A cell.

use apl_e95_apply::{Func, Operand};
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

/// An operator: a primitive's glyph, or a defined operator's name.
#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    Prim(char),
    Named(String),
}

impl Op {
    /// The function this operator derives from its operands.
    #[must_use]
    pub fn derive(&self, left: Operand, right: Option<Operand>, axis: Option<Array>) -> Func {
        let (left, right) = (Box::new(left), right.map(Box::new));
        match self {
            Op::Prim(op) => Func::Derived {
                op: *op,
                left,
                right,
                axis,
            },
            Op::Named(name) => Func::Operator {
                name: name.clone(),
                left,
                right,
            },
        }
    }
}

/// A cell on the stack.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    /// The left end of the statement.
    Edge,
    /// An array. `open` while it is a strand that a further array to
    /// its left joins; `shy` when it came from an assignment, and so is
    /// not displayed.
    Noun {
        a: Array,
        open: bool,
        shy: bool,
        at: usize,
    },
    Fun(Func, usize),
    /// A monadic operator, with its axis if one was written.
    Mop(Op, Option<Array>, usize),
    /// A dyadic operator.
    Dop(Op, usize),
    Asgn(usize),
    /// A name about to be assigned; a distinguished name keeps its `⎕`.
    Target(String, usize),
    LParen(usize),
    RParen(usize),
    /// A bracket's index lists, an elided one as `None`.
    Idx(Vec<Option<Array>>, usize),
}

impl Cell {
    /// An array that is not a strand and not shy.
    #[must_use]
    pub fn noun(a: Array, at: usize) -> Cell {
        Cell::Noun {
            a,
            open: false,
            shy: false,
            at,
        }
    }

    /// The column the cell began at.
    #[must_use]
    pub fn at(&self) -> usize {
        match self {
            Cell::Edge => 0,
            Cell::Noun { at, .. } | Cell::Fun(_, at) | Cell::Mop(_, _, at) | Cell::Dop(_, at) => {
                *at
            }
            Cell::Asgn(at)
            | Cell::Target(_, at)
            | Cell::LParen(at)
            | Cell::RParen(at)
            | Cell::Idx(_, at) => *at,
        }
    }

    /// The axis a bracket gives the function or operator on its left:
    /// one index list.
    ///
    /// # Errors
    /// SYNTAX ERROR, at `at`, for none or more than one.
    pub fn axis(list: &[Option<Array>], at: usize) -> AplResult<Array> {
        match list {
            [Some(a)] => Ok(a.clone()),
            _ => Err(AplError::new(ErrorKind::Syntax).at(at)),
        }
    }
}
