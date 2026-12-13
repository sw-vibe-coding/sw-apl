//! Replicate, and compress, which is replicate with zeros and ones.

use apl_e95_axis::{axis, integers, prototype, relined};
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item};

/// `l/r`, `l⌿r` or with an axis: each item along the axis repeated as
/// often as its count in `l`, a negative count putting in that many
/// fill items instead of taking one. `first` is for `⌿`.
///
/// # Errors
/// RANK ERROR for `l` of rank above 1; LENGTH ERROR when its counts of
/// 0 and above do not match the axis; DOMAIN ERROR for a count not a
/// whole number.
pub fn replicate(
    l: &Array,
    x: Option<&Array>,
    first: bool,
    r: &Array,
    io: i64,
) -> AplResult<Array> {
    if l.shape.len() > 1 {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let (along, r) = along(x, first, r, io)?;
    let (counts, r) = widened(integers(l)?, along, r)?;
    let n = counts
        .iter()
        .map(|c| usize::try_from(c.unsigned_abs()).unwrap_or(0))
        .sum();
    let proto = prototype(&r);
    relined(&r, along, n, &mut |_, line| {
        Ok(repeated(&counts, line, &proto))
    })
}

/// The axis a replicate or an expand works along, the last or with
/// `first` the first, and `r`, a scalar made a vector.
///
/// # Errors
/// What the axis argument reports.
pub(crate) fn along(
    x: Option<&Array>,
    first: bool,
    r: &Array,
    io: i64,
) -> AplResult<(usize, Array)> {
    let mut r = r.clone();
    if r.shape.is_empty() {
        r.shape = vec![1];
    }
    let rank = r.shape.len();
    Ok((axis(x, if first { 0 } else { rank - 1 }, rank, io)?, r))
}

/// A single count made one for each item along axis `k`, and an axis
/// of one item made as long as the counts that take one.
///
/// # Errors
/// LENGTH ERROR when they still do not match.
fn widened(counts: Vec<i64>, k: usize, r: Array) -> AplResult<(Vec<i64>, Array)> {
    let counts = if counts.len() == 1 {
        vec![counts[0]; r.shape[k]]
    } else {
        counts
    };
    let taking = counts.iter().filter(|&&c| c >= 0).count();
    let r = if r.shape[k] == 1 && taking != 1 {
        relined(&r, k, taking, &mut |_, line| {
            Ok(vec![line[0].clone(); taking])
        })?
    } else {
        r
    };
    if taking == r.shape[k] {
        Ok((counts, r))
    } else {
        Err(AplError::new(ErrorKind::Length))
    }
}

/// One line replicated, `proto` for a negative count.
fn repeated(counts: &[i64], line: &[Item], proto: &Item) -> Vec<Item> {
    let mut out = Vec::new();
    let mut next = line.iter();
    for &c in counts {
        let times = usize::try_from(c.unsigned_abs()).unwrap_or(0);
        let item = if c >= 0 {
            next.next().cloned()
        } else {
            Some(proto.clone())
        };
        out.extend(item.into_iter().flat_map(|i| std::iter::repeat_n(i, times)));
    }
    out
}
