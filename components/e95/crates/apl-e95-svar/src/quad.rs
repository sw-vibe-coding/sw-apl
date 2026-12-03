//! The system functions of sharing: `⎕SVO`, `⎕SVR` and `⎕SVC`, as the
//! Language Reference gives them, each taking one name as a vector or
//! several as the rows of a matrix.

use std::collections::BTreeMap;

use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number, chars, numbers};

use crate::Shared;

/// The system functions this crate provides.
pub const QUADS: [&str; 3] = ["SVO", "SVR", "SVC"];

/// `⎕name r` or `l ⎕name r`.
///
/// # Errors
/// RANK, DOMAIN or LENGTH ERROR for arguments the function cannot take;
/// VALENCE as SYNTAX for a form it has not got.
pub fn quad(
    name: &str,
    l: Option<&Array>,
    r: &Array,
    shared: &mut Shared,
    vars: &mut BTreeMap<String, Array>,
) -> AplResult<Array> {
    let (names, one) = names(r)?;
    let ps = processors(l, names.len())?;
    let mut out = Vec::new();
    for (k, n) in names.iter().enumerate() {
        out.extend(match (name, &ps) {
            ("SVO", Some(ps)) => vec![shared.offer(ps[k], n, vars)],
            ("SVO", None) => vec![shared.degree(n)],
            ("SVR", None) => vec![shared.retract(n)],
            ("SVC", None) => shared.control(n).to_vec(),
            _ => return Err(AplError::new(ErrorKind::Syntax)),
        });
    }
    shaped(out, names.len(), one)
}

/// The results, `w` to a name: a scalar or a vector for one name given
/// as a vector, a vector or a matrix for the rows of a matrix.
fn shaped(out: Vec<i64>, n: usize, one: bool) -> AplResult<Array> {
    let w = out.len() / n.max(1);
    let shape = match (one, w) {
        (true, 1) => vec![],
        (true, w) => vec![w],
        (false, 1) => vec![n],
        (false, w) => vec![n, w],
    };
    Array::new(
        shape,
        out.into_iter().map(|k| Item::Num(Number::Int(k))).collect(),
    )
}

/// The names in `r`: a vector is one, a matrix's rows are several,
/// trailing blanks dropped.
fn names(r: &Array) -> AplResult<(Vec<String>, bool)> {
    let text = chars(r).ok_or_else(|| AplError::new(ErrorKind::Domain))?;
    let (rows, width) = match r.shape.as_slice() {
        [] => (1, 1),
        [w] => (1, *w),
        [n, w] => (*n, *w),
        _ => return Err(AplError::new(ErrorKind::Rank)),
    };
    let row = |k: usize| text[k * width..(k + 1) * width].iter().collect::<String>();
    let names = (0..rows).map(|k| row(k).trim().to_string()).collect();
    Ok((names, r.shape.len() < 2))
}

/// The processor for each of `n` names: one for all, or one each.
fn processors(l: Option<&Array>, n: usize) -> AplResult<Option<Vec<i64>>> {
    let Some(l) = l else { return Ok(None) };
    let ps: Option<Vec<i64>> = numbers(l)
        .ok_or_else(|| AplError::new(ErrorKind::Domain))?
        .into_iter()
        .map(|p| match p {
            Number::Int(p) => Some(p),
            Number::Float(_) => None,
        })
        .collect();
    match ps
        .ok_or_else(|| AplError::new(ErrorKind::Domain))?
        .as_slice()
    {
        [p] => Ok(Some(vec![*p; n])),
        ps if ps.len() == n => Ok(Some(ps.to_vec())),
        _ => Err(AplError::new(ErrorKind::Length)),
    }
}
