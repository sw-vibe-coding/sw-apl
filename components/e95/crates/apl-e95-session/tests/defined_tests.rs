//! Defined functions in the session, as the APL2 Language Reference
//! (1994) chapters 7 and 9 describe them: defined with the del in the
//! line editor or with quad FX, called with their arguments, their
//! names local, their lines branched among, and an error in one
//! reported with its name and line.

use apl_e95_session::Session;

/// Each line's reply, after the lines before it.
fn run(s: &mut Session, lines: &[&str]) -> Vec<String> {
    let mut last = Vec::new();
    for line in lines {
        last = s.respond(line).lines;
    }
    last
}

fn define(s: &mut Session, lines: &[&str]) {
    for line in lines {
        let reply = s.respond(line);
        assert!(reply.lines.is_empty(), "{line}: {:?}", reply.lines);
    }
}

#[test]
fn the_del_opens_a_definition_and_prompts_each_line() {
    let mut s = Session::default();
    assert_eq!(s.prompt(), "      ");
    s.respond("∇Z←MEAN X");
    assert_eq!(s.prompt(), "[1]   ");
    s.respond("Z←(+/X)÷⍴X");
    assert_eq!(s.prompt(), "[2]   ");
    s.respond("∇");
    assert_eq!(s.prompt(), "      ");
    assert_eq!(run(&mut s, &["MEAN 1 2 3 4"]), ["2.5"]);
    assert_eq!(run(&mut s, &[")FNS"]), ["MEAN"]);
}

#[test]
fn dyadic_functions_are_ambivalent() {
    let mut s = Session::default();
    define(
        &mut s,
        &[
            "∇Z←Y ROUND X",
            "→(0≠⎕NC 'Y')/RN",
            "Y←2",
            "RN:Z←(10*-Y)×⌊0.5+X×10*Y∇",
        ],
    );
    assert_eq!(run(&mut s, &["ROUND 3.14159"]), ["3.14"]);
    assert_eq!(run(&mut s, &["3 ROUND 3.14159"]), ["3.142"]);
    assert_eq!(run(&mut s, &["⎕NC 'Y'"]), ["0"], "Y was local");
}

#[test]
fn locals_shadow_globals_and_are_restored() {
    let mut s = Session::default();
    define(&mut s, &["A←5", "∇Z←F;A", "A←1", "Z←G∇", "∇Z←G", "Z←A+10∇"]);
    assert_eq!(run(&mut s, &["F"]), ["11"], "G sees F's A: dynamic scope");
    assert_eq!(run(&mut s, &["A"]), ["5"]);
    assert_eq!(run(&mut s, &["G"]), ["15"]);
}

#[test]
fn a_loop_with_labels_and_branches() {
    let mut s = Session::default();
    define(
        &mut s,
        &["∇Z←FACT N", "Z←1", "L:→(N≤1)/0", "Z←Z×N ⋄ N←N-1 ⋄ →L", "∇"],
    );
    assert_eq!(run(&mut s, &["FACT 5"]), ["120"]);
    assert_eq!(run(&mut s, &["(FACT 3)+FACT 4"]), ["30"]);
}

#[test]
fn a_niladic_function_and_one_without_a_result() {
    let mut s = Session::default();
    define(&mut s, &["∇HELLO", "'HELLO'", "⎕←2+2∇", "∇Z←TEN", "Z←10∇"]);
    assert_eq!(run(&mut s, &["HELLO"]), ["HELLO", "4"]);
    assert_eq!(run(&mut s, &["TEN+1"]), ["11"]);
    assert_eq!(run(&mut s, &["1+HELLO"])[0], "HELLO", "it ran");
    assert_eq!(run(&mut s, &["1+HELLO"])[2], "VALUE ERROR");
}

#[test]
fn a_function_with_no_value_for_its_result() {
    let mut s = Session::default();
    define(&mut s, &["∇Z←NONE X", "X∇"]);
    assert_eq!(run(&mut s, &["NONE 1"]), ["1"], "its line's value shown");
    assert_eq!(run(&mut s, &["1+NONE 1"])[1], "VALUE ERROR");
}

#[test]
fn an_error_names_the_function_and_line() {
    let mut s = Session::default();
    define(&mut s, &["∇Z←AVERAGE X", "Z←(+/X)÷⍴X∇"]);
    assert_eq!(
        run(&mut s, &["AVERAGE 4 9 'B'"]),
        ["DOMAIN ERROR", "AVERAGE[1] Z←(+/X)÷⍴X", "              ^"]
    );
    assert_eq!(run(&mut s, &["X"])[0], "VALUE ERROR", "X was restored");
}

#[test]
fn quad_fx_quad_cr_and_quad_nc() {
    let mut s = Session::default();
    assert_eq!(run(&mut s, &["⎕FX 'Z←DOUBLE X' 'Z←2×X'"]), ["DOUBLE"]);
    assert_eq!(run(&mut s, &["DOUBLE 4"]), ["8"]);
    assert_eq!(run(&mut s, &["⎕CR 'DOUBLE'"]), ["Z←DOUBLE X", "Z←2×X     "]);
    assert_eq!(run(&mut s, &["⎕FX 2 5⍴'Z←T  Z←3 '"]), ["T"]);
    assert_eq!(run(&mut s, &["⎕FX 'Z←' 'Z←3'"]), ["1"], "the row at fault");
    assert_eq!(
        run(&mut s, &["V←1 ⋄ ⎕NC 3 6⍴'DOUBLEV     ⎕IO   '"]),
        ["3 2 2"]
    );
    assert_eq!(run(&mut s, &["⎕NC '1X'"]), ["¯1"]);
    assert_eq!(run(&mut s, &["⎕EX 'DOUBLE' ⋄ ⎕NC 'DOUBLE'"]), ["1", "0"]);
}

#[test]
fn names_in_use_are_defn_and_syntax_errors() {
    let mut s = Session::default();
    define(&mut s, &["V←1", "∇F", "1∇"]);
    assert_eq!(run(&mut s, &["∇V"]), ["DEFN ERROR"]);
    assert_eq!(s.prompt(), "      ");
    assert_eq!(run(&mut s, &["F←2"])[0], "SYNTAX ERROR");
    assert_eq!(run(&mut s, &["⎕FX (,'V') (,'1')"]), ["1"]);
}

#[test]
fn the_editor_displays_and_replaces_lines() {
    let mut s = Session::default();
    define(&mut s, &["∇Z←SQ X", "Z←X+X∇"]);
    assert_eq!(run(&mut s, &["∇SQ[⎕1]"]), ["[1]   Z←X+X"]);
    define(&mut s, &["[1] Z←X×X", "∇"]);
    assert_eq!(run(&mut s, &["SQ 5"]), ["25"]);
    assert_eq!(run(&mut s, &[")ERASE SQ", ")FNS"]), Vec::<String>::new());
}

#[test]
fn deep_recursion_is_limited() {
    let mut s = Session::default();
    define(&mut s, &["∇Z←DOWN N", "Z←0 ⋄ →(N=0)/0", "Z←1+DOWN N-1∇"]);
    define(&mut s, &["∇Z←R N", "Z←R N∇"]);
    assert_eq!(run(&mut s, &["DOWN 50"]), ["50"]);
    assert!(run(&mut s, &["R 1"])[0].ends_with("FULL"));
}
