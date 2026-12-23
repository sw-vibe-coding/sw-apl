//! A field's decorations: those fixed in place, and those that float
//! against the number (APL2 Language Reference, Figure 23).

use std::ops::Range;

use crate::layout::Layout;
use crate::number::Overflow;

/// Put the decorations against the first and last digits in. Each
/// side of the decimal point floats its decoration by the 1
/// (negative), 2 (not negative) or 3 (any sign) on that side, or by
/// the only one of them the field has; a side with a 4 shows its
/// decoration as entered, and so does a side with none. A field with
/// an 8 is filled to its decorations, which stay where they are.
///
/// # Errors
/// Overflow when a floating decoration has no room in the field.
pub fn decorate(f: &[char], at: &Layout, out: &mut [char], x: f64) -> Result<(), Overflow> {
    let point = at.point.unwrap_or(f.len());
    let (lefts, rights): (Vec<usize>, Vec<usize>) = at.digits.iter().partition(|&&i| i < point);
    let shows = |k: char| match k {
        '1' => x < 0.0,
        '2' => x >= 0.0,
        _ => true,
    };
    let held = f.contains(&'8');
    let float = |own: &[usize]| kind(f, own, &at.digits).map(|k| (shows(k), held));
    let (lo, hi) = shown(at, out);
    let to = lo.checked_sub(at.left.len());
    side(f, out, at.left.clone(), float(&lefts), to)?;
    side(f, out, at.right.clone(), float(&rights), Some(hi))
}

/// The 1, 2 or 3 that floats the decoration on the side of the point
/// whose digits are `own`: the only one among all the field's `digits`,
/// or else the side's own; none on a side with a 4.
fn kind(f: &[char], own: &[usize], digits: &[usize]) -> Option<char> {
    let floats = |c: &char| matches!(c, '1' | '2' | '3');
    if own.iter().any(|&i| f[i] == '4') {
        return None;
    }
    let mut kinds: Vec<char> = digits.iter().map(|&i| f[i]).filter(floats).collect();
    kinds.sort_unstable();
    kinds.dedup();
    match kinds.as_slice() {
        [only] => Some(*only),
        _ => own.iter().map(|&i| f[i]).find(floats),
    }
}

/// Where the number shown starts and where it ends, its digits and
/// point; where it would be, at the point, when nothing shows.
fn shown(at: &Layout, out: &[char]) -> (usize, usize) {
    let number: Vec<usize> = (0..out.len())
        .filter(|&i| (at.digits.contains(&i) || Some(i) == at.point) && out[i] != ' ')
        .collect();
    let anchor = at.point.unwrap_or(at.digits[at.digits.len() - 1] + 1);
    let lo = number.first().copied().unwrap_or(anchor);
    (lo, number.last().map_or(anchor, |&h| h + 1))
}

/// One side's run of decoration: fixed when nothing floats it;
/// otherwise, when the sign shows it, floated to `to`, or left in
/// place when an 8 holds it there.
fn side(
    f: &[char],
    out: &mut [char],
    run: Range<usize>,
    float: Option<(bool, bool)>,
    to: Option<usize>,
) -> Result<(), Overflow> {
    let to = match float {
        None | Some((true, true)) => Some(run.start),
        Some((false, _)) => return Ok(()),
        Some((true, false)) if run.is_empty() => return Ok(()),
        Some((true, false)) => to.filter(|&t| t + run.len() <= out.len()),
    };
    let to = to.ok_or(Overflow)?;
    for (k, i) in run.enumerate() {
        out[to + k] = f[i];
    }
    Ok(())
}
