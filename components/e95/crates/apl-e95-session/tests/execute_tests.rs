//! Execute `⍎R` as the APL2 Language Reference (1994) gives it: the
//! statement a character vector represents, evaluated; no value for an
//! empty one; an error reported inside it and where the execute was;
//! and a branch only from an execute leftmost in its statement.

use apl_e95_session::Session;

/// Every output line of the last of `lines`, run in one session.
fn last(lines: &[&str]) -> String {
    let mut s = Session::default();
    let mut out = Vec::new();
    for l in lines {
        out = s.respond(l).lines;
    }
    out.join("\n")
}

/// The first output line of `lines`' last: an error's name.
fn error(lines: &[&str]) -> String {
    last(lines).lines().next().unwrap_or_default().to_string()
}

#[test]
fn the_statement_is_evaluated() {
    assert_eq!(last(&["⍎'⍳4'"]), "1 2 3 4");
    assert_eq!(last(&["1+⍎'⍳4'"]), "2 3 4 5");
    assert_eq!(last(&["⍎'195÷5×13'"]), "3");
    assert_eq!(last(&["⍎'''AGNES'''"]), "AGNES");
    assert_eq!(last(&["X←7", "⍎'X'"]), "7");
    assert_eq!(last(&["⍎,'5'"]), "5");
    assert_eq!(last(&["⍎'5'"]), "5");
}

#[test]
fn an_assignment_executed_shows_nothing() {
    assert_eq!(last(&["⍎'MATRIX←3 3⍴⍳9'"]), "");
    assert_eq!(last(&["⍎'MATRIX←3 3⍴⍳9'", "MATRIX"]), "1 2 3\n4 5 6\n7 8 9");
    assert_eq!(last(&["Y←⍎'Z←4'", "Y,Z"]), "4 4");
}

#[test]
fn a_valueless_statement_has_no_value() {
    assert_eq!(last(&["⍎''"]), "");
    assert_eq!(error(&["S←⍎''"]), "VALUE ERROR");
    let f = ["∇F X", "Y←X∇"];
    assert_eq!(last(&[f[0], f[1], "⍎'F 2'"]), "");
    assert_eq!(error(&[f[0], f[1], "S←⍎'F 2'"]), "VALUE ERROR");
    assert_eq!(last(&["V←⍳0", "⍎(0=⍴V)/'''EMPTY'''"]), "EMPTY");
    assert_eq!(last(&["CTR←0", "⍎(1=CTR)/'124'"]), "");
}

#[test]
fn an_error_is_shown_inside_and_at_the_execute() {
    assert_eq!(
        last(&["⍎'2÷0'"]),
        "DOMAIN ERROR\n      2÷0\n       ^\n      ⍎'2÷0'\n      ^"
    );
    assert_eq!(
        last(&["1+⍎'2÷0'"]),
        "DOMAIN ERROR\n      2÷0\n       ^\n      1+⍎'2÷0'\n        ^"
    );
    assert_eq!(error(&["⍎2 2⍴'AB'"]), "RANK ERROR");
    assert_eq!(error(&["⍎1 2"]), "DOMAIN ERROR");
    assert_eq!(error(&["⍎'AB' 'CD'"]), "DOMAIN ERROR");
}

#[test]
fn diamonds_run_left_to_right() {
    assert_eq!(last(&["⍎'A←1 ⋄ A←A+1'", "A"]), "2");
    assert_eq!(last(&["⍎'1 ⋄ 2'"]), "1\n2");
    assert_eq!(last(&["X←⍎'1 ⋄ 2'"]), "1");
    assert_eq!(last(&["X←⍎'1 ⋄ 2'", "X"]), "2");
}

#[test]
fn a_branch_only_from_the_leftmost_execute() {
    let f = ["∇Z←F", "Z←1", "⍎'→L1'", "Z←2", "L1:Z←Z+10∇"];
    assert_eq!(last(&[f[0], f[1], f[2], f[3], f[4], "F"]), "11");
    assert_eq!(error(&["2+⍎'→1'"]), "SYNTAX ERROR");
    assert_eq!(
        last(&["2+⍎'→1'"]),
        "SYNTAX ERROR\n      →1\n      ^\n      2+⍎'→1'\n        ^"
    );
    assert_eq!(error(&["⍎¨'2+2' '→1'"]), "DOMAIN ERROR");
    assert_eq!(last(&["⍎¨'2+2' '3×3'"]), "4 9");
}
