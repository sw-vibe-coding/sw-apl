//! Selective specification, enlist and index in (E) '95, as the APL2
//! Language Reference (1994) gives them: the functions on the left of
//! the arrow select positions in the named array, and the items on the
//! right replace what is there.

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

/// The first output line of the last of `lines`: an error's name.
fn error(lines: &[&str]) -> String {
    last(lines).lines().next().unwrap_or_default().to_string()
}

#[test]
fn enlist_lists_every_simple_item() {
    assert_eq!(last(&["∊(1 2)(3 (4 5))"]), "1 2 3 4 5");
    assert_eq!(last(&["∊'AB' 'C'"]), "ABC");
    assert_eq!(last(&["⍴∊⍳0"]), "0");
    assert_eq!(last(&["∊2 2⍴⍳4"]), "1 2 3 4");
}

#[test]
fn index_selects_as_brackets_do() {
    assert_eq!(last(&["A←3 4⍴⍳12", "2 3⌷A"]), "7");
    assert_eq!(
        last(&["A←3 4⍴⍳12", "(⊂1 3)⌷[1]A"]),
        "1  2  3  4\n9 10 11 12"
    );
    assert_eq!(last(&["A←3 4⍴⍳12", "2⌷[1]A"]), "5 6 7 8");
    assert_eq!(last(&["A←3 4⍴⍳12", "(2 3)(1 4)⌷A"]), "5  8\n9 12");
    assert_eq!(last(&["3⌷10 20 30"]), "30");
    assert_eq!(
        error(&["A←3 4⍴⍳12", "(⊂1 3)⌷A"]),
        "LENGTH ERROR",
        "one list per axis"
    );
    assert_eq!(error(&["1 2⌷10 20 30"]), "RANK ERROR");
}

#[test]
fn brackets_on_the_left_replace_items() {
    assert_eq!(last(&["V←10 20 30", "V[2]←5", "V"]), "10 5 30");
    assert_eq!(
        last(&["M←3 4⍴'ABCDEFGHIJKL'", "M[1 3;1 4]←'*'", "M"]),
        "*BC*\nEFGH\n*JK*"
    );
    assert_eq!(
        last(&["M←3 4⍴'ABCDEFGHIJKL'", "M[2;3]←'-'", "M"]),
        "ABCD\nEF-H\nIJKL"
    );
    assert_eq!(last(&["V←1 2 3", "V[2]←⊂4 5", "V"]), " 1  4 5  3 ");
    assert_eq!(error(&["V←1 2 3", "V[5]←0"]), "INDEX ERROR");
    assert_eq!(error(&["V←1 2 3", "V[1 2]←4 5 6"]), "LENGTH ERROR");
}

#[test]
fn structural_functions_select_positions() {
    assert_eq!(
        last(&["V←10 20 30 40", "(2↑V)←100 200", "V"]),
        "100 200 30 40"
    );
    assert_eq!(
        last(&["M←3 4⍴'ABCDEFGHIJKL'", "(2 1↑M)←'(!'", "M"]),
        "(BCD\n!FGH\nIJKL"
    );
    assert_eq!(
        last(&["M←3 4⍴'ABCDEFGHIJKL'", "(4↑,⍉M)←'○*÷-'", "M"]),
        "○-CD\n*FGH\n÷JKL"
    );
    assert_eq!(
        last(&["M←3 4⍴'ABCDEFGHIJKL'", "(,M)←⍳12", "M[3;]"]),
        "9 10 11 12"
    );
    assert_eq!(last(&["V←⍳5", "((V>3)/V)←0", "V"]), "1 2 3 0 0");
    assert_eq!(last(&["V←⍳5", "(1↓V)←⍳4", "V"]), "1 1 2 3 4");
    assert_eq!(last(&["V←⍳5", "(⌽V)←⍳5", "V"]), "5 4 3 2 1");
    assert_eq!(last(&["A←2 3⍴0", "(1↑[2]A)←5", "A"]), "5 0 0\n5 0 0");
    assert_eq!(last(&["A←2 3⍴0", "((2 3)⌷A)←7", "A"]), "0 0 0\n0 0 7");
}

#[test]
fn the_assigned_name_is_the_rightmost_one() {
    assert_eq!(last(&["A←⍳10", "((A←2)↑A)←0", "A"]), "0 0 3 4 5 6 7 8 9 10");
    assert_eq!(last(&["A←'ABCD'", "(A)←10 20 30", "A"]), "10 20 30");
    assert_eq!(error(&["(2↑NOPE)←1"]), "VALUE ERROR");
}

#[test]
fn first_and_pick_replace_a_whole_item() {
    assert_eq!(
        last(&["A←'ABCD'", "(↑A)←10 20 30", "A≡(10 20 30) 'B' 'C' 'D'"]),
        "1"
    );
    assert_eq!(
        last(&["A←'ABCD'", "(2⊃A)←10 20 30", "A≡'A' (10 20 30) 'C' 'D'"]),
        "1"
    );
    assert_eq!(last(&["A←'ABCD'", "((⍳0)⊃A)←10 20 30", "A"]), "10 20 30");
    assert_eq!(last(&["B←'ABC' (1 2)", "((2 1)⊃B)←'Z'", "B"]), " ABC  Z 2 ");
}

#[test]
fn a_selection_inside_a_picked_item() {
    assert_eq!(
        last(&["A←(2 3)(2 3 4 5)(10 20)", "(3↑2⊃A)←'ABC'", "A"]),
        " 2 3  ABC 5  10 20 "
    );
    assert_eq!(
        last(&["B←(2 3)(2 3 4 5)(10 20)", "(∊B)←0", "B"]),
        " 0 0  0 0 0 0  0 0 "
    );
}

#[test]
fn the_value_is_the_right_side_and_shy() {
    assert_eq!(last(&["V←⍳3", "(2↑V)←7"]), "");
    assert_eq!(last(&["V←⍳3", "Z←(2↑V)←7", "Z,V"]), "7 7 7 3");
}
