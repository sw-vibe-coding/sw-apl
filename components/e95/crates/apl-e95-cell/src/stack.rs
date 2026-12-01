//! The stack: the top is the leftmost cell pushed so far.

use apl_e95_apply::Operand;
use apl_e95_value::{Array, Item};

use crate::cell::Cell;

/// Replace cells `from` to `from + count - 1`, counted from the top,
/// with `cell`.
pub fn splice(stack: &mut Vec<Cell>, from: usize, count: usize, cell: Cell) {
    let top = stack.len() - from;
    stack.splice(top - count..top, [cell]);
}

/// The top `k` cells, the top first, if there are so many.
#[must_use]
pub fn top(stack: &[Cell], k: usize) -> Option<Vec<&Cell>> {
    (stack.len() >= k).then(|| stack.iter().rev().take(k).collect())
}

/// Two arrays side by side as one vector: the left one an item before
/// the right, which is a strand already (`open`) or becomes the
/// vector's last item.
#[must_use]
pub fn strand(left: Array, right: Array, open: bool) -> Array {
    let mut items = vec![Item::of(left)];
    if open {
        items.extend(right.items);
    } else {
        items.push(Item::of(right));
    }
    Array::vector(items)
}

/// A cell as an operator's operand: a function or an array.
#[must_use]
pub fn operand(cell: &Cell) -> Option<Operand> {
    match cell {
        Cell::Fun(f, _) => Some(Operand::Fun(f.clone())),
        Cell::Noun { a, .. } => Some(Operand::Arr(a.clone())),
        _ => None,
    }
}
