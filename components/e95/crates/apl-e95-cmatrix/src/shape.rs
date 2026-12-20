//! Arrays in and out: rank 2 or less as row-major complex numbers.

use apl_e95_cscalar::item;
use apl_e95_value::{AplError, AplResult, Array, Complex, ErrorKind};

/// `a` as row-major numbers with its rows and columns: a vector is
/// one column, a scalar one by one.
///
/// # Errors
/// DOMAIN ERROR for an item not a number or more columns than rows;
/// RANK ERROR above rank 2.
pub(crate) fn matrix(a: &Array) -> AplResult<(Vec<Complex>, usize, usize)> {
    let (rows, cols) = match a.shape.as_slice() {
        [] => (1, 1),
        [n] => (*n, 1),
        [n, m] => (*n, *m),
        _ => return Err(AplError::new(ErrorKind::Rank)),
    };
    let values = a
        .items
        .iter()
        .map(|i| i.complex().ok_or_else(|| AplError::new(ErrorKind::Domain)))
        .collect::<AplResult<Vec<_>>>()?;
    if cols > rows {
        return Err(AplError::new(ErrorKind::Domain));
    }
    Ok((values, rows, cols))
}

/// `values` as an array of `shape`, each real where its imaginary
/// part is 0.
///
/// # Errors
/// None in practice: the count always fits the shape.
pub(crate) fn shaped(values: &[Complex], shape: Vec<usize>) -> AplResult<Array> {
    Array::new(shape, values.iter().map(|&z| item(z)).collect())
}
