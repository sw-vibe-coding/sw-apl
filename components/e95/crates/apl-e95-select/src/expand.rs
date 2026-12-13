//! Expand.

use apl_e95_axis::{integers, prototype, relined};
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item};

use crate::replicate::along;

/// `l\r`, `l⍀r` or with an axis: along the axis, an item of `r` for
/// each 1 in `l` and the prototype for each 0. `first` is for `⍀`.
///
/// # Errors
/// RANK ERROR for `l` of rank above 1; DOMAIN ERROR for an item of `l`
/// not 0 or 1; LENGTH ERROR when its ones do not match the axis.
pub fn expand(l: &Array, x: Option<&Array>, first: bool, r: &Array, io: i64) -> AplResult<Array> {
    if l.shape.len() > 1 {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let mask = integers(l)?;
    if mask.iter().any(|&b| b != 0 && b != 1) {
        return Err(AplError::new(ErrorKind::Domain));
    }
    let (along, r) = along(x, first, r, io)?;
    let ones = mask.iter().filter(|&&b| b == 1).count();
    if r.shape[along] != ones && !(r.shape[along] == 1 && ones > 0) {
        return Err(AplError::new(ErrorKind::Length));
    }
    let proto = prototype(&r);
    relined(&r, along, mask.len(), &mut |_, line| {
        Ok(spread(&mask, line, &proto))
    })
}

/// One line expanded: its items where `mask` has ones, `proto` where
/// it has zeros; a line of one item gives it to every one.
fn spread(mask: &[i64], line: &[Item], proto: &Item) -> Vec<Item> {
    let mut next = 0;
    mask.iter()
        .map(|&b| {
            let item = if b == 1 {
                line[next.min(line.len() - 1)].clone()
            } else {
                proto.clone()
            };
            next += usize::from(b == 1 && line.len() > 1);
            item
        })
        .collect()
}
