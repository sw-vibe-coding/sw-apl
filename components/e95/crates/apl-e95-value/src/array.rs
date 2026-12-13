//! `Array`: a shape and its items in row-major order.

use apl_value::{AplError, AplResult, ErrorKind, Number};

use crate::item::Item;

/// An APL2 array. Rank 0 is a scalar.
#[derive(Debug, Clone, PartialEq)]
pub struct Array {
    pub shape: Vec<usize>,
    pub items: Vec<Item>,
    /// An empty array's prototype, which its items cannot show: a
    /// blank for characters, an array of them for a nested one.
    /// `None` is 0, and a non-empty array's is its first item's fill.
    pub proto: Option<Box<Item>>,
}

impl Array {
    /// `items` in `shape`.
    ///
    /// # Errors
    /// LENGTH ERROR when they do not fill it.
    pub fn new(shape: Vec<usize>, items: Vec<Item>) -> AplResult<Self> {
        if shape.iter().product::<usize>() == items.len() {
            Ok(Array {
                shape,
                items,
                proto: None,
            })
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
            proto: None,
        }
    }

    /// A vector of `items`.
    #[must_use]
    pub fn vector(items: Vec<Item>) -> Self {
        Array {
            shape: vec![items.len()],
            items,
            proto: None,
        }
    }

    /// A numeric scalar.
    #[must_use]
    pub fn number(n: Number) -> Self {
        Array::scalar(Item::Num(n))
    }
}
