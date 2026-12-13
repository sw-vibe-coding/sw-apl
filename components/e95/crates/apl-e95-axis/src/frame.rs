//! An array seen along one of its axes: a line for every position of
//! the axes before it by every position of the axes after it.

use apl_e95_value::{AplResult, Array, Item};

use crate::proto::{prototype, shaped};

/// What makes a new line from a line and its place among the lines.
pub type Liner<'a> = dyn FnMut(usize, &[Item]) -> AplResult<Vec<Item>> + 'a;

/// How many positions the axes before axis `k` of `shape` have, its
/// length, and how many the axes after it have.
#[must_use]
pub fn split(shape: &[usize], k: usize) -> (usize, usize, usize) {
    (
        shape[..k].iter().product(),
        shape[k],
        shape[k + 1..].iter().product(),
    )
}

/// The lines along axis `k` of `a`.
#[must_use]
pub fn lines(a: &Array, k: usize) -> Vec<Vec<Item>> {
    let (lead, n, trail) = split(&a.shape, k);
    (0..lead)
        .flat_map(|i| (0..trail).map(move |t| (i, t)))
        .map(|(i, t)| {
            (0..n)
                .map(|j| a.items[(i * n + j) * trail + t].clone())
                .collect()
        })
        .collect()
}

/// Lines of `n` items put back along axis `k` of `shape`, whose `k`th
/// length becomes `n`; `proto` is the prototype if there are none.
///
/// # Errors
/// LENGTH ERROR when a line is not `n` long.
pub fn unlines(
    shape: &[usize],
    k: usize,
    n: usize,
    lines: &[Vec<Item>],
    proto: &Item,
) -> AplResult<Array> {
    let mut shape = shape.to_vec();
    shape[k] = n;
    let (lead, _, trail) = split(&shape, k);
    let mut items = Vec::with_capacity(lead * n * trail);
    for i in 0..lead {
        for j in 0..n {
            for t in 0..trail {
                items.extend(lines[i * trail + t].get(j).cloned());
            }
        }
    }
    shaped(shape, items, proto)
}

/// `a` with each line along axis `k` made `n` items by `f`, which is
/// given the line's place among the lines and the line.
///
/// # Errors
/// What `f` reports; LENGTH ERROR when it gives a line not `n` long.
pub fn relined(a: &Array, k: usize, n: usize, f: &mut Liner) -> AplResult<Array> {
    let new: Vec<Vec<Item>> = lines(a, k)
        .iter()
        .enumerate()
        .map(|(p, l)| f(p, l))
        .collect::<AplResult<_>>()?;
    unlines(&a.shape, k, n, &new, &prototype(a))
}
