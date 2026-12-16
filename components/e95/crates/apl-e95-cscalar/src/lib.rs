//! (E) '95's scalar functions on complex numbers: the arithmetic
//! functions, power and logarithm, the circle functions, and equal and
//! not equal. They serve when an argument is nonreal, and when a real
//! argument gives a nonreal result, as a root or a logarithm of a
//! negative number does. Order -- less, floor, grade -- is for real
//! numbers alone: a nonreal argument is a DOMAIN ERROR.

mod dyad;
mod monad;

use apl_e95_value::{AplError, AplResult, Complex, ErrorKind, Item, Number};

pub use dyad::dyadic;
pub use monad::monadic;

/// The functions that can take a real argument out of the reals.
pub const LEAVES: &str = "*⍟○";

/// `z` as an item: real when its imaginary part is 0.
#[must_use]
pub fn item(z: Complex) -> Item {
    if z.im == 0.0 {
        Item::Num(Number::from_f64(z.re + 0.0))
    } else {
        Item::Cplx(z)
    }
}

/// The number `i` is, or a DOMAIN ERROR for a character or an array.
pub(crate) fn number(i: &Item) -> AplResult<Complex> {
    i.complex().ok_or_else(domain)
}

/// A DOMAIN ERROR.
pub(crate) fn domain() -> AplError {
    AplError::new(ErrorKind::Domain)
}
