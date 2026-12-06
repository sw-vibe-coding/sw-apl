//! (E) '95's session: a line in, what APL2 shows back. The flat
//! language first, read the way APL2 reads it (docs/mode-e.md); the
//! nested arrays and the rest of APL2 come in later steps.

use apl_e95_session::Session;

fn out(s: &mut Session, line: &str) -> Vec<String> {
    s.respond(line).lines
}

fn one(line: &str) -> Vec<String> {
    out(&mut Session::default(), line)
}

#[test]
fn arithmetic_on_numbers_and_vectors() {
    assert_eq!(one("2+3"), ["5"]);
    assert_eq!(one("1 2 3×4"), ["4 8 12"]);
    assert_eq!(one("¯3 4"), ["¯3 4"]);
    assert_eq!(one("10-2×3"), ["4"], "right to left");
    assert_eq!(one("(10-2)×3"), ["24"]);
}

#[test]
fn ten_digits_by_default() {
    assert_eq!(one("÷3"), ["0.3333333333"]);
    assert_eq!(one("*1"), ["2.718281828"]);
    assert_eq!(one("1E10×1E10"), ["1E20"]);
}

#[test]
fn shapes_and_reshapes() {
    assert_eq!(one("⍳5"), ["1 2 3 4 5"]);
    assert_eq!(one("2 3⍴⍳6"), ["1 2 3", "4 5 6"]);
    assert_eq!(one("⍴2 3⍴⍳6"), ["2 3"]);
    assert_eq!(one("⍳0"), [""], "an empty vector is an empty line");
    assert_eq!(one(",2 2⍴⍳4"), ["1 2 3 4"]);
    assert_eq!(one("1 2,3"), ["1 2 3"]);
}

#[test]
fn each_column_has_its_own_width() {
    assert_eq!(one("3 4⍴⍳12"), ["1  2  3  4", "5  6  7  8", "9 10 11 12"]);
    assert_eq!(one("2 2⍴1 100 2.5 3"), ["1   100", "2.5   3"]);
}

#[test]
fn characters() {
    assert_eq!(one("'HELLO'"), ["HELLO"]);
    assert_eq!(one("'CAN''T'"), ["CAN'T"]);
    assert_eq!(one("2 3⍴'ABCDEF'"), ["ABC", "DEF"]);
    assert_eq!(one("'A' 'B' 'C'"), ["ABC"], "a strand of characters");
}

#[test]
fn names_comments_and_diamonds() {
    let mut s = Session::default();
    assert!(
        out(&mut s, "A←2 3").is_empty(),
        "an assignment shows nothing"
    );
    assert_eq!(out(&mut s, "A×2"), ["4 6"]);
    assert_eq!(out(&mut s, "B←10 ⋄ A+B"), ["12 13"]);
    assert!(out(&mut s, "⍝ a comment").is_empty());
    assert_eq!(out(&mut s, "A+1 ⍝ and one after"), ["3 4"]);
    assert_eq!(out(&mut s, "B B"), ["10 10"]);
    assert_eq!(out(&mut s, "C←⎕←5"), ["5"]);
    assert_eq!(out(&mut s, "C"), ["5"]);
}

#[test]
fn operators() {
    assert_eq!(one("+/⍳10"), ["55"]);
    assert_eq!(one("+\\⍳4"), ["1 3 6 10"]);
    assert_eq!(one("+⌿2 3⍴⍳6"), ["5 7 9"]);
    assert_eq!(one("1 2 3∘.×1 2"), ["1 2", "2 4", "3 6"]);
    assert_eq!(one("1 2 3+.×4 5 6"), ["32"]);
    assert_eq!(one("1 0 1/'ABC'"), ["AC"]);
}

#[test]
fn indexing_binds_before_the_strand() {
    assert_eq!(one("(4 5 6)[3]"), ["6"]);
    assert_eq!(one("'ABCDEFGH'[8 5 1 4]"), ["HEAD"]);
    let report = one("4 5 6[3]");
    assert_eq!(report[0], "RANK ERROR", "{report:?}");
    let mut s = Session::default();
    out(&mut s, "M←3 4⍴⍳12");
    assert_eq!(out(&mut s, "M[2 3;1 4]"), ["5  8", "9 12"]);
}

#[test]
fn the_system_variables() {
    let mut s = Session::default();
    assert_eq!(out(&mut s, "⎕IO"), ["1"]);
    assert_eq!(out(&mut s, "⎕PP"), ["10"]);
    assert_eq!(out(&mut s, "⎕CT"), ["1E¯13"]);
    out(&mut s, "⎕IO←0");
    assert_eq!(out(&mut s, "⍳3"), ["0 1 2"]);
    out(&mut s, "⎕PP←4");
    assert_eq!(out(&mut s, "÷3"), ["0.3333"]);
}

#[test]
fn errors_name_the_error_and_show_the_line() {
    assert_eq!(
        one("1 2 3+4 5"),
        ["LENGTH ERROR", "      1 2 3+4 5", "           ^"]
    );
    assert_eq!(one("X+1"), ["VALUE ERROR", "      X+1", "      ^"]);
    assert_eq!(one("÷0"), ["DOMAIN ERROR", "      ÷0", "      ^"]);
    assert_eq!(one("2+"), ["SYNTAX ERROR", "      2+", "      ^"]);
}

#[test]
fn the_commands() {
    let mut s = Session::default();
    assert_eq!(out(&mut s, ")WSID"), ["IS CLEAR WS"]);
    assert_eq!(out(&mut s, ")WSID TRY"), ["WAS CLEAR WS"]);
    assert_eq!(out(&mut s, ")WSID"), ["IS TRY"]);
    out(&mut s, "ZED←1 ⋄ ALPHA←2");
    assert_eq!(out(&mut s, ")VARS"), ["ALPHA  ZED"]);
    assert_eq!(out(&mut s, ")ERASE ZED NONE"), ["NOT ERASED: NONE"]);
    assert_eq!(out(&mut s, ")CLEAR"), ["CLEAR WS"]);
    assert_eq!(out(&mut s, ")VARS"), Vec::<String>::new());
    assert_eq!(out(&mut s, ")NOSUCH"), ["INCORRECT COMMAND"]);
    assert!(s.respond(")OFF").off);
}
