//! The structural functions of (E) '95 on any array, nested and mixed
//! ones too, as the APL2 Language Reference (1994) gives them in
//! chapter 5: with an axis, pick, find, without, grade with a
//! collating sequence, and the prototypes that fill an overtake or an
//! expand. Most examples are the reference's own, checked by match so
//! that the display is not what is tested.

use apl_e95_session::Session;

fn one(line: &str) -> Vec<String> {
    Session::default().respond(line).lines
}

/// Each line's last output line, in one session.
fn run(lines: &[&str]) -> Vec<String> {
    let mut s = Session::default();
    lines
        .iter()
        .map(|l| s.respond(l).lines.last().cloned().unwrap_or_default())
        .collect()
}

#[test]
fn an_empty_array_keeps_its_prototype() {
    assert_eq!(one("''≡⍳0"), ["0"]);
    assert_eq!(one("''≡0⍴'AB'"), ["1"]);
    assert_eq!(one("(1↑0⍴'AB')≡,' '"), ["1"]);
    assert_eq!(one("3↑''"), ["   "]);
    assert_eq!(one("(↑'')≡' '"), ["1"]);
    assert_eq!(one("(↑0⍴⊂1 'A')≡0 ' '"), ["1"]);
    assert_eq!(one("(2↑0⍴⊂1 2)≡(0 0)(0 0)"), ["1"]);
}

#[test]
fn take_and_drop_on_nested_and_mixed_arrays() {
    assert_eq!(one("(2↑'AB' 3 (1 2))≡'AB' 3"), ["1"]);
    assert_eq!(one("(4↑'AB' 3)≡'AB' 3 '  ' '  '"), ["1"]);
    assert_eq!(one("(¯3↑(1 2) 3)≡(0 0)(1 2) 3"), ["1"]);
    assert_eq!(one("(1↓'AB' 3 (1 2))≡3 (1 2)"), ["1"]);
    assert_eq!(one("(2 1↑2 2⍴1 'A' 2 'B')≡2 1⍴1 2"), ["1"]);
    assert_eq!(one("(4↑1 'A')≡1 'A' 0 0"), ["1"]);
    assert_eq!(one("(4↑'A' 1)≡'A' 1 ' ' ' '"), ["1"]);
}

#[test]
fn take_and_drop_with_an_axis() {
    assert_eq!(one("2↑[1] 3 4⍴⍳12"), ["1 2 3 4", "5 6 7 8"]);
    assert_eq!(one("¯2↑[2] 3 4⍴⍳12"), [" 3  4", " 7  8", "11 12"]);
    assert_eq!(one("1↓[2] 2 3⍴⍳6"), ["2 3", "5 6"]);
    assert_eq!(one("2 ¯1↓[2 1] 3 4⍴⍳12"), ["3 4", "7 8"]);
    assert_eq!(one("⍴5↑[1] 2 3⍴⍳6"), ["5 3"]);
}

#[test]
fn reverse_rotate_and_transpose_on_nested_arrays() {
    assert_eq!(one("(⌽'AB' 3 (1 2))≡(1 2) 3 'AB'"), ["1"]);
    assert_eq!(one("(1⌽'AB' 3 (1 2))≡3 (1 2) 'AB'"), ["1"]);
    assert_eq!(one("(⊖2 2⍴1 'A' 2 'B')≡2 2⍴2 'B' 1 'A'"), ["1"]);
    assert_eq!(one("(⍉2 2⍴1 'A' 2 'B')≡2 2⍴1 2 'A' 'B'"), ["1"]);
    assert_eq!(one("1 0⌽[1] 2 2⍴⍳4"), ["3 2", "1 4"]);
    assert_eq!(one("2 1⍉2 3⍴⍳6"), ["1 4", "2 5", "3 6"]);
    assert_eq!(one("1 1⍉3 3⍴⍳9"), ["1 5 9"]);
}

#[test]
fn replicate_and_expand_fill_with_the_prototype() {
    assert_eq!(one("(1 0 1/'AB' 3 (1 2))≡'AB' (1 2)"), ["1"]);
    assert_eq!(one("(2 0 1/'A' 3 'B')≡'A' 'A' 'B'"), ["1"]);
    assert_eq!(one("1 ¯2 1/1 2"), ["1 0 0 2"]);
    assert_eq!(one("(1 0 1\\'AB' (1 2))≡'AB' '  ' (1 2)"), ["1"]);
    assert_eq!(one("1 0 1\\'AB'"), ["A B"]);
    assert_eq!(one("1 0 1⍀2 2⍴⍳4"), ["1 2", "0 0", "3 4"]);
}

#[test]
fn catenate_laminate_and_ravel_with_an_axis() {
    assert_eq!(one("⍴,[0.5] 1 2 3"), ["1 3"]);
    assert_eq!(one("⍴,[1.5] 1 2 3"), ["3 1"]);
    assert_eq!(one("⍴,[2 3] 3 2 4⍴⍳24"), ["3 8"]);
    assert_eq!(one("⍴,[1 2] 3 2 4⍴⍳24"), ["6 4"]);
    assert_eq!(one("⍴,[⍳0] 1 2 3"), ["3 1"]);
    assert_eq!(one("1 2,[0.5]3 4"), ["1 2", "3 4"]);
    assert_eq!(one("1 2,[1.5]3 4"), ["1 3", "2 4"]);
    assert_eq!(one("(2 2⍴⍳4),[1]5 6"), ["1 2", "3 4", "5 6"]);
    assert_eq!(one("((⊂1 2),[1]'A' 3)≡(1 2) 'A' 3"), ["1"]);
}

