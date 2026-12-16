//! A token as the cell it pushes.

use apl_e95_apply::Func;
use apl_e95_bind::{Cell, Op};
use apl_e95_fns::FNQUADS;
use apl_e95_lex::{Kind, Tok};
use apl_e95_state::State;
use apl_e95_svar::QUADS;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item};

/// The cell `token` pushes onto a stack whose top is `top`: a name on
/// the left of an assignment arrow is its target, anything else named
/// is its value now; `None` for a niladic function that gave no
/// result.
///
/// # Errors
/// VALUE ERROR for a name with no value; SYNTAX ERROR for what (E)
/// cannot yet take here.
pub fn cell(token: &Tok, top: Option<&Cell>, st: &mut State) -> AplResult<Option<Cell>> {
    let at = token.at;
    let target = matches!(top, Some(Cell::Asgn(_)));
    let function = |n: &str| QUADS.contains(&n) || FNQUADS.contains(&n);
    let unset = || AplError::new(ErrorKind::Value).at(at);
    let cell = match &token.kind {
        Kind::Num(n) => Cell::noun(Array::number(*n), at),
        Kind::Cplx(z) => Cell::noun(Array::scalar(Item::Cplx(*z)), at),
        Kind::Str(text) => Cell::noun(literal(text), at),
        Kind::Name(name) if target => Cell::Target(name.clone(), at),
        Kind::Name(name) => return named(name, at, st),
        Kind::Quad(name) if target => Cell::Target(format!("⎕{name}"), at),
        Kind::Quad(name) if function(name) => Cell::Fun(Func::Sys(name.clone()), at),
        Kind::Quad(name) if !name.is_empty() => Cell::noun(st.sys(name).ok_or_else(unset)?, at),
        Kind::Glyph(c) => glyph(*c, at),
        Kind::LParen => Cell::LParen(at),
        Kind::RParen => Cell::RParen(at),
        Kind::Assign => Cell::Asgn(at),
        _ => return Err(AplError::new(ErrorKind::Syntax).at(at)),
    };
    Ok(Some(cell))
}

/// A name's cell: a variable's value; a defined function, or, for a
/// niladic one, what calling it now gives.
fn named(name: &str, at: usize, st: &mut State) -> AplResult<Option<Cell>> {
    if let Some(a) = st.vars.get(name) {
        return Ok(Some(Cell::noun(a.clone(), at)));
    }
    if let Some(f) = st.operands.get(name) {
        return Ok(Some(Cell::Fun(f.clone(), at)));
    }
    let Some(defn) = st.fns.get(name) else {
        return Err(AplError::new(ErrorKind::Value).at(at));
    };
    let op = || Op::Named(name.to_string());
    match defn.header.operands.len() {
        1 => return Ok(Some(Cell::Mop(op(), None, at))),
        2 => return Ok(Some(Cell::Dop(op(), at))),
        _ => {}
    }
    if defn.header.right.is_some() {
        return Ok(Some(Cell::Fun(Func::Defined(name.to_string()), at)));
    }
    let z = (st.hooks.call)(name, None, None, None, st).map_err(|e| e.at(at))?;
    Ok(z.map(|a| Cell::noun(a, at)))
}

/// A quoted literal: a character scalar when it holds one character,
/// and an empty one an empty vector of characters.
fn literal(text: &[char]) -> Array {
    match text {
        [c] => Array::scalar(Item::Char(*c)),
        [] => Array {
            proto: Some(Box::new(Item::Char(' '))),
            ..Array::vector(Vec::new())
        },
        _ => Array::vector(text.iter().map(|&c| Item::Char(c)).collect()),
    }
}

/// A primitive's glyph as an operator or a function. The jot stands
/// as a function, the outer product's left operand.
fn glyph(c: char, at: usize) -> Cell {
    match c {
        '/' | '\\' | '⌿' | '⍀' | '¨' => Cell::Mop(Op::Prim(c), None, at),
        '.' => Cell::Dop(Op::Prim(c), at),
        _ => Cell::Fun(Func::Prim(c, None), at),
    }
}
