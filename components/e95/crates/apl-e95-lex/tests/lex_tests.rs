use apl_e95_lex::{Kind, lex};
use apl_e95_value::Number;

fn kinds(line: &str) -> Vec<Kind> {
    lex(line)
        .expect("lexes")
        .into_iter()
        .map(|t| t.kind)
        .collect()
}

#[test]
fn numbers_names_and_glyphs() {
    assert_eq!(
        kinds("¯1.5E2+abc_1"),
        [
            Kind::Num(Number::Int(-150)),
            Kind::Glyph('+'),
            Kind::Name("abc_1".into())
        ]
    );
    assert_eq!(
        kinds("⎕IO←⎕"),
        [
            Kind::Quad("IO".into()),
            Kind::Assign,
            Kind::Quad(String::new())
        ]
    );
    assert_eq!(
        kinds("+.× 1 ⋄ X"),
        [
            Kind::Glyph('+'),
            Kind::Glyph('.'),
            Kind::Glyph('×'),
            Kind::Num(Number::Int(1)),
            Kind::Diamond,
            Kind::Name("X".into())
        ]
    );
}

#[test]
fn literals_and_comments() {
    assert_eq!(
        kinds("'CAN''T' ⍝ 'note'"),
        [Kind::Str("CAN'T".chars().collect())]
    );
    assert_eq!(kinds(".5"), [Kind::Num(Number::Float(0.5))]);
}

#[test]
fn what_cannot_be_read_says_where() {
    assert_eq!(lex("1 'AB").expect_err("unclosed").caret, Some(2));
    assert_eq!(lex("1 $").expect_err("no such").caret, Some(2));
}
