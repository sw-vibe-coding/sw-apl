//! Dyadic format `L⍕R` (APL2 Language Reference, chapter 5, "Format by
//! Example" and "Format by Specification"), under the format control
//! `⎕FC` (chapter 6). A character `L` is a picture: the numbers of R
//! laid out in its fields (`apl-e95-picture`). A numeric `L` gives
//! each column of R a width and a precision: decimal places, or digits
//! in scaled form.

mod cell;
mod example;
mod spec;

use apl_e95_value::{AplResult, Array, chars};

/// `⎕FC` in a clear workspace: the decimal point, the thousands mark,
/// the fill of an 8, the overflow fill (0: DOMAIN ERROR instead), the
/// character printed as a blank, and the negative sign.
pub const CLEAR: &str = ".,*0_¯";

/// `l⍕r` under the format control `fc`, the first six characters of
/// which are read and any missing are the clear workspace's.
///
/// # Errors
/// DOMAIN, LENGTH or RANK ERROR for arguments format refuses; DOMAIN
/// ERROR for a number too wide for its field when `⎕FC[4]` is 0.
pub fn dyadic(l: &Array, r: &Array, fc: &[char]) -> AplResult<Array> {
    let fc = controls(fc);
    let picture = chars(l).is_some() && !l.items.is_empty();
    if picture {
        example::example(l, r, &fc)
    } else {
        spec::spec(l, r, &fc)
    }
}

/// The six characters of the format control, the clear workspace's
/// where `fc` is short.
fn controls(fc: &[char]) -> [char; 6] {
    let mut out = ['.', ',', '*', '0', '_', '¯'];
    for (slot, c) in out.iter_mut().zip(fc) {
        *slot = *c;
    }
    out
}
