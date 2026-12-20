//! Back substitution through the triangle the reflections leave.

use apl_e95_value::{AplError, AplResult, Complex, ErrorKind};

/// Solve the triangular `upper z = turned` from the bottom row up.
/// A diagonal element tiny beside the largest is rounding left after
/// cancellation, not a number, so the basis is singular: the test is
/// machine epsilon scaled by the size of the problem.
///
/// # Errors
/// DOMAIN ERROR for a singular triangle.
pub(crate) fn back_substitute(
    upper: &[Complex],
    cols: usize,
    turned: &[Complex],
    wide: usize,
) -> AplResult<Vec<Complex>> {
    let diagonal = |row: usize| upper[row * cols + row].abs();
    let largest = (0..cols).map(diagonal).fold(0.0, f64::max);
    let tolerance = f64::EPSILON * count(cols.max(wide)) * largest;
    if largest == 0.0 || (0..cols).any(|row| diagonal(row) <= tolerance) {
        return Err(AplError::new(ErrorKind::Domain));
    }
    let mut found = vec![Complex::new(0.0, 0.0); cols * wide];
    for col in 0..wide {
        for row in (0..cols).rev() {
            let known = (row + 1..cols).fold(Complex::new(0.0, 0.0), |s, k| {
                s + upper[row * cols + k] * found[k * wide + col]
            });
            found[row * wide + col] = (turned[row * wide + col] - known) / upper[row * cols + row];
        }
    }
    Ok(found)
}

/// `n` as a float, for scaling the tolerance.
fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}
