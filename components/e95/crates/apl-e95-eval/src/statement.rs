//! A line's statements, and one evaluated.

use apl_e95_bind::{Cell, settle};
use apl_e95_lex::{Kind, Tok, lex};
use apl_e95_selective::specify;
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

use crate::bracket::{brackets, targets};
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
        i = push(toks, i - 1, &mut stack, st)?;
        // A dyadic operator next on the left takes the array on top as
        // its right operand: the dot, or a defined one with two.
        let dop_next = i > 0
            && match &toks[i - 1].kind {
                Kind::Glyph(c) => *c == '.',
                Kind::Name(name) => st
                    .fns
                    .get(name)
                    .is_some_and(|d| d.header.operands.len() == 2),
                _ => false,
            };
        settle(&mut stack, st, dop_next)?;
    }
    stack.push(Cell::Edge);
    settle(&mut stack, st, false)?;
    finish(&stack)
}

/// Push the token at `i`, or the bracket or vector-assignment names
/// that end there, and give back where the next token to push ends.
fn push(toks: &[Tok], i: usize, stack: &mut Vec<Cell>, st: &mut State) -> AplResult<usize> {
    let assigning = matches!(stack.last(), Some(Cell::Asgn(_)));
    if let Some(start) = specify(toks, i, stack, st, evaluate)? {
        return Ok(start);
    }
    if toks[i].kind == Kind::RBrack {
        let (list, open) = brackets(toks, i, st)?;
        stack.push(Cell::Idx(list, toks[open].at));
        return Ok(open);
    }
    if toks[i].kind == Kind::RParen
        && assigning
        && let Some((names, open)) = targets(toks, i)
    {
        stack.push(Cell::Target(names, toks[open].at));
        return Ok(open);
    }
    match cell(&toks[i], stack.last(), st)? {
        Some(c) => stack.push(c),
        None if i == 0 && stack.is_empty() => {}
        None => return Err(AplError::new(ErrorKind::Value).at(toks[i].at)),
    }
    Ok(i)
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
