//! A bracket's index lists.

use apl_e95_lex::{Kind, Tok};
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

use crate::statement::evaluate;

/// The index lists of the bracket that closes at `close`, each
/// evaluated, an empty one as `None`, and where the bracket opens.
///
/// # Errors
/// SYNTAX ERROR for a bracket never opened, or a list with no value;
/// what a list's evaluation reports.
pub fn brackets(
    toks: &[Tok],
    close: usize,
    st: &mut State,
) -> AplResult<(Vec<Option<Array>>, usize)> {
    let open =
        opening(toks, close).ok_or_else(|| AplError::new(ErrorKind::Syntax).at(toks[close].at))?;
    let mut lists = Vec::new();
    let mut depth = 0;
    let mut start = open + 1;
    for k in open + 1..=close {
        match toks[k].kind {
            Kind::LBrack | Kind::LParen => depth += 1,
            Kind::RBrack | Kind::RParen if k < close => depth -= 1,
            Kind::Semi | Kind::RBrack if depth == 0 => {
                lists.push(list(&toks[start..k], st, toks[k].at)?);
                start = k + 1;
            }
            _ => {}
        }
    }
    Ok((lists, open))
}

/// Where the bracket closing at `close` opens.
fn opening(toks: &[Tok], close: usize) -> Option<usize> {
    let mut depth = 0;
    for k in (0..close).rev() {
        match toks[k].kind {
            Kind::RBrack => depth += 1,
            Kind::LBrack if depth == 0 => return Some(k),
            Kind::LBrack => depth -= 1,
            _ => {}
        }
    }
    None
}

/// One index list: elided, or its value.
fn list(toks: &[Tok], st: &mut State, at: usize) -> AplResult<Option<Array>> {
    if toks.is_empty() {
        return Ok(None);
    }
    match evaluate(toks, st)? {
        Some((a, _)) => Ok(Some(a)),
        None => Err(AplError::new(ErrorKind::Syntax).at(at)),
    }
}