#[test]
fn enclose_with_an_axis() {
    assert_eq!(one("(⊂[1] 2 3⍴⍳6)≡(1 4)(2 5)(3 6)"), ["1"]);
    assert_eq!(one("(⊂[2] 2 3⍴⍳6)≡(1 2 3)(4 5 6)"), ["1"]);
    assert_eq!(one("(⊂[2 1] 2 3⍴⍳6)≡⊂3 2⍴1 4 2 5 3 6"), ["1"]);
    assert_eq!(one("(⊂[⍳0] 1 2)≡1 2"), ["1"]);
    assert_eq!(one("⊂[1]3 4⍴'PINEODORDATA'"), [" POD IDA NOT ERA "]);
}

#[test]
fn disclose_with_an_axis() {
    assert_eq!(
        one("(⊃[1]'ABCD' (1 2 3 4) 'WXYZ')≡4 3⍴'A' 1 'W' 'B' 2 'X' 'C' 3 'Y' 'D' 4 'Z'"),
        ["1"]
    );
    assert_eq!(
        one("(⊃[2]'ABCD' (1 2 3 4) 'WXYZ')≡3 4⍴'ABCD',1 2 3 4,'WXYZ'"),
        ["1"]
    );
    assert_eq!(one("⊃[1](1 2)(3 4 5)"), ["1 3", "2 4", "0 5"]);
    assert_eq!(
        one("⊃(1 2)(2 2⍴⍳4)"),
        ["RANK ERROR", "      ⊃(1 2)(2 2⍴⍳4)", "      ^"]
    );
}

#[test]
fn pick_selects_at_any_depth() {
    assert_eq!(one("2⊃'FOUR' 'TO' 'GO'"), ["TO"]);
    assert_eq!(one("3⊃'S' 'SI' ('SIR' 'SIRE')"), [" SIR SIRE "]);
    assert_eq!(one("3 2⊃'S' 'SI' ('SIR' 'SIRE')"), ["SIRE"]);
    assert_eq!(one("3 2 4⊃'S' 'SI' ('SIR' 'SIRE')"), ["E"]);
    assert_eq!(
        one("(⊂2 1)⊃2 2⍴'ONE' 'TWO' 'BUCKLE' ('MY' 'SHOE')"),
        ["BUCKLE"]
    );
    assert_eq!(
        one("((2 2) 1)⊃2 2⍴'ONE' 'TWO' 'BUCKLE' ('MY' 'SHOE')"),
        ["MY"]
    );
    assert_eq!(one("(⍳0)⊃1 2"), ["1 2"]);
    assert_eq!(one("4⊃1 2 3"), ["INDEX ERROR", "      4⊃1 2 3", "       ^"]);
    assert_eq!(
        one("2 1⊃1 2 3"),
        ["RANK ERROR", "      2 1⊃1 2 3", "         ^"]
    );
}

#[test]
fn find_marks_where_a_pattern_begins() {
    assert_eq!(one("'AN'⍷'BANANA'"), ["0 1 0 1 0 0"]);
    assert_eq!(one("(⊂1 2)⍷1 2 (1 2) 3"), ["0 0 1 0"]);
    assert_eq!(one("(2 2⍴1 2 4 5)⍷3 3⍴⍳9"), ["1 0 0", "0 0 0", "0 0 0"]);
    assert_eq!(one("'ANA'⍷2 3⍴'ANAANA'"), ["1 0 0", "1 0 0"]);
    assert_eq!(one("'ABCD'⍷'ABC'"), ["0 0 0"]);
}

#[test]
fn without_index_of_and_membership_compare_items_by_match() {
    assert_eq!(one("1 2 3 4~2 4"), ["1 3"]);
    assert_eq!(one("'THE CAT'~'AEIOU'"), ["TH CT"]);
    assert_eq!(one("((1 2) 3 (1 2) 'A')~⊂1 2"), ["3 A"]);
    assert_eq!(one("((1 2) 3 'AB')⍳(3) (1 2) 'X'"), ["2 1 4"]);
    assert_eq!(one("(1 2) 3 ∊ 1 (1 2)"), ["1 0"]);
    assert_eq!(one("'A' 3 ∊ 'ABC'"), ["1 0"]);
    assert_eq!(
        one("(2 2⍴⍳4)~1"),
        ["RANK ERROR", "      (2 2⍴⍳4)~1", "              ^"]
    );
}

#[test]
fn grade_with_a_collating_sequence() {
    assert_eq!(one("'ABCDE'⍋'BEAD'"), ["3 1 4 2"]);
    assert_eq!(one("'ABCDE'⍒'BEAD'"), ["2 4 1 3"]);
    assert_eq!(one("'ABCDE'⍋5 4⍴'DEADBADECEDEBEADDEED'"), ["2 4 3 1 5"]);
    assert_eq!(one("' @$&ABCDEF'⍋'FACE$'"), ["5 2 3 4 1"]);
    assert_eq!(
        run(&[
            "K←5 4⍴'dealDealdeadDeadDEED'",
            "H←2 12⍴'abcdefghijklABCDEFGHIJKL'",
            "H⍋K",
        ]),
        ["", "", "3 4 1 2 5"]
    );
}
