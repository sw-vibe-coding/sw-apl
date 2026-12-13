//! Grade with a collating sequence.

use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number, chars};

/// `l⍋r` or, `down`, `l⍒r`: the order of `r`'s subarrays along its
/// first axis by the collating sequence `l`. A character's place is
/// where it is first found in `l`, one coordinate for each of `l`'s
/// axes, the last axis the most significant; one not in `l` comes
/// after all that are. Equal subarrays keep their order.
///
/// # Errors
/// RANK ERROR for a scalar `l` or `r`; DOMAIN ERROR unless both are
/// simple characters and `l` is not empty.
pub fn grade(l: &Array, r: &Array, down: bool, io: i64) -> AplResult<Array> {
    let keys = keys(l, r)?;
    let mut order: Vec<usize> = (0..keys.len()).collect();
    order.sort_by(|&a, &b| {
        if down {
            keys[b].cmp(&keys[a])
        } else {
            keys[a].cmp(&keys[b])
        }
    });
    let items = order
        .iter()
        .map(|&k| Item::Num(Number::Int(i64::try_from(k).unwrap_or(i64::MAX) + io)))
        .collect();
    Ok(Array::vector(items))
}

/// Each subarray's key, its characters' places in `l`.
///
/// # Errors
/// As for grade.
fn keys(l: &Array, r: &Array) -> AplResult<Vec<Vec<usize>>> {
    if l.shape.is_empty() || r.shape.is_empty() {
        return Err(AplError::new(ErrorKind::Rank));
    }
    let (Some(seq), Some(text)) = (chars(l), chars(r)) else {
        return Err(AplError::new(ErrorKind::Domain));
    };
    if seq.is_empty() {
        return Err(AplError::new(ErrorKind::Domain));
    }
    let rows = r.shape[0];
    let width = if rows == 0 { 0 } else { text.len() / rows };
    Ok((0..rows)
        .map(|i| key(&text[i * width..(i + 1) * width], &seq, &l.shape))
        .collect())
}

/// A subarray's key: for each axis of `l` from the last, each
/// character's coordinate along it.
fn key(cell: &[char], seq: &[char], shape: &[usize]) -> Vec<usize> {
    let places: Vec<Vec<usize>> = cell.iter().map(|&c| place(c, seq, shape)).collect();
    (0..shape.len())
        .rev()
        .flat_map(|a| places.iter().map(move |p| p[a]))
        .collect()
}

/// Where `c` is first found in `seq`, seen in `shape`; past every
/// axis's end when it is not there.
fn place(c: char, seq: &[char], shape: &[usize]) -> Vec<usize> {
    let Some(mut z) = seq.iter().position(|&s| s == c) else {
        return shape.to_vec();
    };
    let mut at = vec![0; shape.len()];
    for (k, &n) in shape.iter().enumerate().rev() {
        at[k] = z % n;
        z /= n;
    }
    at
}
