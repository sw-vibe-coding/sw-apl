//! The calls by name and code, and the parameters each takes.

use apl_e95_value::Number;

use crate::Fault;

/// A parameter: a number; a count or length, which the next arrays or
/// characters take as theirs; an array of numbers; or characters from
/// the data variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Param {
    Num,
    Len,
    Arr,
    Chars,
}

/// A GDDM call: its name, its request code, the parameters it takes
/// and the number of numeric results it gives.
#[derive(Debug, PartialEq, Eq)]
pub struct Call {
    pub name: &'static str,
    pub code: i64,
    pub ins: &'static [Param],
    pub outs: usize,
}

use Param::{Arr, Chars, Len, Num};

const fn call(name: &'static str, code: i64, ins: &'static [Param], outs: usize) -> Call {
    Call {
        name,
        code,
        ins,
        outs,
    }
}

/// The calls (E) provides. ASREAD 101 and GSCOL 514 are IBM's codes;
/// the others are (E)'s own.
pub const CALLS: &[Call] = &[
    call("ASREAD", 101, &[], 3),
    call("GSAREA", 501, &[Num], 0),
    call("GSCHAR", 502, &[Num, Num, Len, Chars], 0),
    call("GSCLR", 503, &[], 0),
    call("GSENDA", 504, &[], 0),
    call("GSFLD", 505, &[Num, Num, Num, Num], 0),
    call("GSLINE", 506, &[Num, Num], 0),
    call("GSLT", 507, &[Num], 0),
    call("GSLW", 508, &[Num], 0),
    call("GSMOVE", 509, &[Num, Num], 0),
    call("GSPLNE", 510, &[Len, Arr, Arr], 0),
    call("GSSCLS", 511, &[], 0),
    call("GSSEG", 512, &[Num], 0),
    call("GSWIN", 513, &[Num, Num, Num, Num], 0),
    call("GSCOL", 514, &[Num], 0),
    call("FSFRCE", 601, &[], 0),
];

/// The call with request code `code`.
#[must_use]
pub fn by_code(code: i64) -> Option<&'static Call> {
    CALLS.iter().find(|c| c.code == code)
}

/// The call named `name`.
#[must_use]
pub fn by_name(name: &str) -> Option<&'static Call> {
    CALLS.iter().find(|c| c.name == name)
}

/// A whole number from `low` to `high`.
pub(crate) fn level(n: Number, low: i64, high: i64) -> Result<i64, Fault> {
    match n {
        Number::Int(k) if (low..=high).contains(&k) => Ok(k),
        _ => Err((8, 0)),
    }
}
