//! The state and a clear workspace's values.

use std::collections::BTreeMap;

use apl_e95_value::Array;

/// What a statement reads and changes.
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    /// The variables, by name.
    pub vars: BTreeMap<String, Array>,
    /// `⎕IO`, the index origin.
    pub io: i64,
    /// `⎕CT`, the comparison tolerance.
    pub ct: f64,
    /// `⎕PP`, the print precision.
    pub pp: usize,
    /// `⎕PW`, the print width: a session variable, 80 on the 3279.
    pub pw: usize,
    /// `⎕RL`, the random link.
    pub link: u64,
    /// What `⎕←` showed during the statement, in order, for the
    /// session to display.
    pub shown: Vec<Array>,
}

impl Default for State {
    /// A clear workspace: `⎕IO` 1, `⎕CT` 1E¯13, `⎕PP` 10, `⎕RL` 16807.
    fn default() -> Self {
        State {
            vars: BTreeMap::new(),
            io: 1,
            ct: 1e-13,
            pp: 10,
            pw: 80,
            link: 16807,
            shown: Vec::new(),
        }
    }
}

impl State {
    /// A clear workspace that keeps the session variables.
    #[must_use]
    pub fn cleared(&self) -> State {
        State {
            pw: self.pw,
            ..State::default()
        }
    }
}
