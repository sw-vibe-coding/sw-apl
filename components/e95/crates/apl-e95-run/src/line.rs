//! A line's statements, run.

use apl_e95_call::Done;
use apl_e95_display::display;
use apl_e95_eval::statements;
use apl_e95_lex::Tok;
use apl_e95_state::State;
use apl_e95_value::{AplResult, Array};

use crate::report::report;

/// Run `line`'s statements left to right: what each shows, up to the
/// first error's report.
pub fn run(line: &str, st: &mut State) -> Vec<String> {
    let mut lines = Vec::new();
    st.executed.clear();
    let list = match statements(line) {
        Ok(list) => list,
        Err(e) => return report(&e, line, None, Vec::new()),
    };
    for toks in list {
        let result = statement(&toks, st);
        show(&mut lines, st);
        match result {
            Ok((Some((a, false)), _)) => lines.extend(display(&a, st.pp)),
            Ok((_, true)) => break,
            Ok(_) => {}
            Err(e) => {
                let executed = std::mem::take(&mut st.executed);
                return [lines, report(&e, line, st.site.take(), executed)].concat();
            }
        }
    }
    lines
}

/// One statement: its value and whether it is shy, and whether it was
/// a branch that ends the line -- with no function suspended there is
/// nowhere for it to go. A branch to an empty vector goes on.
fn statement(toks: &[Tok], st: &mut State) -> AplResult<(Option<(Array, bool)>, bool)> {
    Ok(match apl_e95_call::statement(toks, st)? {
        Done::Branch(to) => (None, to.is_some()),
        Done::Value(v) => (v, false),
    })
}

/// What `⎕←`, and the lines of defined functions, showed.
fn show(lines: &mut Vec<String>, st: &mut State) {
    for a in std::mem::take(&mut st.shown) {
        lines.extend(display(&a, st.pp));
    }
}
