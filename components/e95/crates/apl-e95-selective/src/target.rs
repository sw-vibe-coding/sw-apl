//! The name a left side assigns, and the pick, first and enlist
//! applied right at it.

use apl_e95_lex::{Kind, Tok};
use apl_e95_state::State;

use crate::side::opening;

/// What is applied right at the assigned name, nearest first: pick,
/// with its left argument's tokens; first; enlist.
pub(crate) enum Step {
    Pick(Vec<Tok>),
    First,
    Enlist,
}

/// The expression with the pick, first and enlist at its rightmost
/// name taken off, that name's place in it, and the steps taken off.
pub(crate) fn peeled(inner: &[Tok], st: &State) -> Option<(Vec<Tok>, usize, Vec<Step>)> {
    let mut toks = inner.to_vec();
    let mut t = rightmost(&toks)?;
    let mut steps = Vec::new();
    while t + 1 == toks.len() && t > 0 {
        let f = t - 1;
        let start = match toks[f].kind {
            Kind::Glyph('∊' | '↑') if f == 0 || !noun(&toks[f - 1], st) => f,
            Kind::Glyph('⊃') => argument(&toks, f, st),
            _ => break,
        };
        steps.push(match toks[f].kind {
            Kind::Glyph('∊') => Step::Enlist,
            Kind::Glyph('↑') => Step::First,
            _ if start == f => return None,
            _ => Step::Pick(toks[start..f].to_vec()),
        });
        toks.drain(start..t);
        t = start;
        if matches!(steps.last(), Some(Step::Enlist)) {
            break;
        }
    }
    Some((toks, t, steps))
}

/// The rightmost name, or system variable's name, outside brackets.
fn rightmost(toks: &[Tok]) -> Option<usize> {
    let mut depth = 0usize;
    for k in (0..toks.len()).rev() {
        match &toks[k].kind {
            Kind::RBrack => depth += 1,
            Kind::LBrack => depth = depth.saturating_sub(1),
            Kind::Name(_) | Kind::Quad(_) if depth == 0 => return Some(k),
            _ => {}
        }
    }
    None
}

/// Where the left argument of the function at `f` starts: the arrays
/// side by side on its left.
fn argument(toks: &[Tok], f: usize, st: &State) -> usize {
    let mut k = f;
    while k > 0 && noun(&toks[k - 1], st) {
        k = match toks[k - 1].kind {
            Kind::RParen | Kind::RBrack => opening(toks, k - 1).unwrap_or(0),
            _ => k - 1,
        };
    }
    k
}

/// Whether `t` ends an array.
fn noun(t: &Tok, st: &State) -> bool {
    match &t.kind {
        Kind::Num(_)
        | Kind::Cplx(_)
        | Kind::Str(_)
        | Kind::RParen
        | Kind::RBrack
        | Kind::Quad(_) => true,
        Kind::Name(n) => st.vars.contains_key(n),
        _ => false,
    }
}
