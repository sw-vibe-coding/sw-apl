//! Format by example: the picture format, across from (E)'s arrays
//! and back.

use apl_e95_picture::picture;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, flat, from_flat};
use apl_value::Data;

/// `l⍕r`, `l` a picture: `r` must be simple real numbers.
///
/// # Errors
/// DOMAIN ERROR for an `r` that is not simple real numbers, and what
/// the picture format refuses.
pub(crate) fn example(l: &Array, r: &Array, fc: &[char; 6]) -> AplResult<Array> {
    let domain = || AplError::new(ErrorKind::Domain);
    let pattern = flat(l).ok_or_else(domain)?;
    let numbers = flat(r)
        .filter(|f| matches!(f.data, Data::Num(_)))
        .ok_or_else(domain)?;
    picture(&pattern, &numbers, &fc[..5]).map(from_flat)
}
