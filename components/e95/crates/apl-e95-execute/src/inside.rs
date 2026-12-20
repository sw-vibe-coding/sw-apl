//! An error inside an executed statement.

use apl_e95_state::State;
use apl_e95_value::AplError;

/// Record that `e` was inside the executed `text`, at the input indent
/// with its caret, unless a defined function it called has recorded
/// where it was; and give back the error to report where the execute
/// was.
#[must_use]
pub fn inside(text: &str, e: AplError, st: &mut State) -> AplError {
    if st.site.is_none() {
        st.executed
            .push((format!("      {text}"), 6 + e.caret.unwrap_or(0)));
    }
    AplError { caret: None, ..e }
}
