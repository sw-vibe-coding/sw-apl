//! Transpose.

use apl_e95_axis::{integers, prototype, shaped};
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

/// `⍉r`, the axes reversed, or `l⍉r`, axis `i` of `r` made axis
/// `l[i]` of the result; axes made one take the diagonal.
///
/// # Errors
/// RANK ERROR for `l` of rank above 1; LENGTH ERROR unless it has an
/// item for each axis; INDEX or DOMAIN ERROR when its items are not
/// the result's axes, each at least once.
pub fn transpose(l: Option<&Array>, r: &Array, io: i64) -> AplResult<Array> {
    let rank = r.shape.len();
    let to = match l {
        None => (0..rank).rev().collect(),
        Some(l) => targets(l, rank, io)?,
    };
    let shape: Vec<usize> = (0..to.iter().max().map_or(0, |m| m + 1))
        .map(|j| {
            to.iter()
                .zip(&r.shape)
                .filter(|(t, _)| **t == j)
                .map(|(_, n)| *n)
                .min()
                .unwrap_or(0)
        })
        .collect();
    let count: usize = shape.iter().product();
    let items = (0..count)
        .map(|z| r.items[place(z, &shape, &to, &r.shape)].clone())
        .collect();
    shaped(shape, items, &prototype(r))
}

/// Which result axis each of `r`'s goes to.
///
/// # Errors
/// As for transpose.
fn targets(l: &Array, rank: usize, io: i64) -> AplResult<Vec<usize>> {
    if l.shape.len() > 1 {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let to = integers(l)?
        .iter()
        .map(|&k| usize::try_from(k - io).map_err(|_| AplError::new(ErrorKind::Index)))
        .collect::<AplResult<Vec<usize>>>()?;
    if to.len() != rank {
        return Err(AplError::new(ErrorKind::Length));
    }
    let top = to.iter().max().map_or(0, |m| m + 1);
    if (0..top).all(|j| to.contains(&j)) {
        Ok(to)
    } else {
        Err(AplError::new(ErrorKind::Domain))
    }
}

/// Where in `r`, of shape `from`, the result's item `z` comes from.
fn place(mut z: usize, shape: &[usize], to: &[usize], from: &[usize]) -> usize {
    let mut at = vec![0; shape.len()];
    for (k, &n) in shape.iter().enumerate().rev() {
        at[k] = z % n;
        z /= n;
    }
    to.iter().zip(from).fold(0, |o, (&t, &n)| o * n + at[t])
}
