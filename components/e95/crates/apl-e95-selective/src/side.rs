//! The left side of the arrow, found as the statement is evaluated.

use apl_e95_cell::Cell;
use apl_e95_lex::{Kind, Tok};
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, ErrorKind};

use crate::assign::{Eval, selective};

/// If the token at `end`, next on the left of the arrow on top of
/// `stack`, ends a selective specification's left side, carry it out
/// on the array under the arrow, leave that array, shy, and give where
/// the left side starts.
///
/// # Errors
/// SYNTAX ERROR for no array under the arrow; what the specification
/// reports.
pub fn specify(
    toks: &[Tok],
    end: usize,
    stack: &mut Vec<Cell>,
    st: &mut State,
    eval: Eval,
) -> AplResult<Option<usize>> {
    let Some(start) = left_side(toks, end).filter(|_| matches!(stack.last(), Some(Cell::Asgn(_))))
    else {
        return Ok(None);
    };
    let at = toks[start].at;
    let (Some(Cell::Asgn(_)), Some(Cell::Noun { a, .. })) = (stack.pop(), stack.pop()) else {
        return Err(AplError::new(ErrorKind::Syntax).at(at));
    };
    selective(&toks[start..=end], &a, st, eval)?;
    stack.push(Cell::Noun {
        a,
        open: false,
        shy: true,
        at,
    });
    Ok(Some(start))
}

/// Where a selective specification's left side ending at `end` starts:
/// `NAME[...]` or `⎕NAME[...]`, or a parenthesized expression that is not only names
/// (that is a vector specification).
fn left_side(toks: &[Tok], end: usize) -> Option<usize> {
    let open = opening(toks, end)?;
    match toks[end].kind {
        Kind::RBrack => {
            let named = matches!(toks.get(open.wrapping_sub(1)), Some(t) if matches!(t.kind, Kind::Name(_) | Kind::Quad(_)));
            named.then(|| open - 1)
        }
        Kind::RParen if names(&toks[open + 1..end]) => None,
        Kind::RParen => Some(open),
        _ => None,
    }
}

/// Whether `toks` are two or more names and nothing else.
fn names(toks: &[Tok]) -> bool {
    toks.len() > 1 && toks.iter().all(|t| matches!(t.kind, Kind::Name(_)))
}

/// Where the parenthesis or bracket closing at `close` opens.
pub(crate) fn opening(toks: &[Tok], close: usize) -> Option<usize> {
    if !matches!(toks[close].kind, Kind::RBrack | Kind::RParen) {
        return None;
    }
    let mut depth = 0usize;
    for k in (0..close).rev() {
        match toks[k].kind {
            Kind::RBrack | Kind::RParen => depth += 1,
            Kind::LBrack | Kind::LParen if depth == 0 => return Some(k),
            Kind::LBrack | Kind::LParen => depth -= 1,
            _ => {}
        }
    }
    None
}
