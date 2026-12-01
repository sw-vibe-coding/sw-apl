//! A nested array laid out, as the Language Reference gives it: the
//! display indented one blank and ending with one; each item laid out
//! in its column, a number aligned with the column's other numbers and
//! right-justified, a character scalar or vector right-justified when
//! its column holds a number and left-justified when it does not,
//! anything else left-justified; and between two columns as many
//! blanks as the weightier of them asks -- none for character
//! scalars, one for numbers and character vectors, two for other
//! vectors and enclosed items, three for matrices.

use apl_e95_grid::{gaps, widest};
use apl_e95_value::Array;

use crate::block::{Block, block, justify, texts};

/// A column: each row's lines made the column's width, and its weight.
struct Column {
    cells: Vec<Vec<String>>,
    width: usize,
    weight: usize,
}

/// The lines a nested array displays as.
pub(crate) fn nested(a: &Array, pp: usize) -> Vec<String> {
    let cols = a.shape.last().copied().unwrap_or(1);
    let rows = a.items.len().checked_div(cols).unwrap_or(0);
    let blocks: Vec<Block> = a.items.iter().map(|i| block(i, pp)).collect();
    let columns: Vec<Column> = (0..cols)
        .map(|j| column(&(0..rows).map(|r| &blocks[r * cols + j]).collect::<Vec<_>>()))
        .collect();
    let mut out = Vec::new();
    for r in 0..rows {
        if a.shape.len() > 1 {
            out.extend(std::iter::repeat_n(String::new(), gaps(&a.shape, r)));
        }
        out.extend(row(&columns, r));
    }
    out
}

/// Row `r`'s lines.
fn row(columns: &[Column], r: usize) -> Vec<String> {
    let height = columns
        .iter()
        .map(|c| c.cells[r].len())
        .max()
        .unwrap_or(1)
        .max(1);
    (0..height).map(|k| line(columns, r, k)).collect()
}

/// Line `k` of row `r`: indented one, the columns set apart by the
/// weightier of each pair, and one blank after.
fn line(columns: &[Column], r: usize, k: usize) -> String {
    let mut text = " ".to_string();
    for (j, c) in columns.iter().enumerate() {
        let gap = if j == 0 {
            0
        } else {
            c.weight.max(columns[j - 1].weight)
        };
        text.push_str(&" ".repeat(gap));
        text.push_str(
            c.cells[r]
                .get(k)
                .map_or(&" ".repeat(c.width), String::as_str),
        );
    }
    text + " "
}

/// A column's blocks, its numbers aligned, all made one width.
fn column(blocks: &[&Block]) -> Column {
    let (texts, any_number) = texts(blocks);
    let width = widest(texts.iter().flatten().map(String::as_str));
    let cells = blocks
        .iter()
        .zip(texts)
        .map(|(b, lines)| justify(b, &lines, width, any_number))
        .collect();
    Column {
        cells,
        width,
        weight: blocks.iter().map(|b| b.weight).max().unwrap_or(0),
    }
}
