//! An axis on a dyadic scalar function.

use apl_e95_axis::axes;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

/// `l` and `r` for `l f[x] r`, the one of lower rank made the shape of
/// the other, its axes laid along the axes `x` names.
///
/// # Errors
/// LENGTH ERROR when its axes are not as long as those named; INDEX
/// ERROR unless `x` names one axis for each of its own.
pub fn stretch(l: &Array, x: &Array, r: &Array, io: i64) -> AplResult<(Array, Array)> {
    let low_left = l.shape.len() <= r.shape.len();
    let (low, high) = if low_left { (l, r) } else { (r, l) };
    let ks = axes(x, high.shape.len(), io)?;
    if ks.len() != low.shape.len() {
        return Err(AplError::new(ErrorKind::Index));
    }
    if ks.iter().zip(&low.shape).any(|(&k, &n)| high.shape[k] != n) {
        return Err(AplError::new(ErrorKind::Length));
    }
    let count: usize = high.shape.iter().product();
    let items = (0..count)
        .map(|z| low.items[source(z, &high.shape, &ks, &low.shape)].clone())
        .collect();
    let wide = Array::new(high.shape.clone(), items)?;
    Ok(if low_left {
        (wide, r.clone())
    } else {
        (l.clone(), wide)
    })
}

/// Which item of the lower-rank argument goes with item `z` of the
/// other, whose shape is `high`: its axes are `ks` of `high`'s.
fn source(z: usize, high: &[usize], ks: &[usize], low: &[usize]) -> usize {
    let mut at = vec![0; high.len()];
    let mut rest = z;
    for (k, &n) in high.iter().enumerate().rev() {
        at[k] = rest % n;
        rest /= n;
    }
    ks.iter().zip(low).fold(0, |o, (&k, &n)| o * n + at[k])
}
