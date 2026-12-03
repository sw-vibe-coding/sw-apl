//! A GDDM call's parameters, taken from the numbers after its code and
//! from the data variable, as the call's own parameters say.

use apl_e95_gddm::{Call, Param};
use apl_e95_value::Number;

/// The parameters of `call` from `nums` and `dat`: the numbers, the
/// characters and how many numbers they took. Reason 12 if the numbers
/// run out, 62 for a count that is not one, 41 if there is no data
/// variable, 7 if it is too short.
pub(crate) fn split(
    call: &Call,
    nums: &[Number],
    dat: Option<&[char]>,
) -> Result<(Vec<Number>, String, usize), (i64, i64)> {
    let (mut params, mut text, mut len) = (Vec::new(), String::new(), 0);
    for param in call.ins {
        let want = if *param == Param::Arr { len } else { 1 };
        match param {
            Param::Chars => {
                let dat = dat.ok_or((1, 41))?;
                text = dat.get(..len).ok_or((1, 7))?.iter().collect();
                continue;
            }
            Param::Len => {
                let n = int(nums.get(params.len()), 62)?;
                len = usize::try_from(n).map_err(|_| (1, 62))?;
            }
            Param::Num | Param::Arr => {}
        }
        params.extend_from_slice(nums.get(params.len()..params.len() + want).ok_or((1, 12))?);
    }
    let n = params.len();
    Ok((params, text, n))
}

/// A whole number, the next parameter; reason `rs` if it is not one,
/// 12 if there is none.
pub(crate) fn int(n: Option<&Number>, rs: i64) -> Result<i64, (i64, i64)> {
    match n {
        Some(Number::Int(k)) => Ok(*k),
        Some(Number::Float(_)) => Err((1, rs)),
        None => Err((1, 12)),
    }
}
