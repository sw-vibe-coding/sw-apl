//! The rest of (E) '95's functions on complex numbers, as the APL2
//! Language Reference (1994) gives them: floor and ceiling by its
//! rectangles, residue by floor, factorial and binomial by the gamma
//! function, and decode and encode with complex numbers.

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

#[test]
fn floor_takes_the_lattice_point_of_its_rectangle() {
    assert_eq!(last(&["⌊1.5J2.5"]), "2J2");
    assert_eq!(last(&["⌊1J2 1.2J2.5 ¯1.2J¯2.5"]), "1J2 1J2 ¯1J¯3");
    assert_eq!(last(&["⌊0.3J0.8"]), "0J1");
    assert_eq!(last(&["⌊2.5J0.25"]), "2");
}

#[test]
fn ceiling_is_the_negative_floor_of_the_negative() {
    assert_eq!(last(&["⌈1.5J2.5"]), "1J3");
    assert_eq!(last(&["⌈1J2 1.2J2.5 ¯1.2J¯2.5"]), "1J2 1J3 ¯1J¯2");
}

#[test]
fn residue_subtracts_the_floor_of_the_quotient() {
    assert_eq!(last(&["3J4|4J6 7J10"]), "1J2 1J2");
    assert_eq!(last(&["0|3J4"]), "3J4");
    assert_eq!(last(&["3J4|0"]), "0");
    assert_eq!(last(&["0J1|2J3"]), "0");
    assert_eq!(last(&["2|3J1"]), "¯1J1");
}

#[test]
fn factorial_and_binomial_follow_the_gamma_function() {
    assert_eq!(last(&["!3J2"]), "¯3.01154037J1.770168194");
    assert_eq!(last(&["!0.5 ¯0.5"]), "0.8862269255 1.772453851");
    assert_eq!(last(&["2!3J1"]), "2.5J2.5");
    assert_eq!(last(&["!¯1J0"]).lines().next(), Some("DOMAIN ERROR"));
}

#[test]
fn decode_and_encode_take_complex_numbers() {
    assert_eq!(last(&["1J1⊥1 2 3 4"]), "5J9");
    assert_eq!(last(&["0J1⊥1 0 1"]), "0");
    assert_eq!(last(&["(2 1⍴1J1 2)⊥1 2 3"]), "5J4 11");
    assert_eq!(last(&["0 3J4⊤7J10"]), "2 1J2");
    assert_eq!(last(&["0 3J4⊥0 3J4⊤7J10"]), "7J10");
}
