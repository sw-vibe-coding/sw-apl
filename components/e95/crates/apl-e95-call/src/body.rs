//! The function's lines, run.

use apl_e95_defn::{Defn, Header};
use apl_e95_eval::{evaluate, statements};
use apl_e95_lex::Kind;
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

use crate::DEPTH;

use crate::branch::branch;

/// Whether a function headed `h` may be called with these arguments
/// now.
///
/// # Errors
/// SYNTAX ERROR for a left argument a monadic function cannot take, or
/// an argument count the header does not give; WS FULL past the depth.
pub fn admit(h: &Header, l: Option<&Array>, r: Option<&Array>, st: &State) -> AplResult<()> {
    if (l.is_some() && h.left.is_none()) || (r.is_some() != h.right.is_some()) {
        return Err(AplError::new(ErrorKind::Syntax));
    }
    if st.depth >= DEPTH {
        return Err(AplError::new(ErrorKind::WsFull));
    }
    Ok(())
}

/// Run the lines from the first until a branch leaves the function or
/// the last ends. An error is reported where it was, the first time
/// it passes a line.
///
/// # Errors
/// What a line reports.
pub fn body(defn: &Defn, st: &mut State) -> AplResult<()> {
    let mut n = 1;
    while (1..=defn.lines.len()).contains(&n) {
        n = line(defn, n, st).map_err(|e| sited(e, defn, n, st))?;
    }
    Ok(())
}

/// Run line `n`'s statements: the line a branch goes to, or the next.
/// A value not assigned is shown, as `⎕←` shows it.
fn line(defn: &Defn, n: usize, st: &mut State) -> AplResult<usize> {
    for toks in statements(defn.statement(n))? {
        if toks.first().is_some_and(|t| t.kind == Kind::Branch) {
            match branch(&toks, st)? {
                Some(target) => return Ok(target),
                None => continue,
            }
        }
        if let Some((a, false)) = evaluate(&toks, st)? {
            st.shown.push(a);
        }
    }
    Ok(n + 1)
}

/// Record where `e` was, if no deeper function has: the line as the
/// report shows it, `F[n] text`, and the caret's column in it.
fn sited(e: AplError, defn: &Defn, n: usize, st: &mut State) -> AplError {
    if st.site.is_none() {
        let text = &defn.lines[n - 1];
        let label = text.chars().count() - defn.statement(n).chars().count();
        let shown = format!("{}[{n}] {text}", defn.header.name);
        let head = shown.chars().count() - text.chars().count();
        st.site = Some((shown, head + label + e.caret.unwrap_or(0)));
    }
    e
}
