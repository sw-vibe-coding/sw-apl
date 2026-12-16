//! Sine and cosine, and the inverse hyperbolic sine and tangent, from
//! which the other functions are made.

use apl_e95_complex::Complex;

use crate::root;

/// Sine: `(SIN X)×COSH Y` and `(COS X)×SINH Y`.
pub(crate) fn sin(z: Complex) -> Complex {
    Complex::new(z.re.sin() * z.im.cosh(), z.re.cos() * z.im.sinh())
}

/// Cosine: `(COS X)×COSH Y` and `-(SIN X)×SINH Y`.
pub(crate) fn cos(z: Complex) -> Complex {
    Complex::new(z.re.cos() * z.im.cosh(), -(z.re.sin() * z.im.sinh()))
}

/// Arcsinh: `⍟Z+(1+Z*2)*.5`, taken from the right half-plane so the
/// sum does not cancel.
pub(crate) fn asinh(z: Complex) -> Complex {
    if z.re < 0.0 {
        return -asinh(-z);
    }
    let one = Complex::new(1.0, 0.0);
    (z + root(one + z * z)).ln()
}

/// Arctanh: `.5×(⍟1+Z)-⍟1-Z`.
pub(crate) fn atanh(z: Complex) -> Complex {
    let one = Complex::new(1.0, 0.0);
    let half = Complex::new(0.5, 0.0);
    half * ((one + z).ln() - (one - z).ln())
}
