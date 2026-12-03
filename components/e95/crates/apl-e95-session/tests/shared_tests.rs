//! Shared variables and auxiliary processor 126 in a session, as the
//! APL2 System Services Reference (1994) chapter 21 and the Language
//! Reference's ⎕SVO, ⎕SVR and ⎕SVC show them. The names are given as a
//! matrix, one form ⎕SVO takes; the Reference's own examples use each.

use apl_e95_session::Session;

fn shared() -> Session {
    let mut s = Session::default();
    assert_eq!(s.respond("126 ⎕SVO 2 6⍴'CTL126DAT126'").lines, ["2 2"]);
    s
}

#[test]
fn ap_126_couples_a_control_and_a_data_variable() {
    let mut s = shared();
    assert_eq!(s.respond("⎕SVO 'CTL126'").lines, ["2"]);
    assert_eq!(
        s.respond("⎕SVC 2 6⍴'CTL126DAT126'").lines,
        ["1 1 1 1", "0 0 0 0"]
    );
    assert_eq!(s.respond("⎕SVO 'XYZ'").lines, ["0"]);
}

#[test]
fn asread_as_figure_68_shows_it() {
    let mut s = shared();
    let reply = s.respond("CTL126←101");
    assert!(reply.lines.is_empty());
    assert!(reply.picture.is_some(), "the screen shows the graphics");
    assert_eq!(s.respond("CTL126").lines, ["0 0 0 3 0 0 0 0"]);
    assert_eq!(s.respond("⎕SVR 2 6⍴'CTL126DAT126'").lines, ["2 1"]);
    assert_eq!(s.respond("⎕SVO 'CTL126'").lines, ["0"]);
}

#[test]
fn two_requests_as_figure_69_shows_them() {
    let mut s = shared();
    s.respond("CTL126←¯7 4,¯9");
    assert_eq!(s.respond("CTL126").lines, ["20 0 0 4 0 8 0 1 512 1 66 0 0"]);
}

#[test]
fn characters_go_in_the_data_variable_first() {
    let mut s = shared();
    s.respond("DAT126←'SALES'");
    s.respond("CTL126←502 10 90 5,101");
    assert_eq!(s.respond("CTL126").lines, ["0 0 0 0 0 0 0 3 0 0 0 0"]);
    s.respond("CTL126←¯1");
    assert_eq!(s.respond("16↑DAT126").lines, ["ASREAD  GSAREA  "]);
}

#[test]
fn a_picture_is_drawn_and_shown() {
    let mut s = shared();
    s.respond("CTL126←514 2,509 0 0,506 100 100");
    let reply = s.respond("CTL126←101");
    let picture = reply.picture.expect("shown");
    assert_eq!(picture.marks.len(), 1);
    assert_eq!(s.respond("CTL126").lines, ["0 0 0 3 0 0 0 0"]);
    assert!(s.respond("1+1").picture.is_none(), "only when asked for");
}

#[test]
fn other_processors_and_names_ap_126_refuses_are_only_offered() {
    let mut s = Session::default();
    assert_eq!(s.respond("127 ⎕SVO 'X'").lines, ["1"]);
    assert_eq!(s.respond("126 ⎕SVO 'ABC126'").lines, ["1"]);
    assert_eq!(s.respond("126 ⎕SVO 'CTL123456789'").lines, ["1"], "over 11");
    s.respond("X←5");
    assert_eq!(
        s.respond("X").lines,
        ["5"],
        "an offered variable is a variable"
    );
    assert_eq!(s.respond("⎕SVR 'X'").lines, ["1"]);
}

#[test]
fn seven_pairs_at_most() {
    let mut s = Session::default();
    for k in 1..=7 {
        assert_eq!(s.respond(&format!("126 ⎕SVO 'CTL{k}'")).lines, ["2"]);
    }
    assert_eq!(s.respond("126 ⎕SVO 'CTL8'").lines, ["1"]);
    assert_eq!(
        s.respond("126 ⎕SVO 'DAT7'").lines,
        ["2"],
        "the seventh pair's"
    );
}

#[test]
fn a_control_variables_value_when_shared_is_a_request() {
    let mut s = Session::default();
    s.respond("CTL1←0");
    s.respond("126 ⎕SVO 'CTL1'");
    assert_eq!(s.respond("CTL1").lines, ["0 0 0 0 0"]);
}

#[test]
fn clear_retracts_every_share() {
    let mut s = shared();
    s.respond(")CLEAR");
    assert_eq!(s.respond("⎕SVO 'CTL126'").lines, ["0"]);
}
