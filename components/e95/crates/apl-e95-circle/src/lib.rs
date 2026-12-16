//! (E) '95's circle functions `L○R` for `L` from `¯12` to `12` on a
//! complex `R`, by the formulas of APL2's Language Reference (Figure
//! 18): the circular, hyperbolic and Pythagorean functions and their
//! inverses, and the complex number functions -- real and imaginary
//! parts, magnitude, phase, and their inverses.

mod forward;
mod inverse;
mod trig;

use apl_e95_complex::Complex;

/// `k○z`, or `None` when `k` is not an integer from `¯12` to `12`.
#[must_use]
pub fn circle(k: i64, z: Complex) -> Option<Complex> {
    match k {
        0..=12 => Some(forward::forward(k, z)),
        -12..=-1 => Some(inverse::inverse(-k, z)),
        _ => None,
    }
}

/// The principal square root, the root with the smallest angle.
pub(crate) fn root(z: Complex) -> Complex {
    z.pow(Complex::new(0.5, 0.0))
        .unwrap_or(Complex::new(0.0, 0.0))
}

/// `0J1×z`.
pub(crate) fn times_i(z: Complex) -> Complex {
    Complex::new(-z.im, z.re)
}
