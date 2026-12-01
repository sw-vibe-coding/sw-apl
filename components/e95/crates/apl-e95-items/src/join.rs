//! Catenate.

use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item};

/// `l,r` along the last axis: vectors joined; arrays of one rank and
/// the same leading axes joined row by row, a scalar extended.
///
/// # Errors
/// RANK or LENGTH ERROR when they do not fit together.
pub fn catenate(l: &Array, r: &Array) -> AplResult<Array> {
    if l.shape.len() <= 1 && r.shape.len() <= 1 {
        return Ok(Array::vector([l.items.clone(), r.items.clone()].concat()));
    }
    let longer = if l.shape.len() >= r.shape.len() {
        &l.shape
    } else {
        &r.shape
    };
    let lead = longer[..longer.len() - 1].to_vec();
    let fits = |a: &Array| {
        a.shape.is_empty() || (a.shape.len() == lead.len() + 1 && a.shape[..lead.len()] == *lead)
    };
    if !fits(l) || !fits(r) {
        let kind = if l.shape.len() == r.shape.len() {
            ErrorKind::Length
        } else {
            ErrorKind::Rank
        };
        return Err(AplError::new(kind));
    }
    joined(l, r, lead)
}

/// Row by row, `l`'s row then `r`'s, under leading axes `lead`.
fn joined(l: &Array, r: &Array, lead: Vec<usize>) -> AplResult<Array> {
    let rows: usize = lead.iter().product();
    let width = |a: &Array| {
        if a.shape.is_empty() {
            1
        } else {
            a.items.len() / rows.max(1)
        }
    };
    let (wl, wr) = (width(l), width(r));
    let cell =
        |a: &Array, k: usize| -> Item { a.items[if a.shape.is_empty() { 0 } else { k }].clone() };
    let mut items = Vec::new();
    for row in 0..rows {
        items.extend((0..wl).map(|j| cell(l, row * wl + j)));
        items.extend((0..wr).map(|j| cell(r, row * wr + j)));
    }
    Array::new([lead, vec![wl + wr]].concat(), items)
}
