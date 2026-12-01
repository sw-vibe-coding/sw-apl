//! `Array`: a shape and its items in row-major order.

use apl_value::{AplError, AplResult, ErrorKind, Number};

use crate::item::Item;

/// An APL2 array. Rank 0 is a scalar.
#[derive(Debug, Clone, PartialEq)]
pub struct Array {
    pub shape: Vec<usize>,
    pub items: Vec<Item>,
}

impl Array {
    /// `items` in `shape`.
    ///
    /// # Errors
    /// LENGTH ERROR when they do not fill it.
    pub fn new(shape: Vec<usize>, items: Vec<Item>) -> AplResult<Self> {
        if shape.iter().product::<usize>() == items.len() {
            Ok(Array { shape, items })
        } else {
            Err(AplError::new(ErrorKind::Length))
        }
    }

    /// A scalar holding `item`.
    #[must_use]
    pub fn scalar(item: Item) -> Self {
        Array {
            shape: Vec::new(),
            items: vec![item],
        }
    }

    /// A vector of `items`.
    #[must_use]
    pub fn vector(items: Vec<Item>) -> Self {
        Array {
            shape: vec![items.len()],
            items,
        }
    }

    /// A numeric scalar.
    #[must_use]
    pub fn number(n: Number) -> Self {
        Array::scalar(Item::Num(n))
    }
}
