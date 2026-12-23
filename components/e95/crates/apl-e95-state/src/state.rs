//! The state and a clear workspace's values.

use std::collections::BTreeMap;

use apl_e95_defn::Defn;
use apl_e95_func::Func;
use apl_e95_svar::Shared;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

use crate::Hooks;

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
    /// `⎕FC`, the format control: the characters as they were given,
    /// which format reads the first six of.
    pub fc: Vec<char>,
    /// What `⎕←` showed during the statement, in order, for the
    /// session to display.
    pub shown: Vec<Array>,
    /// The shared variables, and auxiliary processor 126.
    pub shared: Shared,
    /// The defined functions and operators, by name.
    pub fns: BTreeMap<String, Defn>,
    /// A defined operator's function operands while it runs, by the
    /// names its header gives them.
    pub operands: BTreeMap<String, Func>,
    /// The labels of the functions running, which name class 1.
    pub labels: Vec<String>,
    /// How deep the calls of defined functions are.
    pub depth: usize,
    /// Where the error being reported was, in a defined function: the
    /// line as it is shown, `F[2] ...`, and the column of its caret.
    pub site: Option<(String, usize)>,
    /// The statements executed by `⍎` that the error being reported was
    /// inside, innermost first: each as it is shown, and the column of
    /// its caret.
    pub executed: Vec<(String, usize)>,
    /// The caller and the clock.
    pub hooks: Hooks,
}

impl Default for State {
    /// A clear workspace: `⎕IO` 1, `⎕CT` 1E¯13, `⎕PP` 10, `⎕RL` 16807,
    /// `⎕FC` `.,*0_¯`.
    fn default() -> Self {
        State {
            vars: BTreeMap::new(),
            io: 1,
            ct: 1e-13,
            pp: 10,
            pw: 80,
            link: 16807,
            fc: ".,*0_¯".chars().collect(),
            shown: Vec::new(),
            shared: Shared::default(),
            fns: BTreeMap::new(),
            operands: BTreeMap::new(),
            labels: Vec::new(),
            depth: 0,
            site: None,
            executed: Vec::new(),
            hooks: Hooks::default(),
        }
    }
}

impl State {
    /// A clear workspace that keeps the session variables.
    #[must_use]
    pub fn cleared(&self) -> State {
        State {
            pw: self.pw,
            hooks: self.hooks,
            ..State::default()
        }
    }

    /// `names←a`. One name: a variable, a system variable, or `⎕`,
    /// whose value is shown. Several, separated by blanks, are a
    /// vector assignment: each takes its item of `a`, or a scalar `a`.
    ///
    /// # Errors
    /// LENGTH or RANK ERROR when `a` does not give each name one item;
    /// what a system variable refuses.
    pub fn assign(&mut self, names: &str, a: &Array) -> AplResult<()> {
        let names: Vec<&str> = names.split(' ').collect();
        if let [name] = names.as_slice() {
            return self.set(name, a.clone());
        }
        if a.shape.len() > 1 {
            return Err(AplError::new(ErrorKind::Rank));
        }
        if a.items.len() != 1 && a.items.len() != names.len() {
            return Err(AplError::new(ErrorKind::Length));
        }
        for (k, name) in names.iter().enumerate() {
            self.set(name, a.items[k.min(a.items.len() - 1)].array())?;
        }
        Ok(())
    }

    /// `name←a` for one name; a function's name or a label is not a
    /// variable's.
    fn set(&mut self, name: &str, a: Array) -> AplResult<()> {
        match name.strip_prefix('⎕') {
            Some("") => self.shown.push(a),
            Some(sys) => self.set_sys(sys, &a)?,
            None if self.fns.contains_key(name)
                || self.operands.contains_key(name)
                || self.labels.iter().any(|l| l == name) =>
            {
                return Err(AplError::new(ErrorKind::Syntax));
            }
            None if self.shared.assign(name, &a, &mut self.vars) => {}
            None => drop(self.vars.insert(name.to_string(), a)),
        }
        Ok(())
    }
}
