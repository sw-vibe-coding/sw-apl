//! Tokens.

use apl_e95_value::{Complex, Number};

/// The primitive functions' glyphs.
pub const FUNCTIONS: &str = "+-×÷⌈⌊|*⍟○!~?∧∨⍲⍱<≤=≥>≠⍴⍳,↑↓⌽⊖⍉∊⍋⍒⊥⊤⌹⍎⍕⊂⊃≡⍷⌷";
/// The primitive operators' glyphs: the monadic ones, then the dot
/// of the inner product and the jot of the outer.
pub const OPERATORS: &str = "/\\⌿⍀¨.∘";

/// What a token is.
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Num(Number),
    /// A nonreal constant, written with `J`, `D` or `R`.
    Cplx(Complex),
    /// A quoted literal, its doubled quotes made single.
    Str(Vec<char>),
    Name(String),
    /// A distinguished name, `⎕` and the letters after it; `⎕` alone
    /// is the empty name.
    Quad(String),
    /// A primitive function or operator.
    Glyph(char),
    LParen,
    RParen,
    LBrack,
    RBrack,
    Semi,
    Assign,
    Branch,
    Diamond,
}

/// A token and the column it began at.
#[derive(Debug, Clone, PartialEq)]
pub struct Tok {
    pub kind: Kind,
    pub at: usize,
}

/// The token a single character makes, if it makes one alone.
#[must_use]
pub fn single(c: char) -> Option<Kind> {
    Some(match c {
        '(' => Kind::LParen,
        ')' => Kind::RParen,
        '[' => Kind::LBrack,
        ']' => Kind::RBrack,
        ';' => Kind::Semi,
        '←' => Kind::Assign,
        '→' => Kind::Branch,
        '⋄' => Kind::Diamond,
        _ if FUNCTIONS.contains(c) || OPERATORS.contains(c) => Kind::Glyph(c),
        _ => return None,
    })
}

/// Whether `c` may begin a name.
#[must_use]
pub fn first(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '∆' || c == '⍙'
}
