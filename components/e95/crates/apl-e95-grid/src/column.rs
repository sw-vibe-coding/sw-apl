//! One column of a matrix: its texts made one width.

/// The column's texts made one width. In a column holding a number,
/// numbers are aligned on their decimal points and characters are
/// right-justified; otherwise everything is left-justified.
#[must_use]
pub fn align(cells: &[(String, bool)]) -> Vec<String> {
    if cells.iter().any(|(t, n)| *n && t.contains('J')) {
        return crate::jcol::complex(cells);
    }
    if cells.iter().any(|(_, n)| *n) {
        return numeric(cells);
    }
    let width = widest(cells.iter().map(|(t, _)| t.as_str()));
    cells.iter().map(|(t, _)| format!("{t:<width$}")).collect()
}

/// A column with a number in it: whole parts right-justified,
/// fractions left-justified after them, so the points line up.
pub(crate) fn numeric(cells: &[(String, bool)]) -> Vec<String> {
    let split = |(t, n): &(String, bool)| match t.find('.') {
        Some(k) if *n => (t[..k].to_string(), t[k..].to_string()),
        _ => (t.clone(), String::new()),
    };
    let parts: Vec<(String, String)> = cells.iter().map(split).collect();
    let whole = widest(parts.iter().map(|(w, _)| w.as_str()));
    let fraction = widest(parts.iter().map(|(_, f)| f.as_str()));
    let texts: Vec<String> = parts
        .iter()
        .map(|(w, f)| format!("{w:>whole$}{f:<fraction$}"))
        .collect();
    let width = widest(texts.iter().map(String::as_str));
    texts.iter().map(|t| format!("{t:>width$}")).collect()
}

/// The widest of `texts`, in characters.
pub fn widest<'a>(texts: impl Iterator<Item = &'a str>) -> usize {
    texts.map(|t| t.chars().count()).max().unwrap_or(0)
}

/// How many blank lines come before row `r` of an array of `shape`:
/// one for each axis above the rows whose plane it begins.
#[must_use]
pub fn gaps(shape: &[usize], r: usize) -> usize {
    if r == 0 {
        return 0;
    }
    let mut size = shape[shape.len() - 2];
    let mut blank = 0;
    for &n in shape[..shape.len() - 2].iter().rev() {
        if size == 0 || r % size != 0 {
            break;
        }
        blank += 1;
        size *= n;
    }
    blank
}
