//! Across to the shared flat array and back. Only a simple array
//! that is all numbers or all characters goes across; a mixed or
//! nested one stays in (E).

use apl_value::{Array as Flat, Data, Number};

use crate::array::Array;
use crate::item::Item;

/// `a` as the shared flat array, if it is all numbers or all
/// characters. An empty array goes across as numbers.
#[must_use]
pub fn flat(a: &Array) -> Option<Flat> {
    let shape = a.shape.clone();
    if let Some(v) = numbers(a) {
        return Some(Flat {
            shape,
            data: Data::Num(v),
        });
    }
    chars(a).map(|v| Flat {
        shape,
        data: Data::Char(v),
    })
}

/// The shared flat array as (E)'s.
#[must_use]
pub fn from_flat(f: Flat) -> Array {
    let items = match f.data {
        Data::Num(v) => v.into_iter().map(Item::Num).collect(),
        Data::Char(v) => v.into_iter().map(Item::Char).collect(),
    };
    Array {
        shape: f.shape,
        items,
    }
}

/// The items, if every one is a number.
#[must_use]
pub fn numbers(a: &Array) -> Option<Vec<Number>> {
    a.items
        .iter()
        .map(|i| match i {
            Item::Num(n) => Some(*n),
            _ => None,
        })
        .collect()
}

/// The items, if every one is a character.
#[must_use]
pub fn chars(a: &Array) -> Option<Vec<char>> {
    a.items
        .iter()
        .map(|i| match i {
            Item::Char(c) => Some(*c),
            _ => None,
        })
        .collect()
}
