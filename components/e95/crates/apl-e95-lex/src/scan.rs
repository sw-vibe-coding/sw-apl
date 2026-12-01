//! The scan: a token at a time, left to right.

use apl_e95_value::{AplError, AplResult, ErrorKind};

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
        return number(s, i).map(|(n, end)| (Kind::Num(n), end));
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
