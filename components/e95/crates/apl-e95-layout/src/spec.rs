//! Format by specification: each column of R in a field of a width,
//! its numbers to a precision and aligned on the decimal point.

use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number};

use crate::cell::{Cell, cell, place};

/// `l⍕r`, `l` numbers: a pair, width and precision, for each column,
/// one pair for every column, or a precision alone (width 0). A width
/// of 0 is one more than the column's widest item.
///
/// # Errors
/// DOMAIN ERROR for a width or precision that is not a whole number, a
/// negative width, an item format cannot write, or one too wide for
/// its field when `⎕FC[4]` is 0; LENGTH ERROR for an `l` of another
/// length; RANK ERROR for an `l` above a vector.
pub(crate) fn spec(l: &Array, r: &Array, fc: &[char; 6]) -> AplResult<Array> {
    let cols = r.shape.last().copied().unwrap_or(1);
    let pairs = pairs(l, cols)?;
    let rows = if cols == 0 { 0 } else { r.items.len() / cols };
    let mut fields: Vec<Vec<Vec<char>>> = Vec::with_capacity(cols);
    for (c, &(width, precision)) in pairs.iter().enumerate() {
        let items = (0..rows).map(|i| cell(&r.items[i * cols + c], precision, fc));
        fields.push(column(&items.collect::<AplResult<Vec<_>>>()?, width, fc)?);
    }
    let total: usize = fields.iter().map(|f| f.first().map_or(0, Vec::len)).sum();
    let total = if rows == 0 {
        pairs.iter().map(|p| p.0).sum()
    } else {
        total
    };
    let text = (0..rows).flat_map(|i| fields.iter().flat_map(move |f| f[i].clone()));
    let mut shape = r.shape[..r.shape.len().saturating_sub(1)].to_vec();
    shape.push(total);
    let mut z = Array::new(shape, text.map(Item::Char).collect())?;
    z.proto = Some(Box::new(Item::Char(' '))).filter(|_| z.items.is_empty());
    Ok(z)
}

/// The (width, precision) of each of `cols` columns.
fn pairs(l: &Array, cols: usize) -> AplResult<Vec<(usize, i64)>> {
    let domain = || AplError::new(ErrorKind::Domain);
    if l.shape.len() > 1 {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let whole = |i: &Item| match i {
        Item::Num(n) => match Number::from_f64(n.as_f64()) {
            Number::Int(k) => Ok(k),
            Number::Float(_) => Err(domain()),
        },
        _ => Err(domain()),
    };
    let ns = l.items.iter().map(whole).collect::<AplResult<Vec<i64>>>()?;
    let pair = |w: i64, p: i64| usize::try_from(w).map(|w| (w, p)).map_err(|_| domain());
    match ns.as_slice() {
        [p] => Ok(vec![(0, *p); cols]),
        [w, p] => Ok(vec![pair(*w, *p)?; cols]),
        many if many.len() == 2 * cols => many.chunks(2).map(|c| pair(c[0], c[1])).collect(),
        _ => Err(AplError::new(ErrorKind::Length)),
    }
}

/// One column's cells, each in a field `width` wide, or one more than
/// its widest when `width` is 0. Numbers line up on the point and the
/// column is right-justified; a column of characters only is
/// left-justified.
fn column(cells: &[Cell], width: usize, fc: &[char; 6]) -> AplResult<Vec<Vec<char>>> {
    let (left, right, text) = extent(cells);
    let width = if width == 0 {
        (left + right).max(text) + 1
    } else {
        width
    };
    let words = cells.iter().all(|c| matches!(c, Cell::Text(_)));
    let aligned = |c: &Cell| match c {
        Cell::Num(s, p) => {
            let mut v = vec![' '; left - p];
            v.extend(s);
            v.resize(left + right, ' ');
            if v.len() > width { s.clone() } else { v }
        }
        Cell::Text(s) => s.clone(),
    };
    cells
        .iter()
        .map(|c| place(&aligned(c), width, words, fc))
        .collect()
}

/// How far a column's numbers reach before their points and after,
/// and its widest characters.
fn extent(cells: &[Cell]) -> (usize, usize, usize) {
    let (mut left, mut right, mut text) = (0, 0, 0);
    for c in cells {
        match c {
            Cell::Num(s, p) => (left, right) = (left.max(*p), right.max(s.len() - p)),
            Cell::Text(s) => text = text.max(s.len()),
        }
    }
    (left, right, text)
}
