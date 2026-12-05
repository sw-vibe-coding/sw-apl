//! The full-screen session as a model: what the 3279's 32 rows show,
//! how a line is typed and entered, and which keys type APL
//! characters. A terminal only draws it.

use apl_e95_keys::{Key, glyph};
use apl_e95_screen::{COLUMNS, Kind, ROWS, Screen};

fn typed(screen: &mut Screen, text: &str) {
    for c in text.chars() {
        screen.key(Key::Char(c));
    }
}

fn entered(screen: &mut Screen, text: &str) {
    typed(screen, text);
    screen.key(Key::Enter);
}

fn texts(screen: &Screen) -> Vec<(Kind, String)> {
    screen
        .rows()
        .iter()
        .map(|l| (l.kind, l.text.clone()))
        .collect()
}

#[test]
fn the_screen_is_a_3279_model_3s() {
    assert_eq!((ROWS, COLUMNS), (32, 80));
}

#[test]
fn it_opens_on_a_clear_workspace_with_the_input_at_the_indent() {
    let screen = Screen::default();
    assert_eq!(texts(&screen), [(Kind::Out, "CLEAR WS".to_string())]);
    assert_eq!(screen.input(), "      ");
    assert_eq!(screen.cursor(), 6);
}

#[test]
fn a_line_entered_is_echoed_at_the_indent_and_answered() {
    let mut screen = Screen::default();
    entered(&mut screen, "2+3");
    assert_eq!(
        texts(&screen)[1..],
        [
            (Kind::In, "      2+3".to_string()),
            (Kind::Out, "5".to_string())
        ]
    );
    assert_eq!(screen.input(), "      ");
}

#[test]
fn an_error_message_is_marked_and_the_lines_under_it_are_not() {
    let mut screen = Screen::default();
    entered(&mut screen, "1 2+3 4 5");
    let rows = texts(&screen);
    assert_eq!(rows[2], (Kind::Err, "LENGTH ERROR".to_string()));
    assert!(rows[3..].iter().all(|(k, _)| *k == Kind::Out), "{rows:?}");
}

#[test]
fn the_screen_keeps_the_last_31_lines_above_the_input() {
    let mut screen = Screen::default();
    entered(&mut screen, "⍳40");
    for n in 0..40 {
        entered(&mut screen, &n.to_string());
    }
    let rows = texts(&screen);
    assert_eq!(rows.len(), ROWS - 1);
    assert_eq!(rows.last().unwrap().1, "39");
}

#[test]
fn a_long_line_is_cut_at_80_and_continued_below() {
    let mut screen = Screen::default();
    entered(&mut screen, "100⍴'ABCDEFGHIJ'");
    let rows = texts(&screen);
    assert_eq!(rows[2].1.chars().count(), COLUMNS);
    assert_eq!(rows[3].1, "ABCDEFGHIJ".repeat(2));
}

#[test]
fn the_keys_edit_the_input_line() {
    let mut screen = Screen::default();
    typed(&mut screen, "1+3");
    screen.key(Key::Left);
    screen.key(Key::Backspace);
    typed(&mut screen, "×");
    assert_eq!(screen.input(), "      1×3");
    assert_eq!(screen.cursor(), 8);
    screen.key(Key::Home);
    assert_eq!(screen.cursor(), 6, "home is the indent");
    screen.key(Key::Delete);
    screen.key(Key::End);
    assert_eq!(
        (screen.input(), screen.cursor()),
        ("      ×3".to_string(), 8)
    );
}

#[test]
fn backspace_does_not_eat_the_indent() {
    let mut screen = Screen::default();
    screen.key(Key::Backspace);
    screen.key(Key::Left);
    assert_eq!((screen.input(), screen.cursor()), ("      ".to_string(), 6));
}

#[test]
fn up_and_down_bring_back_earlier_lines() {
    let mut screen = Screen::default();
    entered(&mut screen, "1");
    entered(&mut screen, "2");
    screen.key(Key::Up);
    assert_eq!(screen.input(), "      2");
    screen.key(Key::Up);
    screen.key(Key::Up);
    assert_eq!(screen.input(), "      1", "it stops at the first");
    screen.key(Key::Down);
    assert_eq!(screen.input(), "      2");
    screen.key(Key::Down);
    assert_eq!(screen.input(), "      ");
}

#[test]
fn alt_with_a_key_types_its_apl_character() {
    assert_eq!(glyph('r'), Some("⍴"));
    assert_eq!(glyph('R'), Some("⍴"));
    assert_eq!(glyph('z'), Some("⊂"));
    assert_eq!(glyph('['), Some("→"));
    assert_eq!(glyph('{'), Some("←"));
    assert_eq!(
        glyph('8'),
        Some("≠"),
        "a key not in the map types its shifted one's"
    );
    assert_eq!(glyph('*'), Some("≠"));
    assert_eq!(glyph('§'), None);
    let mut screen = Screen::default();
    screen.key(Key::Alt('i'));
    typed(&mut screen, "5");
    screen.key(Key::Alt('x'));
    assert_eq!(screen.input(), "      ⍳5⊃");
}

#[test]
fn off_ends_the_session() {
    let mut screen = Screen::default();
    assert!(!screen.off());
    entered(&mut screen, ")OFF");
    assert!(screen.off());
}

#[test]
fn a_definition_is_typed_after_the_line_editors_prompts() {
    let mut screen = Screen::default();
    entered(&mut screen, "∇Z←TWICE X");
    assert_eq!((screen.input(), screen.cursor()), ("[1]   ".to_string(), 6));
    entered(&mut screen, "Z←2×X∇");
    assert_eq!(screen.input(), "      ");
    entered(&mut screen, "TWICE 21");
    let rows = texts(&screen);
    assert_eq!(
        rows[rows.len() - 3..],
        [
            (Kind::In, "[1]   Z←2×X∇".to_string()),
            (Kind::In, "      TWICE 21".to_string()),
            (Kind::Out, "42".to_string()),
        ][..]
    );
}
