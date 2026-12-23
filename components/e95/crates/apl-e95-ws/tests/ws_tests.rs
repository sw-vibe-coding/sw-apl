//! A workspace written as APL2 and read back: every value the same,
//! nested and mixed ones too, the functions with their fix times, the
//! system variables a workspace keeps.

use apl_e95_eval::{evaluate, statements};
use apl_e95_state::{Hooks, State};
use apl_e95_value::Array;
use apl_e95_ws::{literal, load, text};

fn state() -> State {
    State {
        hooks: Hooks {
            call: apl_e95_call::call,
            ..Hooks::default()
        },
        ..State::default()
    }
}

fn value(expr: &str, st: &mut State) -> Array {
    evaluate(&statements(expr).unwrap()[0], st)
        .unwrap()
        .unwrap()
        .0
}

#[test]
fn every_value_comes_back_the_same() {
    let mut st = state();
    for expr in [
        "5",
        "¯3",
        "0.1",
        "¯2.5E¯7",
        "1E20",
        "'A'",
        "''''",
        "1 2 3",
        "'TEXT'",
        "'IT''S'",
        ",7",
        ",'X'",
        "⍳0",
        "2 3⍴⍳6",
        "2 2⍴'ABCD'",
        "(1 2) 3 (4 'X')",
        "⊂1 2 3",
        "1 'A' 2.5",
        "2 2⍴(1 2) 'B' 3 (2 2⍴⍳4)",
        "⊂⊂'AB'",
        ",⊂1 2",
        "3 1⍴'A' 'B' 'C'",
        "(⊂'AB') 'C'",
        "1 0⍴0",
        "''",
        "0 3⍴'ABC'",
        "0⍴⊂1 'A'",
        "3J4",
        "1 ¯2.5J0.125 3",
        "*0J1",
    ] {
        let a = value(expr, &mut st);
        let again = literal(&a);
        assert_eq!(value(&again, &mut st), a, "{expr} written {again}");
    }
}

#[test]
fn a_workspace_is_written_and_read_back() {
    let mut st = state();
    for line in ["A←(1 2) 'X'", "B←2 2⍴'ABCD'", "⎕IO←0", "⎕PP←5", "⎕FC←',.'"] {
        let _ = apl_e95_run::run(line, &mut st);
    }
    let fixed = apl_e95_fns::fix(&["Z←F X".to_string(), "L:Z←X+1".to_string()], &mut st);
    assert_eq!(fixed, Ok("F".to_string()));
    let written = text(&st, "2026-12-05 9.43.50 (GMT)");
    assert!(written.starts_with("⍝ sw-apl2 workspace"));
    assert!(written.contains("\n⍝!MODES (E)\n⍝!SAVED 2026-12-05 9.43.50 (GMT)\n"));
    let mut back = state();
    assert_eq!(
        load(&written, &mut back),
        Ok("2026-12-05 9.43.50 (GMT)".to_string())
    );
    assert_eq!(back.vars, st.vars);
    assert_eq!((back.io, back.pp), (0, 5));
    assert!(written.contains("\n⎕FC←',.'\n"));
    assert_eq!(back.fc, [',', '.']);
    assert_eq!(back.fns["F"].cr(), ["Z←F X", "L:Z←X+1"]);
}

#[test]
fn only_an_e_workspace_loads() {
    let mut st = state();
    assert_eq!(
        load("⍝ sw-apl workspace\n⍝!MODES (A)(B)\nX←1\n", &mut st),
        Err("WS INVALID".to_string())
    );
    assert_eq!(
        load("⍝ x\n⍝!MODES (E)\nX←1 2+1 2 3\n", &mut st),
        Err("WS INVALID".to_string())
    );
}
