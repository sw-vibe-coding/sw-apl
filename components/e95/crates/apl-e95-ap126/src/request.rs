//! A value assigned to the control variable: its requests, run in
//! order, and the return code vector.

use apl_e95_gddm::{Call, by_code};
use apl_e95_value::{Array, Item, Number, chars, numbers};

use crate::split::split;
use crate::{Ap126, Done};

impl Ap126 {
    /// Run the requests in `ctl`, with the data variable's value `dat`,
    /// giving the control variable's new value, the return code
    /// vector, and the data variable's, if the requests returned
    /// characters. Reason 11 if `ctl` is not a vector, 13 if it holds
    /// anything but numbers; 21 if `dat` is not a vector, 23 if it
    /// holds anything but characters.
    pub fn request(&mut self, ctl: &Array, dat: Option<&Array>) -> (Array, Option<Array>) {
        let vector = |ns: Vec<Number>| Array::vector(ns.into_iter().map(Item::Num).collect());
        let refused = |rs| (vector([20, 1, rs, 0, 0].map(Number::Int).to_vec()), None);
        let nums = match (ctl.shape.len(), numbers(ctl)) {
            (0 | 1, Some(nums)) => nums,
            (0 | 1, None) => return refused(13),
            _ => return refused(11),
        };
        let dat = match dat.map(|d| (d.shape.len(), chars(d))) {
            None => None,
            Some((0 | 1, Some(dat))) => Some(dat),
            Some((0 | 1, None)) => return refused(23),
            Some(_) => return refused(21),
        };
        let (rcs, text) = self.run(&nums, dat.as_deref());
        let text =
            (!text.is_empty()).then(|| Array::vector(text.chars().map(Item::Char).collect()));
        (vector(rcs), text)
    }

    /// The requests in `nums`, until one fails: `hrc`, then each one's
    /// `rc rs nnp lcd np`, and the characters they returned.
    fn run(&mut self, nums: &[Number], dat: Option<&[char]>) -> (Vec<Number>, String) {
        let (mut at, mut used, mut hrc) = (0, 0, 0);
        let (mut rcs, mut text) = (Vec::new(), String::new());
        let size = |n: usize| i64::try_from(n).unwrap_or(i64::MAX);
        while at < nums.len() {
            let (taken, chars, done) = self.one(&nums[at..], dat.map(|d| &d[used.min(d.len())..]));
            (at, used) = (at + taken, used + chars);
            let ((rc, rs), (np, more)) =
                done.map_or_else(|e| (e, Default::default()), |d| ((0, 0), d));
            hrc = if rc == 1 || hrc == 20 {
                20
            } else {
                hrc.max(rc)
            };
            let counts = [rc, rs, size(np.len()), size(more.chars().count())];
            rcs.extend(counts.map(Number::Int).into_iter().chain(np));
            text.push_str(&more);
            if rc == 1 || (rc > 1 && rc >= self.options[0]) {
                break;
            }
        }
        rcs.insert(0, Number::Int(hrc));
        (rcs, text)
    }

    /// The request at the front of `nums`: how many numbers and
    /// characters it took, and what it gave.
    fn one(&mut self, nums: &[Number], dat: Option<&[char]>) -> (usize, usize, Done) {
        let code = match nums[0] {
            Number::Int(k) => k,
            Number::Float(_) => return (1, 0, Err((1, 12))),
        };
        match (code, by_code(code)) {
            (_, Some(call)) => self.called(call, &nums[1..], dat),
            (0, None) => (1, 0, Ok((Vec::new(), String::new()))),
            (k, None) if k < 0 => {
                let (taken, done) = self.command(k, &nums[1..]);
                (1 + taken, 0, done)
            }
            _ => (1, 0, Err((1, 14))),
        }
    }

    /// GDDM call `call` with its parameters from `nums` and `dat`.
    fn called(
        &mut self,
        call: &Call,
        nums: &[Number],
        dat: Option<&[char]>,
    ) -> (usize, usize, Done) {
        match split(call, nums, dat) {
            Ok((params, text, taken)) => {
                let done = self.gddm.call(call.name, &params, &text);
                let np = done.map(|np| {
                    (
                        np.into_iter().map(Number::from_f64).collect(),
                        String::new(),
                    )
                });
                (1 + taken, text.chars().count(), np)
            }
            Err(rc) => (1, 0, Err(rc)),
        }
    }
}
