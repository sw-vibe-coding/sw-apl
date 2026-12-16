//! The circle functions `¯1` to `¯12`.

use apl_e95_complex::Complex;

use crate::forward::eight;
use crate::trig::{asinh, atanh};
use crate::{root, times_i};

/// `(-k)○z` for `k` from 1 to 12.
pub(crate) fn inverse(k: i64, z: Complex) -> Complex {
    let asin = |z: Complex| -times_i(asinh(times_i(z)));
    match k {
        1 => asin(z),
        2 => Complex::new(std::f64::consts::FRAC_PI_2, 0.0) - asin(z),
        3 => -times_i(atanh(times_i(z))),
        4 => four(z),
        5 => asinh(z),
        6 => (z + four(z)).ln(),
        7 => atanh(z),
        8 => -eight(z),
        9 => z,
        10 => z.conj(),
        11 => times_i(z),
        _ => times_i(z).exp(),
    }
}

/// `¯4○z`: `(¯1+z*2)*.5`, negated off the right half-plane but for
/// the real interval from `¯1` to 0.
fn four(z: Complex) -> Complex {
    let w = root(Complex::new(-1.0, 0.0) + z * z);
    if z.re >= 0.0 || (z.re > -1.0 && z.im == 0.0) {
        w
    } else {
        -w
    }
}
