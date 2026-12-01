//! A cell.

use apl_e95_apply::Func;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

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
    Mop(char, Option<Array>, usize),
    /// A dyadic operator.
    Dop(char, usize),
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
