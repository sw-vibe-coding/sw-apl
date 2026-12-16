//! The circle functions `0` to `12`.

use apl_e95_complex::Complex;

use crate::trig::{cos, sin};
use crate::{root, times_i};

/// `k○z` for `k` from 0 to 12.
pub(crate) fn forward(k: i64, z: Complex) -> Complex {
    let one = Complex::new(1.0, 0.0);
    let real = |x: f64| Complex::new(x, 0.0);
    match k {
        0 => root(one - z * z),
        1 => sin(z),
        2 => cos(z),
        3 => sin(z) / cos(z),
        4 => root(one + z * z),
        5 => -times_i(sin(times_i(z))),
        6 => cos(times_i(z)),
        7 => -times_i(sin(times_i(z)) / cos(times_i(z))),
        8 => eight(z),
        9 => real(z.re),
        10 => real(z.abs()),
        11 => real(z.im),
        _ => real(z.arg()),
    }
}

/// `8○z`: `(¯1-z*2)*.5`, its sign chosen so the cuts fall as APL2
/// places them.
pub(crate) fn eight(z: Complex) -> Complex {
    let w = root(Complex::new(-1.0, 0.0) - z * z);
    let (x, y) = (z.re, z.im);
    if (x > 0.0 && y > 0.0) || (x == 0.0 && y > 1.0) || (x < 0.0 && y >= 0.0) {
        w
    } else {
        -w
    }
}
