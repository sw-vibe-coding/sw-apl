//! A line's statements, and one evaluated.

use apl_e95_bind::{Cell, settle};
use apl_e95_lex::{Kind, Tok, lex};
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

use crate::bracket::brackets;
use crate::push::cell;

/// The statements of `line`, split at its diamonds, left to right.
/// Each keeps its tokens' columns in the whole line.
///
/// # Errors
/// What the lexer reports.
pub fn statements(line: &str) -> AplResult<Vec<Vec<Tok>>> {
    let toks = lex(line)?;
    Ok(toks
        .split(|t| t.kind == Kind::Diamond)
        .map(<[Tok]>::to_vec)
        .collect())
}

/// Evaluate one statement: its value, and whether it is shy (the
/// value of an assignment, which is not displayed), or `None` when it
/// has no value.
///
/// # Errors
/// The first error, with the column of its caret.
pub fn evaluate(toks: &[Tok], st: &mut State) -> AplResult<Option<(Array, bool)>> {
    let mut stack = Vec::new();
    let mut i = toks.len();
    while i > 0 {
        i -= 1;
        if toks[i].kind == Kind::RBrack {
            let (list, open) = brackets(toks, i, st)?;
            stack.push(Cell::Idx(list, toks[open].at));
            i = open;
        } else {
            let c = cell(&toks[i], stack.last(), st)?;
            stack.push(c);
        }
        let dop_next = i > 0 && toks[i - 1].kind == Kind::Glyph('.');
        settle(&mut stack, st, dop_next)?;
    }
    stack.push(Cell::Edge);
    settle(&mut stack, st, false)?;
    finish(&stack)
}

/// What is left when the statement is bound: nothing, or one array.
fn finish(stack: &[Cell]) -> AplResult<Option<(Array, bool)>> {
    match stack {
        [Cell::Edge] => Ok(None),
        [Cell::Noun { a, shy, .. }, Cell::Edge] => Ok(Some((a.clone(), *shy))),
        _ => {
            let at = stack.iter().rev().nth(1).map_or(0, Cell::at);
            Err(AplError::new(ErrorKind::Syntax).at(at))
        }
    }
}
