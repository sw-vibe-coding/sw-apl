//! A branch.

use apl_e95_eval::evaluate;
use apl_e95_execute::{Leftmost, inside, leftmost};
use apl_e95_lex::{Kind, Tok};
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Number, numbers};

/// What a statement did: its value and whether it is shy, if it has
/// one, or, for a branch, where it goes.
#[derive(Debug)]
pub enum Done {
    Value(Option<(Array, bool)>),
    Branch(Option<usize>),
}

/// Run the statement `toks`: a branch, an execute leftmost in it that
/// may be one, or an expression.
///
/// # Errors
/// What the statement reports.
pub fn statement(toks: &[Tok], st: &mut State) -> AplResult<Done> {
    if toks.first().is_some_and(|t| t.kind == Kind::Branch) {
        return branch(toks, st).map(Done::Branch);
    }
    match leftmost(toks, st)? {
        Leftmost::Branch(text, inner) => branch(&inner, st)
            .map(Done::Branch)
            .map_err(|e| inside(&text, e, st).at(toks[0].at)),
        Leftmost::Value(v) => Ok(Done::Value(v)),
        Leftmost::Not => evaluate(toks, st).map(Done::Value),
    }
}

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
