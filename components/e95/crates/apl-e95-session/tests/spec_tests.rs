//! Format by specification `L⍕R` and the format control `⎕FC` as the
//! APL2 Language Reference (1994) gives them: a width and a precision
//! for each column, numbers aligned on the decimal point.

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

const R: &str = "R←3 2⍴1 .468987 2 57.276 3 27963";

#[test]
fn a_pair_for_each_column() {
    assert_eq!(
        last(&[R, "4 2 12 ¯5⍕R"]),
        "1.00   4.6899E¯1\n2.00   5.7276E1 \n3.00   2.7963E4 "
    );
    assert_eq!(
        last(&[R, "4 0 10 2⍕R"]),
        "   1       .47\n   2     57.28\n   3  27963.00"
    );
}

#[test]
fn one_pair_or_one_precision_for_every_column() {
    let s = "S←3 2⍴⍳6";
    assert_eq!(
        last(&[s, "7 2⍕S"]),
        "   1.00   2.00\n   3.00   4.00\n   5.00   6.00"
    );
    assert_eq!(
        last(&[s, "3⍕S"]),
        " 1.000 2.000\n 3.000 4.000\n 5.000 6.000"
    );
    assert_eq!(last(&["0 1⍕¯2.5 3"]), " ¯2.5 3.0");
    assert_eq!(last(&["2⍕1 2"]), " 1.00 2.00");
    assert_eq!(last(&["⍴0 2⍕5"]), "5");
}

#[test]
fn characters_take_their_own_columns() {
    let a = "A←4 2⍴'AMT' 'PERCENT' 5 26.31 6 31.5 8 42.11";
    assert_eq!(
        last(&[a, "3 0 9 2⍕A"]),
        "AMT  PERCENT\n  5    26.31\n  6    31.50\n  8    42.11"
    );
    let d = "D←'ITEM' 'PENS' 'BOOKS' 'PAPER',A";
    assert_eq!(
        last(&[a, d, "5 0 5 0 9 2⍕D"]),
        "ITEM   AMT  PERCENT\nPENS     5    26.31\nBOOKS    6    31.50\nPAPER    8    42.11"
    );
}

#[test]
fn a_number_too_wide_is_an_error_or_the_overflow_fill() {
    assert_eq!(last(&["22 0⍕2*70"]), "1180591620717411303424");
    assert!(last(&["10 0⍕2*70"]).starts_with("DOMAIN ERROR"));
    assert_eq!(last(&["⎕FC[4]←'?'", "10 0⍕2*70"]), "??????????");
}

#[test]
fn what_format_by_specification_refuses() {
    assert!(last(&["2⍕1(2 3)"]).starts_with("DOMAIN ERROR"));
    assert!(last(&["2.5⍕1 2"]).starts_with("DOMAIN ERROR"));
    assert!(last(&["¯3 2⍕1 2"]).starts_with("DOMAIN ERROR"));
    assert!(last(&["1 2 3⍕1 2"]).starts_with("LENGTH ERROR"));
    assert!(last(&["(2 2⍴2)⍕1 2"]).starts_with("RANK ERROR"));
}

#[test]
fn the_format_control() {
    assert_eq!(last(&["⎕FC"]), ".,*0_¯");
    assert_eq!(last(&["⎕FC←',.*0_¯'", "7 2⍕1234.5"]), "1234,50");
    assert_eq!(last(&["⎕FC[6]←'-'", "0 1⍕¯2.5 3"]), " -2.5 3.0");
    assert_eq!(last(&["⎕FC←','", "⎕FC"]), ",");
    assert_eq!(last(&["⎕FC←','", "0 1⍕2.5"]), " 2,5");
    assert!(last(&["⎕FC←1 2"]).starts_with("DOMAIN ERROR"));
}
