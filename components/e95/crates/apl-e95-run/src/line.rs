//! A line's statements, run.

use apl_e95_call::branch;
use apl_e95_display::display;
use apl_e95_eval::{evaluate, statements};
use apl_e95_lex::{Kind, Tok};
use apl_e95_state::State;
use apl_e95_value::{AplResult, Array};

use crate::report::report;

/// Run `line`'s statements left to right: what each shows, up to the
/// first error's report.
pub fn run(line: &str, st: &mut State) -> Vec<String> {
    let mut lines = Vec::new();
    let list = match statements(line) {
        Ok(list) => list,
        Err(e) => return report(&e, line, None),
    };
    for toks in list {
        let result = statement(&toks, st);
        show(&mut lines, st);
        match result {
            Ok((Some((a, false)), _)) => lines.extend(display(&a, st.pp)),
            Ok((_, true)) => break,
            Ok(_) => {}
            Err(e) => return [lines, report(&e, line, st.site.take())].concat(),
        }
    }
    lines
}

/// One statement: its value and whether it is shy, and whether it was
/// a branch that ends the line -- with no function suspended there is
/// nowhere for it to go. A branch to an empty vector goes on.
fn statement(toks: &[Tok], st: &mut State) -> AplResult<(Option<(Array, bool)>, bool)> {
    if toks.first().is_some_and(|t| t.kind == Kind::Branch) {
        return Ok((None, branch(toks, st)?.is_some()));
    }
    Ok((evaluate(toks, st)?, false))
}

/// What `⎕←`, and the lines of defined functions, showed.
fn show(lines: &mut Vec<String>, st: &mut State) {
    for a in std::mem::take(&mut st.shown) {
        lines.extend(display(&a, st.pp));
    }
}
