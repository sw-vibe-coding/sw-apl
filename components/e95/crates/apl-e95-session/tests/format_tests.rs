//! Monadic format `⍕R` as the APL2 Language Reference (1994) gives
//! it: a simple character array that looks like the display of R.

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
fn a_simple_array_keeps_its_shape_but_the_last() {
    assert_eq!(last(&["⍕4×⍳4"]), "4 8 12 16");
    assert_eq!(last(&["⍴⍕4×⍳4"]), "9");
    assert_eq!(last(&["⍴⍕5"]), "1");
    assert_eq!(last(&["⍴⍕2 3⍴1 22 333"]), "2 8");
    assert_eq!(last(&["⍴⍕2 2 2⍴⍳8"]), "2 2 3");
    assert_eq!(last(&["⍴⍕⍳0"]), "0");
    assert_eq!(last(&["⍴⍕2 0⍴0"]), "2 0");
    assert_eq!(last(&["⍕'A' 1 2"]), "A 1 2");
}

#[test]
fn characters_are_themselves() {
    assert_eq!(last(&["M←'3    5   SIX'", "M≡⍕M"]), "1");
    assert_eq!(last(&["⍴⍕'A'"]), "");
    assert_eq!(last(&["(2 2⍴'ABCD')≡⍕2 2⍴'ABCD'"]), "1");
}

#[test]
fn a_nested_array_as_it_is_displayed() {
    assert_eq!(last(&["⍴⍕2 3⍴'ONE' 1 1 'TWO' 2 22"]), "2 10");
    assert_eq!(
        last(&["⍕2 3⍴'ONE' 1 1 'TWO' 2 22"]),
        " ONE 1  1 \n TWO 2 22 "
    );
    assert_eq!(last(&["B←(2 3 4) 5 (7 8 (9 10 11))", "⍴⍴⍕B"]), "1");
    assert_eq!(last(&["D←(1 2) (3 4 5) 6 (2 2 3⍴6+⍳12)", "⍴⍕D"]), "5 27");
    assert_eq!(last(&["⍴⍴⍕1 1⍴⊂1 2"]), "2");
    assert_eq!(last(&["⍕1 2 (3 4)"]), " 1 2  3 4 ");
}

#[test]
fn the_print_precision_holds() {
    assert_eq!(last(&["⎕PP←5", "⍕÷3 6"]), "0.33333 0.16667");
    assert_eq!(last(&["⎕PP←5", "I←⍕÷3 6", "⎕PP←8", "I"]), "0.33333 0.16667");
    assert_eq!(last(&["⍕3J4 5"]), "3J4 5");
}
