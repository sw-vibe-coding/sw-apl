//! Least squares by complex Householder reflections. Each reflection
//! zeroes a column of the basis below its diagonal and turns the
//! right-hand sides with it, so what is left is the triangle and Q
//! conjugate-transposed times the sides, ready to back-substitute.

use apl_e95_value::{AplResult, Complex};

use crate::back::back_substitute;

/// Solve `basis z = sides` in the least squares sense: `basis` is
/// `rows` by `cols`, `sides` is `rows` by `wide`, both row-major.
///
/// # Errors
/// DOMAIN ERROR when the basis is rank deficient.
pub(crate) fn solve(
    basis: &[Complex],
    size: (usize, usize),
    mut sides: Vec<Complex>,
    wide: usize,
) -> AplResult<Vec<Complex>> {
    let mut upper = basis.to_vec();
    for step in 0..size.1 {
        if let Some(mirror) = mirror(&upper, size, step) {
            turn(&mut upper, (size.0, size.1), &mirror, step);
            turn(&mut sides, (size.0, wide), &mirror, 0);
        }
    }
    back_substitute(&upper, size.1, &sides, wide)
}

/// The vector of the reflection that zeroes column `step` below the
/// diagonal, or `None` when there is nothing to zero. It reflects
/// onto the side away from the diagonal element, so forming it does
/// not cancel.
fn mirror(upper: &[Complex], (rows, cols): (usize, usize), step: usize) -> Option<Vec<Complex>> {
    let at = |row: usize| upper[row * cols + step];
    let norm = (step..rows)
        .map(|r| at(r).abs().powi(2))
        .sum::<f64>()
        .sqrt();
    if norm == 0.0 {
        return None;
    }
    let lead = at(step);
    let size = lead.abs();
    let phase = if size == 0.0 {
        Complex::new(1.0, 0.0)
    } else {
        Complex::new(lead.re / size, lead.im / size)
    };
    let mut v = vec![Complex::new(0.0, 0.0); rows];
    v[step] = lead + phase * Complex::new(norm, 0.0);
    for (row, slot) in v.iter_mut().enumerate().skip(step + 1) {
        *slot = at(row);
    }
    Some(v)
}

/// `y - 2 v (v* y) ÷ v* v` down every column from `first` on.
fn turn(cells: &mut [Complex], (rows, width): (usize, usize), v: &[Complex], first: usize) {
    let scale: f64 = v.iter().map(|z| z.abs().powi(2)).sum();
    if scale == 0.0 {
        return;
    }
    for col in first..width {
        let at = |row: usize| row * width + col;
        let dot = (0..rows).fold(Complex::new(0.0, 0.0), |s, r| {
            s + v[r].conj() * cells[at(r)]
        });
        let factor = dot * Complex::new(2.0 / scale, 0.0);
        for (row, &vr) in v.iter().enumerate() {
            cells[at(row)] = cells[at(row)] - factor * vr;
        }
    }
}
