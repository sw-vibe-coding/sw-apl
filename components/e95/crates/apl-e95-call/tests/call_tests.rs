//! A branch's target, and a call's locals given back, as the APL2
//! Language Reference (1994) chapter 7 describes them.

use apl_e95_call::{branch, call};
use apl_e95_defn::Defn;
use apl_e95_eval::statements;
use apl_e95_state::{Hooks, State};
use apl_e95_value::{Array, Number};

fn target(text: &str) -> Option<usize> {
    let mut st = State::default();
    branch(&statements(text).unwrap()[0], &mut st).unwrap()
}

#[test]
fn a_branch_goes_to_its_first_item_or_on() {
    assert_eq!(target("→3"), Some(3));
    assert_eq!(target("→5 2"), Some(5));
    assert_eq!(target("→⍳0"), None, "an empty vector goes on");
    assert_eq!(target("→"), Some(0), "a bare branch leaves");
    assert_eq!(target("→¯1"), Some(0), "outside the function: leaves");
    assert_eq!(target("1+2"), None, "not a branch");
}

#[test]
fn a_call_gives_back_what_its_locals_meant() {
    let mut st = State {
        hooks: Hooks {
            call,
            ..Hooks::default()
        },
        ..State::default()
    };
    let lines: Vec<String> = ["Z←F X;Y", "Y←X×2", "Z←Y+1"].map(String::from).to_vec();
    st.fns.insert("F".into(), Defn::fix(&lines, "").unwrap());
    st.vars.insert("Y".into(), Array::number(Number::Int(7)));
    let z = call(
        "F",
        None,
        None,
        Some(&Array::number(Number::Int(5))),
        &mut st,
    )
    .unwrap();
    assert_eq!(z, Some(Array::number(Number::Int(11))));
    assert_eq!(st.vars.get("Y"), Some(&Array::number(Number::Int(7))));
    assert!(!st.vars.contains_key("X") && !st.vars.contains_key("Z"));
    assert!(
        call(
            "F",
            None,
            Some(&Array::number(Number::Int(1))),
            None,
            &mut st
        )
        .is_err()
    );
}
