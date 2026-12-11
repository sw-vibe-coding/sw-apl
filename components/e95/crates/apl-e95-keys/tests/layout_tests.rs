//! (E)'s keyboard: Alt with a key types the 2741 typeball's character,
//! Alt with Shift the second layer, and every character APL2 reads
//! that a US keyboard lacks has a key.

use apl_e95_keys::{LAYOUT, glyph};
use apl_e95_lex::{FUNCTIONS, OPERATORS};

#[test]
fn alt_types_the_typeball_and_shift_the_second_layer() {
    for (key, want) in [
        ('r', "⍴"),
        ('i', "⍳"),
        ('g', "∇"),
        ('l', "⎕"),
        ('=', "×"),
        ('[', "→"),
        ('1', "¨"),
        ('2', "¯"),
        ('8', "≠"),
        ('{', "←"),
        ('+', "÷"),
        ('`', "⋄"),
        (']', "≡"),
        ('%', "⌽"),
        ('&', "⊖"),
        ('^', "⍉"),
        ('*', "⍟"),
        ('$', "⍋"),
        ('#', "⍒"),
        ('@', "⌹"),
        ('!', "!"),
        ('(', "⍱"),
        (')', "⍲"),
        ('E', "⍷"),
        ('L', "⍞"),
        ('H', "⍙"),
        ('B', "⍎"),
        ('N', "⍕"),
        ('C', "⍝"),
        ('?', "⌿"),
        ('>', "⍀"),
    ] {
        assert_eq!(glyph(key), Some(want), "Alt {key}");
    }
}

#[test]
fn a_capital_with_no_second_layer_types_the_first() {
    assert_eq!(glyph('R'), Some("⍴"));
    assert_eq!(glyph('Z'), Some("⊂"));
    assert_eq!(glyph('~'), None);
}

#[test]
fn every_character_apl2_reads_has_a_key() {
    let typed: String = LAYOUT.iter().map(|&(_, g)| g).collect();
    let keyboard = "+-=*!?<>|~,./\\";
    let needed = format!("{FUNCTIONS}{OPERATORS}←→⋄⎕⍞⍝¯∆⍙∇");
    let missing: String = needed
        .chars()
        .filter(|c| !typed.contains(*c) && !keyboard.contains(*c))
        .collect();
    assert_eq!(missing, "", "characters with no key");
}

#[test]
fn no_key_types_two_characters() {
    let mut keys: Vec<char> = LAYOUT.iter().map(|&(k, _)| k).collect();
    keys.sort_unstable();
    let before = keys.len();
    keys.dedup();
    assert_eq!(keys.len(), before);
}
