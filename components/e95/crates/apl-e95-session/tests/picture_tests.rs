//! Format by example `L⍕R` as the APL2 Language Reference (1994)
//! gives it: numbers laid out in the fields of a picture, under the
//! format control `⎕FC`.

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
fn a_field_for_each_column() {
    let l = "L←' 55@  $55.50 EA'";
    let r = "R←3 2⍴3 4.99 7 7.45 12 .5";
    assert_eq!(
        last(&[l, r, "L⍕R"]),
        "  3@  $ 4.99 EA\n  7@  $ 7.45 EA\n 12@  $  .50 EA"
    );
    assert_eq!(last(&[l, r, "⍴L⍕R"]), "3 15");
}

#[test]
fn one_field_for_every_column() {
    assert_eq!(
        last(&["' 055.50'⍕.3 33.2 0 300"]),
        " 000.30 033.20 000.00 300.00"
    );
    assert_eq!(
        last(&["' -55.10'⍕¯3.4 0 4.5 ¯2.12"]),
        "  -3.40    .00   4.50  -2.12"
    );
    assert_eq!(last(&["' 85555.50'⍕17.3 56.43"]), " ***17.30 ***56.43");
    assert_eq!(
        last(&["' 9995.59'⍕14.7 0 56.43"]),
        " 0014.70         0056.43"
    );
}

#[test]
fn the_digit_six_ends_a_field() {
    assert_eq!(
        last(&["'0006/06/06 06:06'⍕1991 12 17 12 35"]),
        "1991/12/17 12:35"
    );
}

#[test]
fn the_format_control_in_a_picture() {
    assert!(last(&["' 55.55'⍕345 .6789"]).starts_with("DOMAIN ERROR"));
    assert_eq!(last(&["⎕FC[4]←'?'", "' 55.55'⍕345 .6789"]), " ?????   .68");
    assert_eq!(last(&["'555_555_5555'⍕8324632190"]), "832 463 2190");
    assert_eq!(
        last(&["⎕FC[3]←'∘'", "' 85555.50'⍕17.3 56.43"]),
        " ∘∘∘17.30 ∘∘∘56.43"
    );
}

#[test]
fn what_format_by_example_refuses() {
    assert!(last(&["' 55'⍕'AB'"]).starts_with("DOMAIN ERROR"));
    assert!(last(&["' 55'⍕1J2"]).starts_with("DOMAIN ERROR"));
    assert!(last(&["' 5 5'⍕1 2 3"]).starts_with("LENGTH ERROR"));
    assert!(last(&["'ABC'⍕1"]).starts_with("DOMAIN ERROR"));
}

#[test]
fn each_side_of_the_point_floats_by_its_own_control() {
    assert_eq!(
        last(&["' -551.20CR'⍕¯4 40 ¯400"]),
        "   -4.00     40.00CR -400.00  "
    );
    assert_eq!(last(&["' +552.50'⍕¯4 40 ¯400"]), "    4.00  +40.00  400.00");
    assert_eq!(
        last(&["' 9995.19-'⍕¯17.3 0 56.43"]),
        " 0017.30-          0056.43 "
    );
}

#[test]
fn a_four_shows_its_side_as_entered() {
    assert_eq!(
        last(&["' -551.40CR'⍕¯1 10 ¯100"]),
        "   -1.00CR   10.00CR -100.00CR"
    );
    assert_eq!(
        last(&["' -551.20CR'⍕¯1 10 ¯100"]),
        "   -1.00     10.00CR -100.00  "
    );
}

#[test]
fn an_eight_fills_up_to_the_decorations() {
    assert_eq!(
        last(&["⎕FC[3]←'∘'", "' -85555.10'⍕¯17.3 56.43"]),
        " -∘∘∘17.30  ∘∘∘56.43"
    );
    assert_eq!(
        last(&["' 8555.50'⍕1 0 10 100"]),
        " ***1.00 ****.00 **10.00 *100.00"
    );
}

#[test]
fn a_seven_scales() {
    assert_eq!(
        last(&["' ¯1.7000E¯01'⍕¯25.784 .0034"]),
        " ¯2.5784E 01  3.4000E¯03"
    );
}
