//! Disclose with an axis.

use apl_e95_axis::{axes, prototype, shaped};
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

use crate::enclose::permuted;

/// `⊃[x]r`: disclose, the items' axes put where `x` names and `r`'s
/// own axes in the others, in order.
///
/// # Errors
/// RANK ERROR when the items' ranks differ; INDEX ERROR unless `x`
/// names as many axes as the items have.
pub fn disclose(x: &Array, r: &Array, io: i64) -> AplResult<Array> {
    let z = apl_e95_nest::disclose(r)?;
    let outer = r.shape.len();
    let ks = axes(x, z.shape.len(), io)?;
    if ks.len() != z.shape.len() - outer {
        return Err(AplError::new(ErrorKind::Index));
    }
    let mut order = vec![usize::MAX; z.shape.len()];
    for (i, &k) in ks.iter().enumerate() {
        order[k] = outer + i;
    }
    let mut own = 0..outer;
    for o in &mut order {
        if *o == usize::MAX {
            *o = own.next().unwrap_or(0);
        }
    }
    let shape = order.iter().map(|&k| z.shape[k]).collect();
    shaped(shape, permuted(&z, &order), &prototype(&z))
}
