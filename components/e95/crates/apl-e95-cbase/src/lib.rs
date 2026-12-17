//! Decode and encode when an argument holds a complex number. Decode
//! evaluates each row of the left argument against each column of the
//! right as a polynomial, by Horner's rule; encode takes each column
//! of the left as radices, by residue with no tolerance, as the APL2
//! Language Reference defines it.

mod encode;

use apl_e95_cscalar::item;
use apl_e95_value::{AplError, AplResult, Array, Complex, ErrorKind};

pub use encode::encode;

/// The numbers of `a`, or a DOMAIN ERROR.
pub(crate) fn numbers(a: &Array) -> AplResult<Vec<Complex>> {
    a.items
        .iter()
        .map(|i| i.complex().ok_or_else(|| AplError::new(ErrorKind::Domain)))
        .collect()
}

/// `l⊥r`.
///
/// # Errors
/// DOMAIN ERROR for an item not a number; LENGTH ERROR when the last
/// axis of `l` and the first of `r` differ and neither is 1.
pub fn decode(l: &Array, r: &Array) -> AplResult<Array> {
    let (lx, rx) = (numbers(l)?, numbers(r)?);
    let nl = l.shape.last().copied().unwrap_or(1);
    let nr = r.shape.first().copied().unwrap_or(1);
    if nl != nr && nl != 1 && nr != 1 {
        return Err(AplError::new(ErrorKind::Length));
    }
    let n = if nl == 1 { nr } else { nl };
    let (rows, cols) = (lx.len() / nl.max(1), rx.len() / nr.max(1));
    let mut out = Vec::with_capacity(rows * cols);
    for i in 0..rows {
        for j in 0..cols {
            let mut acc = Complex::new(0.0, 0.0);
            for k in 0..n {
                acc = acc * lx[i * nl + k.min(nl - 1)] + rx[k.min(nr - 1) * cols + j];
            }
            out.push(item(acc));
        }
    }
    Array::new(shape(l, r), out)
}

/// The shape of `l⊥r`: all of `l`'s but the last, all of `r`'s but
/// the first.
fn shape(l: &Array, r: &Array) -> Vec<usize> {
    let ends = &l.shape[..l.shape.len().saturating_sub(1)];
    [ends, r.shape.get(1..).unwrap_or(&[])].concat()
}
