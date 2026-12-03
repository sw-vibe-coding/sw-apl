//! A token as the cell it pushes.

use apl_e95_apply::Func;
use apl_e95_bind::Cell;
use apl_e95_lex::{Kind, Tok};
use apl_e95_state::State;
use apl_e95_svar::QUADS;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item};

/// The cell `token` pushes onto a stack whose top is `top`: a name on
/// the left of an assignment arrow is its target, anything else named
/// is its value now.
///
/// # Errors
/// VALUE ERROR for a name with no value; SYNTAX ERROR for what (E)
/// cannot yet take here.
pub fn cell(token: &Tok, top: Option<&Cell>, st: &State) -> AplResult<Cell> {
    let at = token.at;
    let target = matches!(top, Some(Cell::Asgn(_)));
    let value = |v: Option<Array>| {
        v.map(|a| Cell::noun(a, at))
            .ok_or_else(|| AplError::new(ErrorKind::Value).at(at))
    };
    match &token.kind {
        Kind::Num(n) => Ok(Cell::noun(Array::number(*n), at)),
        Kind::Str(text) => Ok(Cell::noun(literal(text), at)),
        Kind::Name(name) if target => Ok(Cell::Target(name.clone(), at)),
        Kind::Name(name) => value(st.vars.get(name).cloned()),
        Kind::Quad(name) if target => Ok(Cell::Target(format!("⎕{name}"), at)),
        Kind::Quad(name) if QUADS.contains(&name.as_str()) => {
            Ok(Cell::Fun(Func::Sys(name.clone()), at))
        }
        Kind::Quad(name) if !name.is_empty() => value(st.sys(name)),
        Kind::Glyph(c) => Ok(glyph(*c, at)),
        Kind::LParen => Ok(Cell::LParen(at)),
        Kind::RParen => Ok(Cell::RParen(at)),
        Kind::Assign => Ok(Cell::Asgn(at)),
        _ => Err(AplError::new(ErrorKind::Syntax).at(at)),
    }
}

/// A quoted literal: a character scalar when it holds one character.
fn literal(text: &[char]) -> Array {
    match text {
        [c] => Array::scalar(Item::Char(*c)),
        _ => Array::vector(text.iter().map(|&c| Item::Char(c)).collect()),
    }
}

/// A primitive's glyph as an operator or a function. The jot stands
/// as a function, the outer product's left operand.
fn glyph(c: char, at: usize) -> Cell {
    match c {
        '/' | '\\' | '⌿' | '⍀' | '¨' => Cell::Mop(c, None, at),
        '.' => Cell::Dop(c, at),
        _ => Cell::Fun(Func::Prim(c, None), at),
    }
}
