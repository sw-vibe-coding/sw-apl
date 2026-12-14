//! A name's class, and expunging one.

use apl_e95_defn::is_name;
use apl_e95_state::State;
use apl_e95_svar::QUADS;

/// `⎕NC` of one name: ¯1 not a name or no distinguished name (E) has,
/// 0 unused, 1 a label, 2 a variable, 3 a function, 4 an operator.
pub fn name_class(name: &str, st: &mut State) -> i64 {
    if let Some(sys) = name.strip_prefix('⎕') {
        return if st.sys(sys).is_some() {
            2
        } else if QUADS.contains(&sys) || crate::FNQUADS.contains(&sys) {
            3
        } else {
            -1
        };
    }
    match st.fns.get(name) {
        _ if !is_name(name) => -1,
        _ if st.labels.iter().any(|l| l == name) => 1,
        _ if st.vars.contains_key(name) => 2,
        Some(defn) => 3 + i64::from(!defn.header.operands.is_empty()),
        None => 3 * i64::from(st.operands.contains_key(name)),
    }
}

/// `⎕EX` of one name: 1 when the name is free afterward, 0 when it
/// cannot be expunged (a label, a distinguished name, not a name).
pub fn expunge(name: &str, st: &mut State) -> i64 {
    if !is_name(name) || st.labels.iter().any(|l| l == name) {
        return 0;
    }
    st.vars.remove(name);
    st.fns.remove(name);
    1
}
