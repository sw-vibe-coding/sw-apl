//! The system variables by name.

use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number, chars};

use crate::state::State;

impl State {
    /// The system variable `name` (without its quad), if (E) has it.
    #[must_use]
    pub fn sys(&self, name: &str) -> Option<Array> {
        let whole = |n: usize| i64::try_from(n).map_or(Number::Float(f64::MAX), Number::Int);
        let n = match name {
            "IO" => Number::Int(self.io),
            "CT" => Number::Float(self.ct),
            "PP" => whole(self.pp),
            "PW" => whole(self.pw),
            "RL" => i64::try_from(self.link).map_or(Number::Float(f64::MAX), Number::Int),
            "FC" => {
                return Some(Array::vector(
                    self.fc.iter().map(|&c| Item::Char(c)).collect(),
                ));
            }
            _ => return None,
        };
        Some(Array::number(n))
    }

    /// Set the system variable `name` to `value`.
    ///
    /// # Errors
    /// VALUE ERROR for a name (E) has not got; DOMAIN ERROR for a
    /// value the variable cannot take.
    pub fn set_sys(&mut self, name: &str, value: &Array) -> AplResult<()> {
        if name != "FC" {
            return self.set_number(name, value);
        }
        // `⎕FC`: characters, a scalar or a vector, of any length.
        let text = chars(value).filter(|_| value.shape.len() < 2 && !value.items.is_empty());
        self.fc = text.ok_or_else(|| AplError::new(ErrorKind::Domain))?;
        Ok(())
    }

    /// Set the system variable `name`, which takes one number.
    fn set_number(&mut self, name: &str, value: &Array) -> AplResult<()> {
        let n = one(value)?;
        let domain = || AplError::new(ErrorKind::Domain);
        let int = match Number::from_f64(n) {
            Number::Int(k) => Some(k),
            Number::Float(_) => None,
        };
        let within =
            |low: i64, high: i64| int.filter(|k| (low..=high).contains(k)).ok_or_else(domain);
        let size = |k: i64| usize::try_from(k).map_err(|_| domain());
        match name {
            "IO" => self.io = within(0, 1)?,
            "PP" => self.pp = size(within(1, 18)?)?,
            "PW" => self.pw = size(within(30, 254)?)?,
            "RL" => self.link = u64::try_from(within(1, i64::MAX)?).map_err(|_| domain())?,
            "CT" => {
                self.ct = Some(n)
                    .filter(|x| (0.0..1e-9).contains(x))
                    .ok_or_else(domain)?;
            }
            _ => return Err(AplError::new(ErrorKind::Value)),
        }
        Ok(())
    }
}

/// The one number in `value`, a scalar or a one-item vector.
fn one(value: &Array) -> AplResult<f64> {
    match (value.items.as_slice(), value.shape.len()) {
        ([Item::Num(n)], 0 | 1) => Ok(n.as_f64()),
        _ => Err(AplError::new(ErrorKind::Domain)),
    }
}
