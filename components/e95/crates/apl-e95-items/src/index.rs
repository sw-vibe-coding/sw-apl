//! Indexing any array.

use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number};

/// `a[i;j;...]`, an elided list taking every position along its axis.
/// The result's shape is the index lists' shapes joined.
///
/// # Errors
/// RANK ERROR for the wrong number of lists; INDEX ERROR for a
/// position outside the axis; DOMAIN ERROR for one not an integer.
pub fn index(a: &Array, lists: &[Option<Array>], io: i64) -> AplResult<Array> {
    if lists.len() != a.shape.len() {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let mut shape = Vec::new();
    let mut picks: Vec<Vec<usize>> = Vec::new();
    for (list, &n) in lists.iter().zip(&a.shape) {
        let (s, p) = positions(list.as_ref(), n, io)?;
        shape.extend(s);
        picks.push(p);
    }
    let mut offsets = vec![0usize];
    for (p, &n) in picks.iter().zip(&a.shape) {
        offsets = offsets
            .iter()
            .flat_map(|o| p.iter().map(move |k| o * n + k))
            .collect();
    }
    Array::new(shape, offsets.iter().map(|&o| a.items[o].clone()).collect())
}

/// One list's shape and its positions along an axis of length `n`.
fn positions(list: Option<&Array>, n: usize, io: i64) -> AplResult<(Vec<usize>, Vec<usize>)> {
    let Some(list) = list else {
        return Ok((vec![n], (0..n).collect()));
    };
    let picks = list
        .items
        .iter()
        .map(|i| match i {
            Item::Num(Number::Int(k)) => usize::try_from(k - io)
                .ok()
                .filter(|&k| k < n)
                .ok_or_else(|| AplError::new(ErrorKind::Index)),
            _ => Err(AplError::new(ErrorKind::Domain)),
        })
        .collect::<AplResult<_>>()?;
    Ok((list.shape.clone(), picks))
}
