//! The active workspace written out.

use crate::literal::literal;
use apl_e95_state::State;

/// `st` as a workspace file saved at `stamp`: the system variables a
/// workspace keeps (`⎕PW` is the session's), the variables in order,
/// then the functions, each closed by a del and its fix time.
#[must_use]
pub fn text(st: &State, stamp: &str) -> String {
    let mut out = vec![
        "⍝ sw-apl2 workspace. Re-executable APL2: loading it runs it.".to_string(),
        "⍝!MODES (E)".to_string(),
        format!("⍝!SAVED {stamp}"),
    ];
    for name in ["IO", "CT", "PP", "RL", "FC"] {
        if let Some(a) = st.sys(name) {
            out.push(format!("⎕{name}←{}", literal(&a)));
        }
    }
    out.extend(st.vars.iter().map(|(n, a)| format!("{n}←{}", literal(a))));
    for defn in st.fns.values() {
        let mut lines = defn.cr();
        lines[0] = format!("∇{}", lines[0]);
        out.extend(lines);
        out.push(format!("∇ {}", defn.stamp).trim_end().to_string());
    }
    out.push(String::new());
    out.join("\n")
}
