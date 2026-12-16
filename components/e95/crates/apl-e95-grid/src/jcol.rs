//! A column holding a nonreal number: its J aligned.

use crate::column::numeric;

/// The column's texts made one width: the real parts aligned as any
/// numbers are, then the J, then the imaginary parts aligned after it.
/// A real number's text stands in the real parts, a blank for its J.
pub(crate) fn complex(cells: &[(String, bool)]) -> Vec<String> {
    let split = |(t, n): &(String, bool)| match t.split_once('J') {
        Some((re, im)) if *n => ((re.to_string(), true), (im.to_string(), true), true),
        _ => ((t.clone(), *n), (String::new(), *n), false),
    };
    let parts: Vec<_> = cells.iter().map(split).collect();
    let res = numeric(&parts.iter().map(|p| p.0.clone()).collect::<Vec<_>>());
    let ims = numeric(&parts.iter().map(|p| p.1.clone()).collect::<Vec<_>>());
    parts
        .iter()
        .zip(res.iter().zip(&ims))
        .map(|(p, (re, im))| format!("{re}{}{im}", if p.2 { 'J' } else { ' ' }))
        .collect()
}
