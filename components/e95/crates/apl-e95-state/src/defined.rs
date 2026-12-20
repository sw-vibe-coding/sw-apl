//! The defined functions a state holds, and how one is called: the
//! caller is a hook, set by the crate that evaluates lines, which this
//! crate cannot depend on.

use std::fmt;

use apl_e95_func::Operands;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

use crate::State;

/// Call the function named with its arguments, if it takes them, or
/// the operator named with its operands and arguments: its result, if
/// it gave one.
pub type Caller = fn(
    &str,
    Option<Operands>,
    Option<&Array>,
    Option<&Array>,
    &mut State,
) -> AplResult<Option<Array>>;

/// Execute the statement a character vector represents: its value and
/// whether it is shy, if it has one. The flag is whether the execute
/// was applied directly rather than by an operator.
pub type Executor = fn(&Array, bool, &mut State) -> AplResult<Option<(Array, bool)>>;

/// The hooks a state is given: the caller, the executor, and the clock
/// that stamps a definition when it is fixed.
#[derive(Clone, Copy)]
pub struct Hooks {
    pub call: Caller,
    pub execute: Executor,
    pub clock: fn() -> String,
}

impl Default for Hooks {
    /// No caller or executor (every call a VALUE ERROR) and no clock.
    fn default() -> Self {
        Hooks {
            call: |_, _, _, _, _| Err(AplError::new(ErrorKind::Value)),
            execute: |_, _, _| Err(AplError::new(ErrorKind::Value)),
            clock: String::new,
        }
    }
}

impl fmt::Debug for Hooks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Hooks")
    }
}

/// Two states are compared by what they hold, not by their hooks.
impl PartialEq for Hooks {
    fn eq(&self, _: &Hooks) -> bool {
        true
    }
}
