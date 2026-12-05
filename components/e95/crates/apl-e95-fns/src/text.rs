//! Lines of text as arrays, and back.

use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number, chars};

/// The rows of `r`, each without its trailing blanks: one for a
/// character vector or scalar, one each for the rows of a character
/// matrix or the items of a vector of character vectors. Whether it
/// was one name's worth, whose result is a scalar.
///
/// # Errors
/// DOMAIN ERROR for anything but characters; RANK ERROR beyond a
/// matrix.
pub fn rows(r: &Array) -> AplResult<(Vec<String>, bool)> {
    let line = |a: &Array| {
        let text = chars(a).filter(|_| a.shape.len() < 2);
        text.map(|t| t.iter().collect::<String>().trim_end().to_string())
            .ok_or_else(|| AplError::new(ErrorKind::Domain))
    };
    if r.shape.len() == 1 && r.items.iter().any(|i| !i.simple()) {
        let rows = r.items.iter().map(|i| line(&i.array()));
        return Ok((rows.collect::<AplResult<_>>()?, false));
    }
    match r.shape.as_slice() {
        [] | [_] => Ok((vec![line(r)?], true)),
        [n, w] => {
            let text = chars(r).ok_or_else(|| AplError::new(ErrorKind::Domain))?;
            let row = |k: usize| text[k * w..(k + 1) * w].iter().collect::<String>();
            Ok((
                (0..*n).map(|k| row(k).trim_end().to_string()).collect(),
                false,
            ))
        }
        _ => Err(AplError::new(ErrorKind::Rank)),
    }
}

/// `lines` as a character matrix, each padded to the longest.
#[must_use]
pub fn matrix(lines: &[String]) -> Array {
    let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let items = lines
        .iter()
        .flat_map(|l| l.chars().chain(std::iter::repeat(' ')).take(width))
        .map(Item::Char)
        .collect();
    Array::new(vec![lines.len(), width], items).unwrap_or_else(|_| Array::vector(Vec::new()))
}

/// A number for each of `out`: a scalar for one name given as a
/// vector, otherwise a vector.
#[must_use]
pub fn classes(out: Vec<i64>, one: bool) -> Array {
    let items: Vec<Item> = out.into_iter().map(|n| Item::Num(Number::Int(n))).collect();
    match items.as_slice() {
        [n] if one => Array::scalar(n.clone()),
        _ => Array::vector(items),
    }
}
