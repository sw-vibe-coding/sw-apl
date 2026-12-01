//! Nested arrays in (E) '95: building them, the functions that see
//! their structure, and their display as the APL2 Language Reference
//! (1994) gives it in chapter 2, "Display of Arrays", whose examples
//! these are, a caret's display read as a blank.

use apl_e95_session::Session;

fn one(line: &str) -> Vec<String> {
    Session::default().respond(line).lines
}

#[test]
fn the_references_nested_vector() {
    assert_eq!(
        one("(1 2 3) (4 5) 6 (7 8 9 10)"),
        [" 1 2 3  4 5  6  7 8 9 10 "]
    );
}

#[test]
fn characters_in_a_column_with_numbers_are_right_justified() {
    assert_eq!(
        one("4 2⍴'ONE' 'TWO' 1111 22 ¯4 5 7 '?'"),
        ["  ONE TWO ", " 1111  22 ", "   ¯4   5 ", "    7   ? "]
    );
}

#[test]
fn characters_in_a_column_without_numbers_are_left_justified() {
    assert_eq!(
        one("3 3⍴'ONE' 1111 22 'TWO' ¯4 5 'THREE' 7 '?'"),
        [" ONE   1111 22 ", " TWO     ¯4  5 ", " THREE    7  ? "]
    );
}

#[test]
fn other_nested_items_set_their_columns_apart_by_their_structure() {
    assert_eq!(
        one("3 2⍴1 2 3,(⊂4 5 6),7,⊂⊂8 9"),
        [" 1      2 ", " 3  4 5 6 ", " 7   8 9  "]
    );
    assert_eq!(one("(1 2),⊂3 4"), [" 1 2  3 4 "]);
    assert_eq!(one("2 2⍴'AB' 'C'"), [" AB C ", " AB C "]);
}

#[test]
fn enclose_disclose_and_first() {
    assert_eq!(one("⊂1 2 3"), [" 1 2 3 "]);
    assert_eq!(one("⊂5"), ["5"], "a simple scalar encloses to itself");
    assert_eq!(one("⊃'ONE' 'TWO' 'THREE'"), ["ONE  ", "TWO  ", "THREE"]);
    assert_eq!(
        one("⊃(1 2) 3"),
        ["1 2", "3 0"],
        "padded with each item's fill"
    );
    assert_eq!(one("↑'ONE' 'TWO'"), ["ONE"]);
    assert_eq!(one("↑1 2 3"), ["1"]);
    assert_eq!(one("('AB' 'CD')[2]"), [" CD "]);
}

#[test]
fn depth_and_match() {
    assert_eq!(one("≡5"), ["0"]);
    assert_eq!(one("≡1 2"), ["1"]);
    assert_eq!(one("≡⊂1 2"), ["2"]);
    assert_eq!(one("≡'AB' 'C'"), ["2"]);
    assert_eq!(one("'ABC'≡'ABC'"), ["1"]);
    assert_eq!(one("(1 2) 3≡(1 2) 3"), ["1"]);
    assert_eq!(one("1 2≡1 2 3"), ["0"]);
}

#[test]
fn shape_and_ravel_of_nested_arrays() {
    assert_eq!(one("⍴'ONE' 'TWO' 'THREE'"), ["3"]);
    assert_eq!(one("⍴⊂1 2 3"), [""]);
    assert_eq!(one(",⊂1 2"), [" 1 2 "]);
}

#[test]
fn scalar_functions_reach_into_nested_items() {
    assert_eq!(one("1 (2 4) 3+4 5 6"), [" 5  7 9  9 "]);
    assert_eq!(one("-(1 2) 3"), [" ¯1 ¯2  ¯3 "]);
    assert_eq!(one("1 'A'=1 'B'"), ["1 0"]);
}

#[test]
fn vector_assignment() {
    let mut s = Session::default();
    assert!(s.respond("(A B)←10 20").lines.is_empty());
    assert_eq!(s.respond("B A").lines, ["20 10"]);
    s.respond("(A B)←5");
    assert_eq!(s.respond("A B").lines, ["5 5"]);
    assert_eq!(s.respond("(A B)←1 2 3").lines[0], "LENGTH ERROR");
}
