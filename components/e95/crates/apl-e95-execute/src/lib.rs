//! Execute `⍎R` (APL2 Language Reference, chapter 5, "Execute"): the
//! statement the character vector R represents, evaluated, its
//! expressions left to right; no value when it is empty or calls a
//! function that gives none. An error inside it is reported with the
//! statement and its caret, then where the execute was. A branch may
//! be executed only by an execute leftmost in its statement and not
//! applied by an operator: otherwise SYNTAX ERROR, or DOMAIN ERROR
//! under an operator.

mod inside;
mod leftmost;
mod text;

use apl_e95_eval::{evaluate, statements};
use apl_e95_lex::{Kind, Tok};
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

pub use inside::inside;
pub use leftmost::{Leftmost, leftmost};
use text::text;

/// `⍎r`, applied directly or, when `direct` is false, by an operator:
/// its value and whether it is shy, if it has one.
///
/// # Errors
/// RANK ERROR for an array above rank 1, DOMAIN ERROR for one not of
/// characters; a branch as above; what the statement reports.
pub fn execute(r: &Array, direct: bool, st: &mut State) -> AplResult<Option<(Array, bool)>> {
    let text = text(r)?;
    let list = statements(&text).map_err(|e| inside(&text, e, st))?;
    run(&text, &list, direct, st)
}

/// The expressions of `text`, run left to right: a value not the last
/// and not assigned is shown, as at the keyboard; the last's is the
/// value. A branch among them is an error.
fn run(
    text: &str,
    list: &[Vec<Tok>],
    direct: bool,
    st: &mut State,
) -> AplResult<Option<(Array, bool)>> {
    let mut value = None;
    for toks in list {
        if let Some(t) = toks.first().filter(|t| t.kind == Kind::Branch) {
            let kind = if direct {
                ErrorKind::Syntax
            } else {
                ErrorKind::Domain
            };
            return Err(inside(text, AplError::new(kind).at(t.at), st));
        }
        if let Some((a, false)) = value.take() {
            st.shown.push(a);
        }
        value = evaluate(toks, st).map_err(|e| inside(text, e, st))?;
    }
    Ok(value)
}
