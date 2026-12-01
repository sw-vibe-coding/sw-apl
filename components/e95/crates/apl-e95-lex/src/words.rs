//! Numeric constants, names and quoted literals. A number is an
//! optional high minus, digits with an optional point, and an optional
//! `E` and a whole exponent.

use apl_e95_value::Number;

use crate::token::first;

/// Whether a number begins at `i`.
#[must_use]
pub fn starts(s: &[char], i: usize) -> bool {
    let digit = |k: usize| s.get(k).is_some_and(char::is_ascii_digit);
    let at = if s[i] == '¯' { i + 1 } else { i };
    digit(at) || (s.get(at) == Some(&'.') && digit(at + 1))
}

/// The number beginning at `i` and the index after it, or `None`
/// when it is malformed.
#[must_use]
pub fn number(s: &[char], i: usize) -> Option<(Number, usize)> {
    let mut end = i;
    let mut text = String::new();
    while let Some(&c) = s.get(end) {
        let after_e = text.ends_with('E');
        match c {
            '0'..='9' | '.' => text.push(c),
            'E' | 'e' if !text.contains('E') => text.push('E'),
            '¯' if end == i || after_e => text.push('-'),
            _ => break,
        }
        end += 1;
    }
    let x: f64 = text.replace('E', "e").parse().ok()?;
    Some((Number::from_f64(x), end))
}

/// The name beginning at `i` and the index after it: a first
/// character, then letters, digits, `¯` and `_`.
#[must_use]
pub fn name(s: &[char], i: usize) -> (String, usize) {
    let rest = |c: &char| first(*c) || c.is_ascii_digit() || *c == '¯' || *c == '_';
    let len = s[i + 1..].iter().take_while(|c| rest(c)).count();
    (s[i..=i + len].iter().collect(), i + 1 + len)
}

/// The literal opened by the quote at `i` and the index after its
/// closing quote, or `None` when it is never closed.
#[must_use]
pub fn quoted(s: &[char], i: usize) -> Option<(Vec<char>, usize)> {
    let mut text = Vec::new();
    let mut k = i + 1;
    while let Some(&c) = s.get(k) {
        if c != '\'' {
            text.push(c);
            k += 1;
        } else if s.get(k + 1) == Some(&'\'') {
            text.push(c);
            k += 2;
        } else {
            return Some((text, k + 1));
        }
    }
    None
}
