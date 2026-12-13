//! Take and drop.

use apl_e95_value::{AplResult, Array, Item};

use crate::sweep::{Count, counted, swept};

/// `l↑r` or `l↑[x]r`: along each axis, the first `l` items, or for a
/// negative count the last, filled out with `r`'s prototype.
///
/// # Errors
/// RANK, LENGTH or DOMAIN ERROR for counts that do not fit `r`; what
/// the axis argument reports.
pub fn take(l: &Array, x: Option<&Array>, r: &Array, io: i64) -> AplResult<Array> {
    let (counts, ks, r) = counted(l, x, r, io)?;
    let count = Count {
        length: |_, c| usize::try_from(c.unsigned_abs()).unwrap_or(usize::MAX),
        line: cut,
    };
    swept(&counts, &ks, r, &count)
}

/// `l↓r` or `l↓[x]r`: along each axis, all but the first `l` items, or
/// for a negative count all but the last.
///
/// # Errors
/// As for take.
pub fn drop(l: &Array, x: Option<&Array>, r: &Array, io: i64) -> AplResult<Array> {
    let (counts, ks, r) = counted(l, x, r, io)?;
    let count = Count {
        length: |n, c| n.saturating_sub(usize::try_from(c.unsigned_abs()).unwrap_or(usize::MAX)),
        line: skip,
    };
    swept(&counts, &ks, r, &count)
}

/// One line taken: `c` items from its start, or from its end when `c`
/// is negative, `proto` where it runs out.
fn cut(line: &[Item], c: i64, proto: &Item) -> Vec<Item> {
    let want = usize::try_from(c.unsigned_abs()).unwrap_or(usize::MAX);
    let have = line.len();
    let pad = vec![proto.clone(); want.saturating_sub(have)];
    if c >= 0 {
        [&line[..want.min(have)], &pad[..]].concat()
    } else {
        [&pad[..], &line[have - want.min(have)..]].concat()
    }
}

/// One line dropped from: `c` items off its start, or off its end when
/// `c` is negative.
fn skip(line: &[Item], c: i64, _proto: &Item) -> Vec<Item> {
    let n = usize::try_from(c.unsigned_abs())
        .unwrap_or(usize::MAX)
        .min(line.len());
    if c >= 0 {
        line[n..].to_vec()
    } else {
        line[..line.len() - n].to_vec()
    }
}
