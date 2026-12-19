//! Partition, `L⊂R` and `L⊂[X]R`, as the APL2 Language Reference gives
//! it. Along the last axis of `R`, or axis `X`, each line is cut into
//! vectors: a new one starts wherever an item of `L` is greater than
//! the one before it (the first compared with 0), and the positions
//! where `L` is 0 are left out. A scalar or one-item `L` is extended.
//! The result has `R`'s shape but along that axis, which is as long as
//! the number of vectors; it is one level deeper than `R`, and if it is
//! empty its prototype is `R`'s.

use apl_e95_axis::{axis, integers, relined};
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item};

/// `l⊂r`, or `l⊂[x]r`.
///
/// # Errors
/// RANK ERROR for a scalar `r` or an `l` above rank 1; DOMAIN ERROR for
/// an item of `l` that is not a nonnegative integer; LENGTH ERROR when
/// `l` is neither one item nor as long as the axis; INDEX ERROR for an
/// axis that is not one of `r`'s.
pub fn partition(l: &Array, x: Option<&Array>, r: &Array, io: i64) -> AplResult<Array> {
    let rank = r.shape.len();
    if rank == 0 || l.shape.len() > 1 {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let k = axis(x, rank - 1, rank, io)?;
    let pieces = segments(&marks(l, r.shape[k])?);
    relined(r, k, pieces.len(), &mut |_, line| {
        Ok(pieces
            .iter()
            .map(|p| Item::of(Array::vector(p.iter().map(|&i| line[i].clone()).collect())))
            .collect())
    })
}

/// `l`'s items, one for each of the `n` positions along the axis.
fn marks(l: &Array, n: usize) -> AplResult<Vec<i64>> {
    let m = integers(l)?;
    if m.iter().any(|&v| v < 0) {
        return Err(AplError::new(ErrorKind::Domain));
    }
    match m.len() {
        1 => Ok(vec![m[0]; n]),
        len if len == n => Ok(m),
        _ => Err(AplError::new(ErrorKind::Length)),
    }
}

/// The positions in each vector: a new one where a mark rises, the
/// positions marked 0 in none.
fn segments(marks: &[i64]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut before = 0;
    for (i, &m) in marks.iter().enumerate() {
        if m > before {
            out.push(Vec::new());
        }
        if m != 0
            && let Some(piece) = out.last_mut()
        {
            piece.push(i);
        }
        before = m;
    }
    out
}
