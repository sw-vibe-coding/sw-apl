//! Encode with complex numbers.

use apl_e95_cround::residue;
use apl_e95_cscalar::item;
use apl_e95_value::{AplResult, Array, Complex};

use crate::numbers;

/// `l⊤r`: each item of `r` in the radices of each column of `l`.
///
/// # Errors
/// DOMAIN ERROR for an item not a number.
pub fn encode(l: &Array, r: &Array) -> AplResult<Array> {
    let (lx, rx) = (numbers(l)?, numbers(r)?);
    let n = l.shape.first().copied().unwrap_or(1);
    let cols = lx.len() / n.max(1);
    let mut out = vec![item(Complex::new(0.0, 0.0)); lx.len() * rx.len()];
    for c in 0..cols {
        for (j, &v) in rx.iter().enumerate() {
            let radix: Vec<Complex> = (0..n).map(|k| lx[k * cols + c]).collect();
            for (k, z) in digits(&radix, v).into_iter().enumerate() {
                out[(k * cols + c) * rx.len() + j] = item(z);
            }
        }
    }
    Array::new([&l.shape[..], &r.shape[..]].concat(), out)
}

/// `v` in the radices `radix`, last first; a radix 0 takes what is
/// left and ends it.
fn digits(radix: &[Complex], mut v: Complex) -> Vec<Complex> {
    let zero = Complex::new(0.0, 0.0);
    let mut z = vec![zero; radix.len()];
    for (i, &l) in radix.iter().enumerate().rev() {
        z[i] = residue(l, v);
        if l == zero {
            break;
        }
        v = (v - z[i]) / l;
    }
    z
}
