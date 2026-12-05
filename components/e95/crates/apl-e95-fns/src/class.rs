//! A name's class, and expunging one.

use apl_e95_defn::is_name;
use apl_e95_state::State;
use apl_e95_svar::QUADS;

/// `⎕NC` of one name: ¯1 not a name or no distinguished name (E) has,
/// 0 unused, 1 a label, 2 a variable, 3 a function.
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
    if !is_name(name) {
        -1
    } else if st.labels.iter().any(|l| l == name) {
        1
    } else if st.vars.contains_key(name) {
        2
    } else if st.fns.contains_key(name) {
        3
    } else {
        0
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
