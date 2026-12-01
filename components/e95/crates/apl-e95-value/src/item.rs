//! An item of an array: a number, a character, or an array.

use apl_value::Number;

use crate::array::Array;

/// One item.
#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Num(Number),
    Char(char),
    /// A nested item: an array that is not a simple scalar.
    Nest(Box<Array>),
}

impl Item {
    /// An item for `a`: its one item when it is a simple scalar, else
    /// `a` enclosed.
    #[must_use]
    pub fn of(a: Array) -> Item {
        match (a.shape.is_empty(), a.items.first()) {
            (true, Some(Item::Num(n))) => Item::Num(*n),
            (true, Some(Item::Char(c))) => Item::Char(*c),
            _ => Item::Nest(Box::new(a)),
        }
    }

    /// The item as an array: a scalar, or the nested array.
    #[must_use]
    pub fn array(&self) -> Array {
        match self {
            Item::Nest(a) => (**a).clone(),
            simple => Array::scalar(simple.clone()),
        }
    }

    /// Whether it is a number or a character, not an array.
    #[must_use]
    pub fn simple(&self) -> bool {
        !matches!(self, Item::Nest(_))
    }
}
