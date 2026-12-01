//! An error's report.

use apl_e95_value::AplError;

/// The three lines an error shows: its name, the line at the input
/// indent, and a caret under where it was detected.
#[must_use]
pub fn report(e: &AplError, line: &str) -> Vec<String> {
    let caret = e.caret.unwrap_or(0);
    vec![
        e.kind.to_string(),
        format!("      {line}"),
        format!("{}^", " ".repeat(6 + caret)),
    ]
}
