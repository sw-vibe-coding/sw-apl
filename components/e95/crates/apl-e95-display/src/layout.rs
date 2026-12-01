//! An array as lines.

use apl_e95_value::{Array, Item};

use crate::cell::{cell, line};
use crate::column::{align, gaps};

/// The lines `a` displays as, at print precision `pp`.
#[must_use]
pub fn display(a: &Array, pp: usize) -> Vec<String> {
    if a.items.iter().any(|i| !i.simple()) {
        return vec![nested(a, pp)];
    }
    if a.shape.len() < 2 {
        return vec![line(&a.items, pp)];
    }
    let cols = a.shape[a.shape.len() - 1];
    let rows = a
        .items
        .len()
        .checked_div(cols)
        .unwrap_or_else(|| a.shape[..a.shape.len() - 1].iter().product());
    let (columns, numeric) = columns(a, rows, cols, pp);
    let mut out = Vec::new();
    for r in 0..rows {
        out.extend(std::iter::repeat_n(String::new(), gaps(&a.shape, r)));
        out.push(row(&columns, &numeric, r));
    }
    out
}

/// Each column's texts, made one width, and whether it holds a number.
fn columns(a: &Array, rows: usize, cols: usize, pp: usize) -> (Vec<Vec<String>>, Vec<bool>) {
    let column = |j: usize| (0..rows).map(move |r| &a.items[r * cols + j]);
    let texts = (0..cols)
        .map(|j| align(&column(j).map(|i| cell(i, pp)).collect::<Vec<_>>()))
        .collect();
    let numeric = (0..cols)
        .map(|j| column(j).any(|i| matches!(i, Item::Num(_))))
        .collect();
    (texts, numeric)
}

/// Row `r`, its columns joined: a blank before a column when it or
/// the one before it holds a number.
fn row(columns: &[Vec<String>], numeric: &[bool], r: usize) -> String {
    let mut text = String::new();
    for (j, column) in columns.iter().enumerate() {
        if j > 0 && (numeric[j] || numeric[j - 1]) {
            text.push(' ');
        }
        text.push_str(&column[r]);
    }
    text
}

/// A nested array, shown simply until (E) has APL2's nested display:
/// each item on one line, set off by blanks.
fn nested(a: &Array, pp: usize) -> String {
    let texts: Vec<String> = a
        .items
        .iter()
        .map(|i| display(&i.array(), pp).join(" "))
        .collect();
    format!(" {} ", texts.join("  "))
}
