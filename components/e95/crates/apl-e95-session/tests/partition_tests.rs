//! Partition `L⊂R`, with and without an axis, as the APL2 Language
//! Reference (1994) gives it: a new item wherever L rises, the
//! positions where L is 0 left out.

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
fn a_new_item_wherever_the_left_rises() {
    assert_eq!(last(&["(1 1 2⊂'ABC')≡'AB' (,'C')"]), "1");
    assert_eq!(last(&["(2 1 2⊂10 20 30)≡(10 20) (,30)"]), "1");
    assert_eq!(last(&["(1 2 3⊂'ABC')≡(,'A') (,'B') (,'C')"]), "1");
    assert_eq!(last(&["(3 2 1⊂'ABC')≡,⊂'ABC'"]), "1");
}

#[test]
fn a_zero_leaves_its_positions_out() {
    assert_eq!(last(&["(1 0 1⊂'ABC')≡(,'A') (,'C')"]), "1");
    assert_eq!(
        last(&["X←' A STITCH IN TIME  '", "(' '≠X)⊂X"]),
        " A STITCH IN TIME "
    );
    assert_eq!(last(&["⍴0 0 0⊂'ABC'"]), "0");
}

#[test]
fn a_scalar_or_one_item_left_is_extended() {
    assert_eq!(last(&["(1⊂'ABC')≡,⊂'ABC'"]), "1");
    assert_eq!(last(&["(,1⊂'ABC')≡,⊂'ABC'"]), "1");
    assert_eq!(last(&["⍴0⊂'ABC'"]), "0");
}

#[test]
fn partition_adds_a_level_of_nesting() {
    assert_eq!(
        last(&[
            "OTB←'ONE' 'TWO' 'BUCKLE MY SHOE'",
            "(≡OTB),(≡1 1 2⊂OTB),⍴1 1 2⊂OTB"
        ]),
        "2 3 2"
    );
}

#[test]
fn a_matrix_is_partitioned_along_its_last_axis() {
    assert_eq!(
        last(&[
            "M←2 4⍴'AB CDE F'",
            "Z←(' '≠M[1;])⊂M",
            "(⍴Z),(Z[1;1]≡⊂'AB'),Z[2;2]≡⊂,'F'"
        ]),
        "2 2 1 1"
    );
}

#[test]
fn with_an_axis_along_that_axis() {
    assert_eq!(
        last(&[
            "N←4 3⍴⍳12",
            "Z←1 0 1 1⊂[1]N",
            "(⍴Z),(Z[1;]≡(,1) (,2) (,3)),Z[2;]≡(7 10) (8 11) (9 12)"
        ]),
        "2 3 1 1"
    );
    assert_eq!(last(&["N←4 3⍴⍳12", "(1 1 2⊂[2]N)≡1 1 2⊂N"]), "1");
}

#[test]
fn the_identities_hold() {
    assert_eq!(
        last(&["L←1 1 0 2 2 0 3", "R←'ABCDEFG'", "((0≠L)/R)≡⊃,/L⊂R"]),
        "1"
    );
    assert_eq!(last(&["R←'ABCDEFG'", "R≡⊃,/2 2 3 3 4 1 1⊂R"]), "1");
}

#[test]
fn what_partition_refuses() {
    assert_eq!(error(&["1 0 1⊂'ABCD'"]), "LENGTH ERROR");
    assert_eq!(error(&["1⊂5"]), "RANK ERROR");
    assert_eq!(error(&["¯1 1⊂'AB'"]), "DOMAIN ERROR");
    assert_eq!(error(&["1.5 1⊂'AB'"]), "DOMAIN ERROR");
    assert_eq!(error(&["'AB'⊂'AB'"]), "DOMAIN ERROR");
    assert_eq!(error(&["(2 2⍴1)⊂'ABCD'"]), "RANK ERROR");
    assert_eq!(error(&["N←4 3⍴⍳12", "1⊂[3]N"]), "INDEX ERROR");
}
