//! The text an execute is given.

use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item};

/// `r` as text: a simple character scalar or vector; an empty array of
/// any kind is the empty statement.
///
/// # Errors
/// RANK ERROR above rank 1; DOMAIN ERROR for an item not a character.
pub(crate) fn text(r: &Array) -> AplResult<String> {
    if r.shape.len() > 1 {
        return Err(AplError::new(ErrorKind::Rank));
    }
    r.items
        .iter()
        .map(|i| match i {
            Item::Char(c) => Ok(*c),
            _ => Err(AplError::new(ErrorKind::Domain)),
        })
        .collect()
}
