//! An error's report.

use apl_e95_value::AplError;

/// The lines an error shows: its name, the line, and a caret under
/// where it was detected. The line is the one typed, at the input
/// indent, or, when the error was in a defined function, its line
/// there, `F[2] ...`, as `site` gives it with the caret's column.
/// Before it come the statements executed by `⍎` that the error was
/// inside, innermost first, each with its caret.
#[must_use]
pub fn report(
    e: &AplError,
    line: &str,
    site: Option<(String, usize)>,
    executed: Vec<(String, usize)>,
) -> Vec<String> {
    let at = site.unwrap_or_else(|| (format!("      {line}"), 6 + e.caret.unwrap_or(0)));
    let mut out = vec![e.kind.to_string()];
    for (shown, caret) in executed.into_iter().chain([at]) {
        out.push(shown);
        out.push(format!("{}^", " ".repeat(caret)));
    }
    out
}
