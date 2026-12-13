//! Enclose with an axis.

use apl_e95_axis::{axes, fill, prototype, shaped};
use apl_e95_value::{AplResult, Array, Item};

/// `⊂[x]r`: an array over `r`'s other axes whose items are the
/// subarrays along the axes `x` names, those axes in `x`'s order.
///
/// # Errors
/// What the axis argument reports.
pub fn enclose(x: &Array, r: &Array, io: i64) -> AplResult<Array> {
    let rank = r.shape.len();
    let ks = axes(x, rank, io)?;
    let others: Vec<usize> = (0..rank).filter(|k| !ks.contains(k)).collect();
    let moved = permuted(r, &[others.clone(), ks.clone()].concat());
    let inner: Vec<usize> = ks.iter().map(|&k| r.shape[k]).collect();
    let outer: Vec<usize> = others.iter().map(|&k| r.shape[k]).collect();
    let size: usize = inner.iter().product();
    let proto = prototype(r);
    let items = moved
        .chunks(size.max(1))
        .take(outer.iter().product())
        .map(|c| shaped(inner.clone(), c[..size].to_vec(), &proto).map(Item::of))
        .collect::<AplResult<Vec<Item>>>()?;
    let empty = shaped(inner.clone(), vec![proto.clone(); size], &proto).map(Item::of)?;
    shaped(outer, items, &fill(&empty))
}

/// `a`'s items with its axes in the order `order` gives: the result's
/// axis `j` is `a`'s axis `order[j]`.
#[must_use]
pub fn permuted(a: &Array, order: &[usize]) -> Vec<Item> {
    let shape: Vec<usize> = order.iter().map(|&k| a.shape[k]).collect();
    let mut stride = vec![1; a.shape.len()];
    for k in (0..a.shape.len().saturating_sub(1)).rev() {
        stride[k] = stride[k + 1] * a.shape[k + 1];
    }
    (0..shape.iter().product::<usize>())
        .map(|mut z| {
            let mut offset = 0;
            for (j, &n) in shape.iter().enumerate().rev() {
                offset += (z % n) * stride[order[j]];
                z /= n;
            }
            a.items[offset].clone()
        })
        .collect()
}
