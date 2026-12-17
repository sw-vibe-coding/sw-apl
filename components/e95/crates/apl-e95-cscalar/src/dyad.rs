//! The dyadic scalar functions on complex numbers.

use apl_e95_value::{AplResult, Complex, Item, Number};

use crate::{domain, item, number};

/// `x g y` for numbers, real or not: add, subtract, multiply, divide,
/// power, logarithm, the circle functions, residue, binomial, and
/// equal and not equal within comparison tolerance `ct`.
///
/// # Errors
/// DOMAIN ERROR for a function on real numbers alone, a binomial
/// whose right factorial is of a negative integer, a division by 0 but
/// of 0, 0 to a power that is not a nonnegative real, a
/// logarithm of or to base 0 or to base 1, a circle function's left
/// argument not an integer from `¯12` to `12`, or an argument not a
/// number.
pub fn dyadic(g: char, left: &Item, right: &Item, ct: f64) -> AplResult<Item> {
    let (a, b) = (number(left)?, number(right)?);
    let zero = Complex::new(0.0, 0.0);
    let one = Complex::new(1.0, 0.0);
    let truth = |t: bool| Item::Num(Number::Int(i64::from(t)));
    Ok(match g {
        '+' => item(a + b),
        '-' => item(a - b),
        '×' => item(a * b),
        '÷' if b != zero => item(a / b),
        '÷' if a == zero => item(one),
        '*' => item(a.pow(b).ok_or_else(domain)?),
        '⍟' if a != zero && b != zero && a != one => item(b.ln() / a.ln()),
        '○' => item(circle(a, b).ok_or_else(domain)?),
        '|' => item(apl_e95_cround::residue(a, b)),
        '!' => item(apl_e95_cround::binomial(a, b).ok_or_else(domain)?),
        '=' => truth(a.near(b, ct)),
        '≠' => truth(!a.near(b, ct)),
        _ => return Err(domain()),
    })
}

/// `k○z` for a real integer `k`.
fn circle(k: Complex, z: Complex) -> Option<Complex> {
    if k.im != 0.0 || k.re.fract() != 0.0 {
        return None;
    }
    let n = (-12_i32..=12).find(|&n| (f64::from(n) - k.re).abs() < 0.5)?;
    apl_e95_circle::circle(i64::from(n), z)
}
