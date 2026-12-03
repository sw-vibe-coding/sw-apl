//! AP 126's own commands, codes ¯1 to ¯10 (Figure 71).

use apl_e95_gddm::CALLS;
use apl_e95_value::Number;

use crate::split::int;
use crate::{Ap126, Done};

impl Ap126 {
    /// Command `code` with the numbers after it: how many it took, and
    /// what it gave.
    pub(crate) fn command(&mut self, code: i64, nums: &[Number]) -> (usize, Done) {
        let none = || Ok((Vec::new(), String::new()));
        match code {
            -1 => (0, Ok(list())),
            -5..=-2 => {
                let set = int(nums.first(), 61).and_then(|v| {
                    self.set(usize::try_from(code.unsigned_abs() - 2).unwrap_or(4), v)
                });
                (1, set.and_then(|()| none()))
            }
            -8..=-6 => self.counted(code, nums),
            -9 => (0, Err((1, 66))),
            _ => (0, Err((1, 14))),
        }
    }

    /// The commands that take a count: ¯6 sets that many options (¯1
    /// keeping one), ¯7 queries them, ¯8 queries that many fields for
    /// changes -- none, as (E) has no alphanumeric fields.
    fn counted(&mut self, code: i64, nums: &[Number]) -> (usize, Done) {
        let n = match int(nums.first(), 62).map(usize::try_from) {
            Ok(Ok(n)) if code == -8 || (1..=4).contains(&n) => n,
            Ok(_) => return (1, Err((1, 62))),
            Err(rc) => return (1, Err(rc)),
        };
        let done = match code {
            -6 => (0..n).try_for_each(|k| match int(nums.get(1 + k), 61)? {
                -1 => Ok(()),
                v => self.set(k, v),
            }),
            -7 => {
                return (
                    1,
                    Ok((
                        self.options[..n].iter().map(|&v| Number::Int(v)).collect(),
                        String::new(),
                    )),
                );
            }
            _ => return (1 + n, Ok((vec![Number::Int(0); 3 * n], String::new()))),
        };
        (1 + n, done.map(|()| (Vec::new(), String::new())))
    }

    /// Option `k` (threshold, protection key, translation, buffer size)
    /// to `v`. A buffer size rounds up to 8 bytes.
    fn set(&mut self, k: usize, v: i64) -> Result<(), (i64, i64)> {
        let v = match k {
            0 | 3 if v >= 0 => {
                if k == 3 {
                    (v + 7) / 8 * 8
                } else {
                    v
                }
            }
            1 | 2 if v == 0 || v == 1 => v,
            _ => return Err((1, 61)),
        };
        self.options[k] = v;
        Ok(())
    }
}

/// Command ¯1: every call's code, and its name in eight characters.
fn list() -> (Vec<Number>, String) {
    let codes = CALLS.iter().map(|c| Number::Int(c.code)).collect();
    let names = CALLS
        .iter()
        .flat_map(|c| c.name.chars().chain(std::iter::repeat(' ')).take(8))
        .collect();
    (codes, names)
}
