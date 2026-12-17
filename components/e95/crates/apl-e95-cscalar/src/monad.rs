//! The monadic scalar functions on a complex number.

use apl_e95_value::{AplResult, Complex, Item};

use crate::{domain, item, number};

/// `g x` for a number `x`, real or not: conjugate, negative,
/// direction, reciprocal, magnitude, exponential, natural logarithm,
/// pi times, floor and ceiling within comparison tolerance `ct`, and
/// factorial.
///
/// # Errors
/// DOMAIN ERROR for a function on real numbers alone, the reciprocal
/// or the logarithm of 0, the factorial of a negative integer, or `x`
/// not a number.
pub fn monadic(g: char, x: &Item, ct: f64) -> AplResult<Item> {
    let z = number(x)?;
    let zero = z == Complex::new(0.0, 0.0);
    let real = |r: f64| Complex::new(r, 0.0);
    Ok(item(match g {
        '+' => z.conj(),
        '-' => -z,
        '×' if zero => z,
        '×' => z / real(z.abs()),
        '÷' if !zero => real(1.0) / z,
        '|' => real(z.abs()),
        '*' => z.exp(),
        '⍟' if !zero => z.ln(),
        '○' => real(std::f64::consts::PI) * z,
        '⌊' => apl_e95_cround::floor(z, ct),
        '⌈' => apl_e95_cround::ceiling(z, ct),
        '!' => apl_e95_cround::factorial(z).ok_or_else(domain)?,
        _ => return Err(domain()),
    }))
}
