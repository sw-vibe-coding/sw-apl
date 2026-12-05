//! A branch.

use apl_e95_eval::evaluate;
use apl_e95_lex::{Kind, Tok};
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, ErrorKind, Number, numbers};

/// If `toks` is a branch, `→` and an expression, the line it goes to:
/// the first item of its value; `None` for an empty one, which goes on
/// to the next statement, or for a statement that is not a branch. A
/// bare `→` leaves, as line 0 does.
///
/// # Errors
/// DOMAIN ERROR for a value that is not a whole number; what the
/// expression reports.
pub fn branch(toks: &[Tok], st: &mut State) -> AplResult<Option<usize>> {
    if toks.first().map(|t| &t.kind) != Some(&Kind::Branch) {
        return Ok(None);
    }
    if toks.len() == 1 {
        return Ok(Some(0));
    }
    let value = evaluate(&toks[1..], st)?;
    let domain = || AplError::new(ErrorKind::Domain).at(toks[0].at);
    let Some((a, _)) = value else {
        return Err(domain());
    };
    let first = numbers(&a).ok_or_else(domain)?.first().copied();
    match first.map(|n| Number::from_f64(n.as_f64())) {
        None => Ok(None),
        Some(Number::Int(k)) => Ok(Some(usize::try_from(k).unwrap_or(0))),
        Some(Number::Float(_)) => Err(domain()),
    }
}
