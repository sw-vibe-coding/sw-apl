//! Floor, ceiling and residue on complex numbers, as the APL2 Language
//! Reference gives them, and factorial and binomial by the gamma
//! function.
//!
//! The floor of `A+0J1×B` is the lattice point at the corner of the
//! rectangle it falls in: with `a` and `b` the floors of `A` and `B`
//! and `x` and `y` the fractions left over, `a+0J1×b` when `x+y` is
//! less than 1, else one more in the real part when `x` is at least
//! `y`, or in the imaginary part when it is not.

mod gamma;

use apl_e95_complex::Complex;

pub use gamma::{binomial, factorial};

/// `⌊z`, the sum of the fractions compared with 1 within `ct`.
#[must_use]
pub fn floor(z: Complex, ct: f64) -> Complex {
    let (re, im) = (z.re.floor(), z.im.floor());
    let (dx, dy) = (z.re - re, z.im - im);
    if dx + dy < 1.0 - ct {
        Complex::new(re, im)
    } else if dx >= dy {
        Complex::new(re + 1.0, im)
    } else {
        Complex::new(re, im + 1.0)
    }
}

/// `⌈z`, the negative of the floor of the negative.
#[must_use]
pub fn ceiling(z: Complex, ct: f64) -> Complex {
    -floor(-z, ct)
}

/// `l|r`: `r` less `l` times the floor of `r÷l`, the floor with no
/// tolerance; `r` when `l` is 0.
#[must_use]
pub fn residue(l: Complex, r: Complex) -> Complex {
    if l == Complex::new(0.0, 0.0) {
        return r;
    }
    r - l * floor(r / l, 0.0)
}
