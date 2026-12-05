//! An error's report.

use apl_e95_value::AplError;

/// The three lines an error shows: its name, the line, and a caret
/// under where it was detected. The line is the one typed, at the
/// input indent, or, when the error was in a defined function, its
/// line there, `F[2] ...`, as `site` gives it with the caret's column.
#[must_use]
pub fn report(e: &AplError, line: &str, site: Option<(String, usize)>) -> Vec<String> {
    let (shown, caret) =
        site.unwrap_or_else(|| (format!("      {line}"), 6 + e.caret.unwrap_or(0)));
    vec![e.kind.to_string(), shown, format!("{}^", " ".repeat(caret))]
}
