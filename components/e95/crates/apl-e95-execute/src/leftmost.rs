//! An execute leftmost in its statement, which may branch.

use apl_e95_eval::{evaluate, statements};
use apl_e95_lex::{Kind, Tok};
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

use crate::inside::inside;
use crate::text::text;

/// What a statement beginning with an execute did.
#[derive(Debug)]
pub enum Leftmost {
    /// The statement does not begin with an execute applied directly.
    Not,
    /// The executed text, and the branch it is, for the caller to take.
    Branch(String, Vec<Tok>),
    /// The executed statement's value and whether it is shy, if any.
    Value(Option<(Array, bool)>),
}

/// The statement `toks`, if it begins with `⍎` with no operator: its
/// argument evaluated and executed, keeping whether its value is shy,
/// or the branch it is.
///
/// # Errors
/// VALUE ERROR when the argument has no value; what the execute
/// reports, with its caret at the `⍎`.
pub fn leftmost(toks: &[Tok], st: &mut State) -> AplResult<Leftmost> {
    let [first, next, ..] = toks else {
        return Ok(Leftmost::Not);
    };
    if first.kind != Kind::Glyph('⍎') || operated(next) {
        return Ok(Leftmost::Not);
    }
    let Some((r, _)) = evaluate(&toks[1..], st)? else {
        return Err(AplError::new(ErrorKind::Value).at(next.at));
    };
    let text = text(&r).map_err(|e| e.at(first.at))?;
    let list = statements(&text).map_err(|e| inside(&text, e, st).at(first.at))?;
    if let [one] = list.as_slice()
        && one.first().is_some_and(|t| t.kind == Kind::Branch)
    {
        return Ok(Leftmost::Branch(text, one.clone()));
    }
    crate::execute(&r, true, st)
        .map(Leftmost::Value)
        .map_err(|e| e.at(first.at))
}

/// Whether the token after the `⍎` makes it an operand or gives it an
/// axis, so that it is not applied directly.
fn operated(next: &Tok) -> bool {
    matches!(
        next.kind,
        Kind::Glyph('/' | '\\' | '⌿' | '⍀' | '¨' | '.') | Kind::LBrack
    )
}
