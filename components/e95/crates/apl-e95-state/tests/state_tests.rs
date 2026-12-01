use apl_e95_state::State;
use apl_e95_value::{Array, Number};

#[test]
fn a_clear_workspace_and_its_system_variables() {
    let mut s = State::default();
    assert_eq!(s.sys("IO"), Some(Array::number(Number::Int(1))));
    assert_eq!(s.sys("PP"), Some(Array::number(Number::Int(10))));
    assert!(s.set_sys("IO", &Array::number(Number::Int(2))).is_err());
    s.set_sys("IO", &Array::number(Number::Int(0)))
        .expect("0 is an origin");
    s.pw = 100;
    let clear = s.cleared();
    assert_eq!(
        (clear.io, clear.pw),
        (1, 100),
        "the print width is the session's"
    );
    assert!(s.sys("XX").is_none());
}
