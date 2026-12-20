//! Display lines as the rows of a character array.

use apl_e95_value::{Array, Item};

/// The rows of a simple array of `shape` among its display `lines`,
/// without the blank lines that separate its planes: one after each
/// plane, and one more for each axis above that.
pub(crate) fn rows(lines: &[String], shape: &[usize]) -> Vec<String> {
    let rank = shape.len();
    if rank < 3 {
        return lines.to_vec();
    }
    let total: usize = shape[..rank - 1].iter().product();
    let mut it = lines.iter();
    let mut out = Vec::with_capacity(total);
    for i in 0..total {
        let skip = (0..rank - 2)
            .filter(|&k| i > 0 && i % shape[k + 1..rank - 1].iter().product::<usize>() == 0)
            .count();
        for _ in 0..skip {
            it.next();
        }
        out.push(it.next().cloned().unwrap_or_default());
    }
    out
}

/// `lines` padded to the widest as a character array whose shape is
/// `lead` and the width.
pub(crate) fn chars(lines: &[String], lead: Vec<usize>) -> Array {
    let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let items: Vec<Item> = lines
        .iter()
        .flat_map(|l| {
            let pad = width - l.chars().count();
            l.chars().chain(std::iter::repeat_n(' ', pad))
        })
        .map(Item::Char)
        .collect();
    let mut shape = lead;
    shape.push(width);
    if shape.iter().product::<usize>() != items.len() {
        shape = vec![items.len()];
    }
    Array {
        shape,
        items,
        proto: Some(Box::new(Item::Char(' '))),
    }
}
