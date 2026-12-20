//! Monadic format `⍕R` (APL2 Language Reference, chapter 5, "Format
//! (Default)"): a simple character array that looks like the display
//! of R at the print precision, without wrapping at the print width.
//! A simple character array is itself. A simple array keeps all its
//! shape but the last axis, which becomes the width of its lines. A
//! nested array is a vector when every item at every depth is a scalar
//! or a vector, and otherwise the matrix of its display's lines.

mod kind;
mod rows;

use apl_e95_display::display;
use apl_e95_value::{Array, Item};

use kind::{low, simple};
use rows::{chars, rows};

/// `⍕r` at print precision `pp`.
#[must_use]
pub fn format(r: &Array, pp: usize) -> Array {
    let is_simple = simple(r);
    if is_simple && r.items.iter().all(|i| matches!(i, Item::Char(_))) && !r.items.is_empty() {
        return r.clone();
    }
    let lead = r.shape[..r.shape.len().saturating_sub(1)].to_vec();
    if r.items.is_empty() {
        return chars(&[], lead);
    }
    let lines = display(r, pp);
    if is_simple {
        let lines = rows(&lines, &r.shape);
        return chars(&lines, lead);
    }
    if low(r) && lines.len() == 1 {
        return chars(&lines, Vec::new());
    }
    chars(&lines, vec![lines.len()])
}
