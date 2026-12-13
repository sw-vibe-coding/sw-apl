//! A count for each axis, applied an axis at a time.

use apl_e95_axis::{axes, integers, lines, prototype, unlines};
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item};

/// What one axis's count does to a line: its new length, then the
/// line made that long.
pub(crate) struct Count {
    pub length: fn(usize, i64) -> usize,
    pub line: fn(&[Item], i64, &Item) -> Vec<Item>,
}

/// The counts in `l`, the axes they are for, and `r`, a scalar made an
/// array of ones of the counts' rank.
///
/// # Errors
/// RANK ERROR for `l` of rank above 1; LENGTH ERROR when the counts do
/// not match the axes; what the axis argument reports.
pub(crate) fn counted(
    l: &Array,
    x: Option<&Array>,
    r: &Array,
    io: i64,
) -> AplResult<(Vec<i64>, Vec<usize>, Array)> {
    if l.shape.len() > 1 {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let counts = integers(l)?;
    let mut r = r.clone();
    if r.shape.is_empty() && x.is_none() {
        r.shape = vec![1; counts.len()];
    }
    let ks = match x {
        Some(x) => axes(x, r.shape.len(), io)?,
        None => (0..r.shape.len()).collect(),
    };
    if ks.len() == counts.len() {
        Ok((counts, ks, r))
    } else {
        Err(AplError::new(ErrorKind::Length))
    }
}

/// `r` with each count applied along its axis.
///
/// # Errors
/// None arise; LENGTH ERROR is kept for a line `count` makes wrongly.
pub(crate) fn swept(counts: &[i64], ks: &[usize], r: Array, count: &Count) -> AplResult<Array> {
    let proto = prototype(&r);
    let mut a = r;
    for (&c, &k) in counts.iter().zip(ks) {
        let n = (count.length)(a.shape[k], c);
        let new: Vec<Vec<Item>> = lines(&a, k)
            .iter()
            .map(|line| (count.line)(line, c, &proto))
            .collect();
        a = unlines(&a.shape, k, n, &new, &proto)?;
    }
    Ok(a)
}
