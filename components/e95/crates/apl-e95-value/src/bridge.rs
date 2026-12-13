//! Across to the shared flat array and back. Only a simple array
//! that is all numbers or all characters goes across; a mixed or
//! nested one stays in (E).

use apl_value::{Array as Flat, Data, Number};

use crate::array::Array;
use crate::item::Item;

/// `a` as the shared flat array, if it is all numbers or all
/// characters. An empty array goes across as what its prototype is,
/// and not at all when that is nested.
#[must_use]
pub fn flat(a: &Array) -> Option<Flat> {
    let shape = a.shape.clone();
    let proto = a.proto.as_deref().filter(|_| a.items.is_empty());
    if matches!(proto, Some(Item::Nest(_))) {
        return None;
    }
    if let Some(v) = numbers(a).filter(|_| !matches!(proto, Some(Item::Char(_)))) {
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
    let (items, proto) = match f.data {
        Data::Num(v) => (v.into_iter().map(Item::Num).collect::<Vec<_>>(), None),
        Data::Char(v) => (
            v.into_iter().map(Item::Char).collect(),
            Some(Box::new(Item::Char(' '))),
        ),
    };
    let proto = proto.filter(|_| items.is_empty());
    Array {
        shape: f.shape,
        items,
        proto,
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
