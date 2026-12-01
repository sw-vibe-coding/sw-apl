//! The rules that bind arrays: brackets, strands, parentheses and
//! assignment.

use apl_e95_apply::{Func, index};
use apl_e95_cell::{Cell, splice, strand, top};
use apl_e95_state::State;
use apl_e95_value::AplResult;

/// One of the arrays' rules, if one applies.
pub(crate) fn bound(stack: &mut Vec<Cell>, st: &mut State, dop_next: bool) -> AplResult<bool> {
    let Some(cells) = top(stack, 3).or_else(|| top(stack, 2)) else {
        return Ok(false);
    };
    let found = match (brackets(&cells, st)?, grouped(&cells, dop_next)) {
        (Some(found), _) | (None, Some(found)) => Some(found),
        (None, None) => assigned(&cells, st)?,
    };
    let Some((count, cell)) = found else {
        return Ok(false);
    };
    splice(stack, 0, count, cell);
    Ok(true)
}

/// A bracket on the right of an array indexes it; on the right of a
/// function or operator it is the axis.
fn brackets(cells: &[&Cell], st: &State) -> AplResult<Option<(usize, Cell)>> {
    let cell = match cells {
        [Cell::Noun { a, at, .. }, Cell::Idx(list, _), ..] => {
            Cell::noun(index(a, list, st.io).map_err(|e| e.at(*at))?, *at)
        }
        [Cell::Fun(Func::Prim(g, None), at), Cell::Idx(list, _), ..] => {
            Cell::Fun(Func::Prim(*g, Some(Cell::axis(list, *at)?)), *at)
        }
        [Cell::Mop(c, None, at), Cell::Idx(list, _), ..] => {
            Cell::Mop(*c, Some(Cell::axis(list, *at)?), *at)
        }
        _ => return Ok(None),
    };
    Ok(Some((2, cell)))
}

/// Arrays side by side make a strand, unless the one on top is a
/// dyadic operator's right operand; parentheses close.
fn grouped(cells: &[&Cell], dop_next: bool) -> Option<(usize, Cell)> {
    Some(match cells {
        [Cell::Noun { a, at, .. }, Cell::Noun { a: b, open, .. }, ..] if !dop_next => {
            let a = strand(a.clone(), b.clone(), *open);
            (
                2,
                Cell::Noun {
                    a,
                    open: true,
                    shy: false,
                    at: *at,
                },
            )
        }
        [Cell::LParen(_), Cell::Noun { a, at, .. }, Cell::RParen(_)] => {
            (3, Cell::noun(a.clone(), *at))
        }
        [Cell::LParen(_), Cell::Fun(f, at), Cell::RParen(_)] => (3, Cell::Fun(f.clone(), *at)),
        _ => return None,
    })
}

/// `name←a`: a variable, a system variable, or `⎕←`, shown. Its value
/// stays, shy.
fn assigned(cells: &[&Cell], st: &mut State) -> AplResult<Option<(usize, Cell)>> {
    let [Cell::Target(name, at), Cell::Asgn(_), Cell::Noun { a, .. }] = cells else {
        return Ok(None);
    };
    match name.strip_prefix('⎕') {
        Some("") => st.shown.push(a.clone()),
        Some(sys) => st.set_sys(sys, a).map_err(|e| e.at(*at))?,
        None => drop(st.vars.insert(name.clone(), a.clone())),
    }
    Ok(Some((
        3,
        Cell::Noun {
            a: a.clone(),
            open: false,
            shy: true,
            at: *at,
        },
    )))
}
