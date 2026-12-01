//! One item as text.

use apl_display::{Precision, format_number};
use apl_e95_value::Item;

/// The text of a simple item, and whether it is a number.
#[must_use]
pub fn cell(item: &Item, pp: usize) -> (String, bool) {
    match item {
        Item::Num(n) => (format_number(*n, Precision::from(pp)), true),
        Item::Char(c) => (c.to_string(), false),
        Item::Nest(_) => (String::new(), false),
    }
}

/// A simple vector's line: a blank on either side of a number, none
/// between characters.
#[must_use]
pub fn line(items: &[Item], pp: usize) -> String {
    let mut text = String::new();
    let mut last_number = false;
    for (k, item) in items.iter().enumerate() {
        let (t, number) = cell(item, pp);
        if k > 0 && (number || last_number) {
            text.push(' ');
        }
        text.push_str(&t);
        last_number = number;
    }
    text
}
