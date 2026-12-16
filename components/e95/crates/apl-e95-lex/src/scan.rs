//! The scan: a token at a time, left to right.

use apl_e95_value::{AplError, AplResult, Complex, ErrorKind, Number};

use crate::token::{Kind, Tok, first, single};
use crate::words::{name, number, quoted, starts};

/// The tokens of `line`, up to any comment.
///
/// # Errors
/// SYNTAX ERROR, at its column, for a character APL2 has no use for
/// outside a literal, an unclosed quote, or a malformed number.
pub fn lex(line: &str) -> AplResult<Vec<Tok>> {
    let s: Vec<char> = line.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < s.len() && s[i] != '⍝' {
        if s[i] == ' ' {
            i += 1;
            continue;
        }
        let (kind, next) = token(&s, i).ok_or_else(|| AplError::new(ErrorKind::Syntax).at(i))?;
        toks.push(Tok { kind, at: i });
        i = next;
    }
    Ok(toks)
}

/// The token at `i` and the index after it.
fn token(s: &[char], i: usize) -> Option<(Kind, usize)> {
    let c = s[i];
    if starts(s, i) {
        return constant(s, i);
    }
    if first(c) {
        let (word, end) = name(s, i);
        return Some((Kind::Name(word), end));
    }
    match c {
        '\'' => quoted(s, i).map(|(text, end)| (Kind::Str(text), end)),
        '⎕' => {
            let (word, end) = if s.get(i + 1).copied().is_some_and(first) {
                name(s, i + 1)
            } else {
                (String::new(), i + 1)
            };
            Some((Kind::Quad(word), end))
        }
        _ => single(c).map(|k| (k, i + 1)),
    }
}

/// A numeric constant at `i`: a real number, or two joined by `J`, `D`
/// or `R` -- the real and imaginary parts, or the magnitude and the
/// angle in degrees or in radians. One whose imaginary part is 0 is
/// real.
fn constant(s: &[char], i: usize) -> Option<(Kind, usize)> {
    let (a, end) = number(s, i)?;
    let Some(&mark @ ('J' | 'D' | 'R')) = s.get(end) else {
        return Some((Kind::Num(a), end));
    };
    if end + 1 >= s.len() || !starts(s, end + 1) {
        return None;
    }
    let (right, end) = number(s, end + 1)?;
    let (left, right) = (a.as_f64(), right.as_f64());
    let value = match mark {
        'J' => Complex::new(left, right),
        'D' => Complex::degrees(left, right),
        _ => Complex::polar(left, right),
    };
    let kind = if value.im == 0.0 {
        Kind::Num(Number::from_f64(value.re))
    } else {
        Kind::Cplx(value)
    };
    Some((kind, end))
}
