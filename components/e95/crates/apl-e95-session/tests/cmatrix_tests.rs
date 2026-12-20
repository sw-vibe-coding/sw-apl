//! Matrix divide `L⌹R` and matrix inverse `⌹R` when an argument holds
//! a complex number, as the APL2 Language Reference (1994) gives
//! them: least squares, a vector as one column, a scalar as 1 by 1.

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

const R: &str = "R←2 2⍴0J1 0 0 2";

// A column holding a complex number is laid out on its J, so the 4
// under 0J¯2 is padded to the width of the column.
#[test]
fn divide_solves_the_equations() {
    assert_eq!(last(&[R, "1 4⌹R"]), "0J¯1 2");
    assert_eq!(last(&[R, "L←2 2⍴1 2 4 8", "L⌹R"]), "0J¯1 0J¯2\n2    4   ");
    assert_eq!(last(&[R, "L←2 2⍴1 2 4 8", "L≡R+.×L⌹R"]), "1");
}

#[test]
fn inverse_of_a_nonsingular_matrix() {
    assert_eq!(last(&[R, "(⌹R)≡2 2⍴0J¯1 0 0 0.5"]), "1");
    assert_eq!(last(&[R, "(⌹R)≡(2 2⍴1 0 0 1)⌹R"]), "1");
    assert_eq!(last(&[R, "(2 2⍴1 0 0 1)≡R+.×⌹R"]), "1");
    assert_eq!(last(&["⌹0J2"]), "0J¯0.5");
}

#[test]
fn least_squares_with_more_rows_than_columns() {
    assert_eq!(last(&["R←3 1⍴1 0J1 1", "1 0J1 2⌹R"]), "1.333333333");
    assert_eq!(last(&["⍴(3 2⍴⍳6)⌹3 1⍴1 0J1 1"]), "1 2");
    assert_eq!(last(&["V←0J1 1", "1=(⌹V)+.×V"]), "1");
    assert_eq!(last(&["⌹0J1 1"]), "0J¯0.5 0.5");
}

#[test]
fn errors_as_the_reference_gives_them() {
    assert_eq!(error(&["⌹2 2⍴0J1 0J1 1 1"]), "DOMAIN ERROR");
    assert_eq!(error(&["⌹2 3⍴0J1"]), "DOMAIN ERROR");
    assert_eq!(error(&["1 2 3⌹2 2⍴0J1 0 0 1"]), "LENGTH ERROR");
    assert_eq!(error(&["⌹2 2 2⍴0J1"]), "RANK ERROR");
    assert_eq!(error(&["⌹(1 2) 0J1"]), "DOMAIN ERROR");
    assert_eq!(last(&["1 4⌹2 2⍴1 0 0 2"]), "1 2");
}
