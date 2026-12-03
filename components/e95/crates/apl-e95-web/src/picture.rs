//! A picture as the page reads it: one line of JSON.

use std::fmt::Write;

use apl_e95_svar::{Mark, Picture};

/// `picture` as JSON: the field, and each mark with its points (0 to 1
/// across and up the field), color, line style and width.
#[must_use]
pub fn json(picture: &Picture) -> String {
    let [r, c, d, w] = picture.field;
    let marks: Vec<String> = picture.marks.iter().map(mark).collect();
    format!(
        r#"{{"field":[{r},{c},{d},{w}],"marks":[{}]}}"#,
        marks.join(",")
    )
}

/// One mark.
fn mark(m: &Mark) -> String {
    match m {
        Mark::Line {
            points: ps,
            color,
            style,
            width,
        } => format!(
            r#"{{"line":{},"color":{color},"style":{style},"width":{width}}}"#,
            points(ps)
        ),
        Mark::Text { at, text, color } => format!(
            r#"{{"text":{},"at":[{},{}],"color":{color}}}"#,
            quoted(text),
            at.0,
            at.1
        ),
        Mark::Area { points: ps, color } => {
            format!(r#"{{"area":{},"color":{color}}}"#, points(ps))
        }
    }
}

/// Points as a JSON array of pairs.
fn points(ps: &[(f64, f64)]) -> String {
    let ps: Vec<String> = ps.iter().map(|(x, y)| format!("[{x},{y}]")).collect();
    format!("[{}]", ps.join(","))
}

/// `text` as a JSON string.
fn quoted(text: &str) -> String {
    let mut out = String::from('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => drop(write!(out, "\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
