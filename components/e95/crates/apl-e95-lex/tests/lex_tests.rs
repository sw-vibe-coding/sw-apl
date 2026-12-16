use apl_e95_lex::{Kind, lex};
use apl_e95_value::{Complex, Number};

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

#[test]
fn complex_constants_in_j_d_and_r() {
    assert_eq!(kinds("3J¯4"), [Kind::Cplx(Complex::new(3.0, -4.0))]);
    assert_eq!(kinds("2J0"), [Kind::Num(Number::Int(2))]);
    assert_eq!(kinds("1D90"), [Kind::Cplx(Complex::new(0.0, 1.0))]);
    assert_eq!(kinds("2D180"), [Kind::Num(Number::Int(-2))]);
    assert_eq!(kinds("3R0"), [Kind::Num(Number::Int(3))]);
    assert_eq!(kinds("1E2J1E1"), [Kind::Cplx(Complex::new(100.0, 10.0))]);
}

#[test]
fn a_j_without_its_imaginary_part_is_malformed() {
    assert!(lex("3J").is_err());
    assert!(lex("3J+1").is_err());
}
