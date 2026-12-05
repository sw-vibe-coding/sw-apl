//! Line numbers, and lines shown with them.

use crate::Editor;

/// One line number in ten-thousandths.
pub(crate) const ONE: u64 = 10_000;

/// The line number written `text`, `[3]` or `[3.25]` without brackets.
pub(crate) fn key(text: &str) -> Option<u64> {
    let (whole, part) = text.trim().split_once('.').unwrap_or((text.trim(), ""));
    let part = format!("{part:0<4}");
    if part.len() > 4 || (whole.is_empty() && part == "0000") {
        return None;
    }
    let whole: u64 = if whole.is_empty() {
        0
    } else {
        whole.parse().ok()?
    };
    Some(whole * ONE + part.parse::<u64>().ok()?)
}

/// A line number as it is shown: `3`, `3.25`.
pub(crate) fn number(key: u64) -> String {
    match key % ONE {
        0 => format!("{}", key / ONE),
        part => format!(
            "{}.{}",
            key / ONE,
            format!("{part:04}").trim_end_matches('0')
        ),
    }
}

/// The number after `key` at its own precision: 4 after 3, 3.3 after
/// 3.2.
pub(crate) fn after(key: u64) -> u64 {
    let mut unit = ONE;
    while key % unit != 0 {
        unit /= 10;
    }
    key + unit
}

impl Editor {
    /// Line `key`, with its number in brackets, as the editor shows it.
    pub(crate) fn shown(&self, key: u64) -> Option<String> {
        let text = self.lines.get(&key)?;
        Some(
            format!("{:<6}{text}", format!("[{}]", number(key)))
                .trim_end()
                .to_string(),
        )
    }
}
