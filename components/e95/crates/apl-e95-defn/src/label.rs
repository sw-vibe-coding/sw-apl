//! A line's label.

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
