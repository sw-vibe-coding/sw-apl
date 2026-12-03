//! Offering, querying and retracting a share.

use std::collections::BTreeMap;

use apl_e95_value::Array;

use crate::Shared;

/// How many pairs AP 126 takes.
const PAIRS: usize = 7;

impl Shared {
    /// Offer `name` to processor `p`: the degree of coupling, 2 when the
    /// processor takes it, 1 when it is only offered. A name already
    /// offered keeps its share. A control variable that has a value
    /// when it is coupled sends it to AP 126 as a request.
    pub fn offer(&mut self, p: i64, name: &str, vars: &mut BTreeMap<String, Array>) -> i64 {
        if self.offers.contains_key(name) {
            return self.degree(name);
        }
        let coupled = p == 126 && self.takes(name);
        self.offers.insert(name.to_string(), (p, coupled));
        if coupled && let Some(value) = vars.get(name).cloned() {
            self.assign(name, &value, vars);
        }
        if coupled { 2 } else { 1 }
    }

    /// AP 126 takes `name`: `CTL` or `DAT` and a suffix, 11 characters
    /// at most, its pair one of seven.
    fn takes(&self, name: &str) -> bool {
        let Some(suffix) = name
            .strip_prefix("CTL")
            .or_else(|| name.strip_prefix("DAT"))
        else {
            return false;
        };
        let mut pairs: Vec<&str> = (self.offers.iter())
            .filter(|(_, (_, coupled))| *coupled)
            .map(|(n, _)| &n[3..])
            .collect();
        pairs.push(suffix);
        pairs.sort_unstable();
        pairs.dedup();
        name.chars().count() <= 11 && pairs.len() <= PAIRS
    }

    /// The degree of coupling of `name`: 0 not shared, 1 offered, 2
    /// coupled.
    #[must_use]
    pub fn degree(&self, name: &str) -> i64 {
        self.offers.get(name).map_or(0, |(_, c)| 1 + i64::from(*c))
    }

    /// Retract `name`, giving its degree before. Retracting a control
    /// variable, AP 126 retracts its side of the data variable too.
    pub fn retract(&mut self, name: &str) -> i64 {
        let before = self.degree(name);
        self.offers.remove(name);
        if let Some(suffix) = name.strip_prefix("CTL")
            && let Some((_, coupled)) = self.offers.get_mut(&format!("DAT{suffix}"))
        {
            *coupled = false;
        }
        before
    }
}
