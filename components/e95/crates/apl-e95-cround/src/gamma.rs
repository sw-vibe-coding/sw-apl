//! The gamma function on complex numbers, by Lanczos's approximation
//! (g 7, nine terms) and, left of one half, Euler's reflection.

use std::f64::consts::PI;

use apl_e95_complex::Complex;

/// Lanczos's coefficients for g 7.
const TERMS: [f64; 9] = [
    0.999_999_999_999_809_9,
    676.520_368_121_885_1,
    -1_259.139_216_722_402_8,
    771.323_428_777_653_1,
    -176.615_029_162_140_6,
    12.507_343_278_686_905,
    -0.138_571_095_265_720_12,
    9.984_369_578_019_572e-6,
    1.505_632_735_149_311_6e-7,
];

/// Γ(z), or `None` at a pole: 0 or a negative integer.
fn gamma(z: Complex) -> Option<Complex> {
    let real = |r: f64| Complex::new(r, 0.0);
    if z.im == 0.0 && z.re <= 0.0 && z.re.fract() == 0.0 {
        return None;
    }
    if z.re < 0.5 {
        let sin = apl_e95_circle::circle(1, real(PI) * z)?;
        return Some(real(PI) / (sin * gamma(real(1.0) - z)?));
    }
    let z = z - real(1.0);
    let (mut sum, mut k) = (real(TERMS[0]), 0.0);
    for term in &TERMS[1..] {
        k += 1.0;
        sum = sum + real(*term) / (z + real(k));
    }
    let t = z + real(7.5);
    Some(real((2.0 * PI).sqrt()) * t.pow(z + real(0.5))? * (-t).exp() * sum)
}

/// `!z`, the gamma function of `z+1`; `None` for a negative integer.
#[must_use]
pub fn factorial(z: Complex) -> Option<Complex> {
    gamma(z + Complex::new(1.0, 0.0))
}

/// `l!r`, `(!r)÷(!l)×!r-l`: 0 when a factorial below the line is
/// infinite, `None` when the one above it is.
#[must_use]
pub fn binomial(l: Complex, r: Complex) -> Option<Complex> {
    let top = factorial(r)?;
    match (factorial(l), factorial(r - l)) {
        (Some(a), Some(b)) => Some(top / (a * b)),
        _ => Some(Complex::new(0.0, 0.0)),
    }
}
