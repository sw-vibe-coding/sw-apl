//! A line's label, names, and an operator's parenthesized call.

/// The label at the start of `line`, if it has one, and the statement
/// after it: a name and a colon, before any quote or comment.
#[must_use]
pub fn label(line: &str) -> (Option<&str>, &str) {
    if let Some((name, rest)) = line.split_once(':') {
        let name = name.trim();
        if is_name(name) {
            return (Some(name), rest.trim_start());
        }
    }
    (None, line.trim_start())
}

/// Whether `text` is a name: a letter, `∆` or `⍙`, then letters,
/// digits, `∆`, `⍙`, `_` or `¯`.
#[must_use]
pub fn is_name(text: &str) -> bool {
    let mut chars = text.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '∆' || c == '⍙')
        && chars.all(|c| c.is_ascii_alphanumeric() || "∆⍙_¯".contains(c))
}

/// `call` with an operator's parenthesized operands and name made one
/// NUL word, and the words that were in the parentheses; for a
/// function's call, `call` and none.
#[must_use]
pub(crate) fn grouped(call: &str) -> Option<(String, Vec<String>)> {
    match (call.find('('), call.find(')')) {
        (Some(a), Some(b)) if a < b => {
            let inner = call[a + 1..b]
                .split_whitespace()
                .map(String::from)
                .collect();
            Some((format!("{} \u{0} {}", &call[..a], &call[b + 1..]), inner))
        }
        (None, None) => Some((call.to_string(), Vec::new())),
        _ => None,
    }
}
