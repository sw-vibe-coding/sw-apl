//! An item of a nested array as a block of lines.

use apl_e95_grid::{align, cell};
use apl_e95_value::Item;

use crate::layout::display;

/// An item's lines, what kind of item it is, and its weight: how many
/// blanks it asks for between its column and the next.
pub(crate) struct Block {
    pub lines: Vec<String>,
    pub number: bool,
    pub chars: bool,
    pub weight: usize,
}

/// An item as a block: a number weighs one and a character none; a
/// simple character array weighs its rank, at least one, and any
/// other array one more than that.
pub(crate) fn block(item: &Item, pp: usize) -> Block {
    let Item::Nest(b) = item else {
        let (text, number) = cell(item, pp);
        return Block {
            lines: vec![text],
            number,
            chars: !number,
            weight: usize::from(number),
        };
    };
    let simple_chars = b.items.iter().all(|i| matches!(i, Item::Char(_)));
    let rank = b.shape.len().max(1);
    let weight = if simple_chars { rank } else { rank + 1 };
    Block {
        lines: display(b, pp),
        number: false,
        chars: simple_chars && b.shape.len() == 1,
        weight,
    }
}

/// A column's blocks' lines, its numbers aligned with each other, and
/// whether it holds a number.
pub(crate) fn texts(blocks: &[&Block]) -> (Vec<Vec<String>>, bool) {
    let numbers: Vec<(String, bool)> = blocks
        .iter()
        .filter(|b| b.number)
        .map(|b| (b.lines[0].clone(), true))
        .collect();
    let mut aligned = align(&numbers).into_iter();
    let texts = blocks
        .iter()
        .map(|b| {
            if b.number {
                aligned.next().into_iter().collect()
            } else {
                b.lines.clone()
            }
        })
        .collect();
    (texts, !numbers.is_empty())
}

/// A block's lines made `width` wide: a number, or characters in a
/// column with numbers, to the right; anything else to the left.
pub(crate) fn justify(b: &Block, lines: &[String], width: usize, any_number: bool) -> Vec<String> {
    let right = b.number || (b.chars && any_number);
    lines
        .iter()
        .map(|t| {
            if right {
                format!("{t:>width$}")
            } else {
                format!("{t:<width$}")
            }
        })
        .collect()
}
