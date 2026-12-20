//! Matrix divide and matrix inverse when an argument holds a complex
//! number, as the APL2 Language Reference gives them: the least
//! squares solution by Householder reflections, a vector taken as one
//! column and a scalar as 1 by 1. Real arguments stay with the shared
//! primitives.

mod back;
mod house;
mod shape;

use apl_e95_value::{AplError, AplResult, Array, Complex, ErrorKind};

use shape::{matrix, shaped};

/// `⌹r`: the inverse of `r`, or its left inverse when `r` has more
/// rows than columns; a vector inverts in the unit circle.
///
/// # Errors
/// DOMAIN ERROR for an item not a number, a singular `r`, or more
/// columns than rows; RANK ERROR above rank 2.
pub fn matrix_inverse(r: &Array) -> AplResult<Array> {
    let (values, rows, cols) = matrix(r)?;
    let mut identity = vec![Complex::new(0.0, 0.0); rows * rows];
    for i in 0..rows {
        identity[i * rows + i] = Complex::new(1.0, 0.0);
    }
    let solved = house::solve(&values, (rows, cols), identity, rows)?;
    let shape = match r.shape.len() {
        0 => Vec::new(),
        1 => vec![rows],
        _ => vec![cols, rows],
    };
    shaped(&solved, shape)
}

/// `l⌹r`: the `z` for which `r+.×z` is nearest `l`.
///
/// # Errors
/// As [`matrix_inverse`], and LENGTH ERROR when `l` and `r` differ in
/// rows.
pub fn matrix_divide(l: &Array, r: &Array) -> AplResult<Array> {
    let (right, rows, cols) = matrix(r)?;
    let (left, left_rows, wide) = matrix(l)?;
    if rows != left_rows {
        return Err(AplError::new(ErrorKind::Length));
    }
    let solved = house::solve(&right, (rows, cols), left, wide)?;
    let mut shape = r.shape.get(1..).unwrap_or(&[]).to_vec();
    shape.extend_from_slice(l.shape.get(1..).unwrap_or(&[]));
    shaped(&solved, shape)
}
