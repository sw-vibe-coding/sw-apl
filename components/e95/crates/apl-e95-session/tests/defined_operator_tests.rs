//! Defined operators in (E) '95, as the APL2 Language Reference (1994)
//! gives them in chapter 7: a header that names the operands, a name
//! that binds as an operator, and operands, functions or arrays, that
//! the body uses by their names.

use apl_e95_session::Session;

/// Each line's last output line, in one session.
fn run(lines: &[&str]) -> Vec<String> {
    let mut s = Session::default();
    lines
        .iter()
        .map(|l| s.respond(l).lines.last().cloned().unwrap_or_default())
        .collect()
}

/// The last output line of the last of `lines`, after defining TWICE,
/// INC, WITH and OVER.
fn after(lines: &[&str]) -> String {
    let defs = [
        "∇Z←(F TWICE)X",
        "Z←F F X∇",
        "∇Z←INC X",
        "Z←X+1∇",
        "∇Z←(F WITH A)X",
        "Z←A F X∇",
        "∇Z←L (F OVER G) R",
        "Z←(G L) F G R∇",
    ];
    let all: Vec<&str> = defs.iter().chain(lines).copied().collect();
    run(&all).pop().unwrap_or_default()
}

#[test]
fn a_monadic_operator_takes_any_function() {
    assert_eq!(after(&["INC TWICE 5"]), "7");
    assert_eq!(after(&["⌽TWICE 1 2 3"]), "1 2 3");
    assert_eq!(after(&["+/TWICE 2 2⍴⍳4"]), "10");
    assert_eq!(after(&["(INC TWICE) 1 2"]), "3 4");
}

#[test]
fn a_dyadic_operator_takes_functions_or_arrays() {
    assert_eq!(after(&["3 - OVER | ¯5"]), "¯2");
    assert_eq!(after(&["(+ WITH 10) 1 2 3"]), "11 12 13");
    assert_eq!(after(&["(⍴ WITH (2 2)) 7"]), "7 7");
    // A right operand binds before a strand: (⍴ WITH 2) applied to 2.
    assert_eq!(after(&["(⍴ WITH 2 2) 7"]), " 2 2  7 ");
}

#[test]
fn a_derived_function_goes_to_other_operators() {
    assert_eq!(after(&["(INC TWICE¨ 1 (2 3))≡3 (4 5)"]), "1");
    assert_eq!(after(&["(+ WITH 1)¨1 2"]), "2 3");
}

#[test]
fn the_operands_are_local() {
    assert_eq!(after(&["INC TWICE 1", "F"]), "      ^");
    assert_eq!(after(&["INC TWICE 1", "⎕NC 'F'"]), "0");
}

#[test]
fn an_operator_is_named_and_listed_as_one() {
    assert_eq!(after(&["⎕NC 'TWICE'"]), "4");
    assert_eq!(after(&["⎕NC 'INC'"]), "3");
    assert_eq!(after(&["(⎕CR 'TWICE')[1;]"]), "Z←(F TWICE) X");
    assert_eq!(after(&["(⎕CR 'OVER')[1;]"]), "Z←L (F OVER G) R");
}

#[test]
fn an_operator_needs_its_operands() {
    assert_eq!(after(&["TWICE 5"]), "      ^");
}
