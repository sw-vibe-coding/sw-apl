//! A defined function as the APL2 Language Reference (1994) chapter 7
//! describes it: a header naming the result, the arguments and the
//! locals; a body of statements, each with an optional label.

use apl_e95_defn::{Defn, Header};

fn lines(text: &[&str]) -> Vec<String> {
    text.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn headers_of_every_valence() {
    let h = Header::parse("Z←Y ROUND X").unwrap();
    assert_eq!(h.result.as_deref(), Some("Z"));
    assert_eq!(h.left.as_deref(), Some("Y"));
    assert_eq!(h.name, "ROUND");
    assert_eq!(h.right.as_deref(), Some("X"));
    let h = Header::parse("Z←FN X;⎕IO;I;CNT").unwrap();
    assert_eq!(h.locals, ["⎕IO", "I", "CNT"]);
    assert_eq!(h.left, None);
    let h = Header::parse("DUMP;NL∆ X∆").unwrap();
    assert_eq!((h.name.as_str(), h.right.as_deref()), ("DUMP", None));
    assert_eq!(h.locals, ["NL∆", "X∆"], "blanks may separate locals too");
    assert_eq!(h.text(), "DUMP;NL∆;X∆", "shown with semicolons");
    assert!(Header::parse("Z←").is_none());
    assert!(Header::parse("A B C D").is_none());
    let h = Header::parse("Z←L (F OP G) R;T").unwrap();
    assert_eq!((h.name.as_str(), h.operands.len()), ("OP", 2));
    assert_eq!(h.operands, ["F", "G"]);
    assert_eq!(h.text(), "Z←L (F OP G) R;T");
    let h = Header::parse("Z←(F EACH)X").unwrap();
    assert_eq!(
        (h.name.as_str(), h.operands.clone()),
        ("EACH", vec!["F".to_string()])
    );
    assert!(
        Header::parse("(F OP)").is_none(),
        "an operator takes a right argument"
    );
    assert!(Header::parse("Z←(F)X").is_none());
    assert!(Header::parse("1X").is_none());
}

#[test]
fn a_function_fixed_from_its_lines() {
    let d = Defn::fix(
        &lines(&[
            "Z←Y ROUND X",
            "→(0≠⎕NC 'Y')/RN ⍝ GO TO RN",
            "Y←2",
            "RN:Z←(10*-Y)×⌊0.5+X×10*Y",
        ]),
        "",
    )
    .unwrap();
    assert_eq!(d.header.name, "ROUND");
    assert_eq!(d.labels(), [("RN".to_string(), 3)]);
    assert_eq!(d.statement(3), "Z←(10*-Y)×⌊0.5+X×10*Y");
    assert_eq!(d.statement(1), "→(0≠⎕NC 'Y')/RN ⍝ GO TO RN");
    assert_eq!(d.cr()[3], "RN:Z←(10*-Y)×⌊0.5+X×10*Y");
}

#[test]
fn the_last_of_duplicate_labels_counts() {
    let d = Defn::fix(&lines(&["F", "L:1", "L:2", "'A:B'"]), "").unwrap();
    assert_eq!(d.labels(), [("L".to_string(), 2)]);
    assert_eq!(d.statement(3), "'A:B'", "a colon in a literal is no label");
}

#[test]
fn a_bad_header_is_row_0() {
    assert_eq!(Defn::fix(&lines(&["Z←", "1"]), "").err(), Some(0));
    assert_eq!(Defn::fix(&[], "").err(), Some(0));
}
