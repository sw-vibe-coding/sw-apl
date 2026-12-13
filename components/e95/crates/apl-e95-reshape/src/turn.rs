//! Reverse and rotate.

use apl_e95_axis::{axis, integers, relined};
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

/// `⌽r`, `⊖r` or with an axis: the items along the axis in reverse
/// order. `first` is for `⊖`, whose axis is the first.
///
/// # Errors
/// What the axis argument reports.
pub fn reverse(x: Option<&Array>, first: bool, r: &Array, io: i64) -> AplResult<Array> {
    if r.shape.is_empty() {
        return Ok(r.clone());
    }
    let rank = r.shape.len();
    let along = axis(x, if first { 0 } else { rank - 1 }, rank, io)?;
    relined(r, along, r.shape[along], &mut |_, line| {
        Ok(line.iter().rev().cloned().collect())
    })
}

/// `l⌽r`, `l⊖r` or with an axis: each line along the axis rotated left
/// by its count in `l`, a single count for every line.
///
/// # Errors
/// RANK or LENGTH ERROR when `l` is not one count or one for each
/// line, shaped as `r` without the axis; DOMAIN ERROR for a count not
/// a whole number.
pub fn rotate(l: &Array, x: Option<&Array>, first: bool, r: &Array, io: i64) -> AplResult<Array> {
    if r.shape.is_empty() {
        return Ok(r.clone());
    }
    let rank = r.shape.len();
    let along = axis(x, if first { 0 } else { rank - 1 }, rank, io)?;
    let counts = integers(l)?;
    let mut others = r.shape.clone();
    others.remove(along);
    if counts.len() != 1 && l.shape != others {
        let kind = if l.shape.len() == others.len() {
            ErrorKind::Length
        } else {
            ErrorKind::Rank
        };
        return Err(AplError::new(kind));
    }
    relined(r, along, r.shape[along], &mut |p, line| {
        let n = i64::try_from(line.len()).unwrap_or(1).max(1);
        let by = usize::try_from(counts[p.min(counts.len() - 1)].rem_euclid(n)).unwrap_or(0);
        Ok([&line[by.min(line.len())..], &line[..by.min(line.len())]].concat())
    })
}
