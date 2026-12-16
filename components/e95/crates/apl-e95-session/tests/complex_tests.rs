//! Complex numbers in (E) '95, as the APL2 Language Reference (1994)
//! gives them: constants in J, D and R notation, displayed in J; the
//! arithmetic functions on them; powers, roots and logarithms that
//! leave the reals; and the circle functions ¯12 to 12.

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

/// The first output line of `line`: an error's name.
fn error(line: &str) -> String {
    last(&[line]).lines().next().unwrap_or_default().to_string()
}

#[test]
fn constants_are_written_in_j_d_or_r_and_shown_in_j() {
    assert_eq!(last(&["3J4"]), "3J4");
    assert_eq!(last(&["¯2J¯4"]), "¯2J¯4");
    assert_eq!(last(&["2J0"]), "2");
    assert_eq!(last(&["1D90"]), "0J1");
    assert_eq!(last(&["1R1.5707963267948965"]), "0J1");
    assert_eq!(last(&["2D180"]), "¯2");
    assert_eq!(last(&["1.2E5J¯4E¯4"]), "120000J¯0.0004");
    assert_eq!(last(&["1 2J3 4"]), "1 2J3 4");
}

#[test]
fn a_part_far_smaller_than_the_other_is_not_shown() {
    assert_eq!(last(&["2J3E45"]), "0J3E45");
    assert_eq!(last(&["3E45J2"]), "3E45");
    assert_eq!(last(&["*0J1×○1"]), "¯1");
}

#[test]
fn arithmetic_on_complex_numbers() {
    assert_eq!(last(&["3J4+1J¯4"]), "4");
    assert_eq!(last(&["3J4×3J¯4"]), "25");
    assert_eq!(last(&["1J2 3+1"]), "2J2 4");
    assert_eq!(last(&["-2J4"]), "¯2J¯4");
    assert_eq!(last(&["+3J4"]), "3J¯4");
    assert_eq!(last(&["|3J4"]), "5");
    assert_eq!(last(&["×3J4"]), "0.6J0.8");
    assert_eq!(last(&["÷0J1"]), "0J¯1");
    assert_eq!(last(&["1J2÷3J4"]), "0.44J0.08");
}

#[test]
fn powers_roots_and_logarithms_leave_the_reals() {
    assert_eq!(last(&["0J1*2"]), "¯1");
    assert_eq!(last(&["0J2*3"]), "0J¯8");
    assert_eq!(last(&["¯1*.5"]), "0J1");
    assert_eq!(last(&["¯16*÷2"]), "0J4");
    assert_eq!(last(&["¯125*÷3"]), "2.5J4.330127019");
    assert_eq!(last(&["¯8*÷3"]), "1J1.732050808");
    assert_eq!(last(&["⍟¯1"]), "0J3.141592654");
    assert_eq!(last(&["10⍟¯100"]), "2J1.364376354");
    assert_eq!(last(&["2*3"]), "8");
    assert_eq!(last(&["16*÷2"]), "4");
}

#[test]
fn the_complex_circle_functions() {
    assert_eq!(last(&["9 10 11 12○3J4"]), "3 5 4 0.927295218");
    assert_eq!(last(&["¯12○○1"]), "¯1");
    assert_eq!(last(&["8 ¯8○0J1"]), "0 0");
    assert_eq!(last(&["8 ¯8○2"]), "0J¯2.236067977 0J2.236067977");
    assert_eq!(last(&["¯11○2"]), "0J2");
    assert_eq!(last(&["¯9 ¯10○3J4"]), "3J4 3J¯4");
    assert_eq!(last(&["9 11 12○¯5"]), "¯5 0 3.141592654");
    assert_eq!(last(&["¯1○2"]), "1.570796327J¯1.316957897");
    assert_eq!(last(&["1○○.5"]), "1");
}

#[test]
fn the_circle_identities_hold() {
    assert_eq!(last(&["Z←1.5J¯2", "Z=¯10 ¯11 +.○ 9 11 ∘.○ Z"]), "1");
    assert_eq!(last(&["Z←1.5J¯2", "Z=¯9 ¯12 ×.○ 10 12 ∘.○ Z"]), "1");
    assert_eq!(last(&["Z←0.3J0.4", "Z=1○¯1○Z"]), "1");
    assert_eq!(last(&["Z←0.3J0.4", "Z=7○¯7○Z"]), "1");
}

#[test]
fn equal_compares_both_parts() {
    assert_eq!(last(&["3J4=3J4"]), "1");
    assert_eq!(last(&["1 2 3J4=3J4"]), "0 0 1");
    assert_eq!(last(&["3J4≠3"]), "1");
    assert_eq!(last(&["3J4≡3J4"]), "1");
}

#[test]
fn order_is_for_real_numbers_alone() {
    assert_eq!(error("3J4<5"), "DOMAIN ERROR");
    assert_eq!(error("⍋1J1 2"), "DOMAIN ERROR");
}

#[test]
fn the_print_precision_holds_for_each_part() {
    assert_eq!(last(&["⎕PP←3", "1J2÷3"]), "0.333J0.667");
}

#[test]
fn a_matrix_aligns_its_columns() {
    assert_eq!(last(&["2 2⍴1J2 3 4J5 6"]), "1J2 3\n4J5 6");
}
