//! Functions and operands.

use apl_e95_value::Array;

/// A function: a primitive with its axis, if one was written; a system
/// function, by its name without the quad; a defined function, by its
/// name; one a primitive operator derived from its operands; or one a
/// defined operator derived, by the operator's name.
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
    Operator {
        name: String,
        left: Box<Operand>,
        right: Option<Box<Operand>>,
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

/// An operator's left operand and, for a dyadic operator, its right.
pub type Operands<'a> = (&'a Operand, Option<&'a Operand>);

/// The operands given, as a list: the left, then any right.
#[must_use]
pub fn listed(ops: Option<Operands>) -> Vec<Operand> {
    ops.into_iter()
        .flat_map(|(f, g)| [Some(f), g])
        .flatten()
        .cloned()
        .collect()
}
