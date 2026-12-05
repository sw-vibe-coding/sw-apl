//! Editor 1, the line editor, as the APL2 Language Reference (1994)
//! chapter 9 describes it: the prompts, the commands in brackets, and
//! the closing del. The editor only edits text; the session fixes it.

use apl_e95_editor::{Editor, Step};

fn text(e: &Editor) -> Vec<String> {
    e.text()
}

#[test]
fn a_new_definition_prompts_line_by_line_and_closes() {
    let mut e = Editor::new("Z←MEAN X", &[], "");
    assert_eq!(e.prompt(), "[1]   ");
    assert_eq!(e.take("Z←+/X"), (vec![], Step::Open));
    assert_eq!(e.prompt(), "[2]   ");
    assert_eq!(e.take("Z←Z÷⍴X∇"), (vec![], Step::Close));
    assert_eq!(text(&e), ["Z←MEAN X", "Z←+/X", "Z←Z÷⍴X"]);
}

#[test]
fn a_del_alone_closes_and_a_blank_line_is_skipped() {
    let mut e = Editor::new("F", &[], "");
    e.take("");
    assert_eq!(e.prompt(), "[1]   ");
    assert_eq!(e.take("   ∇").1, Step::Close);
    assert_eq!(text(&e), ["F"]);
}

#[test]
fn an_existing_function_opens_after_its_last_line() {
    let e = Editor::new("F", &["F".into(), "1".into(), "2".into()], "");
    assert_eq!(e.prompt(), "[3]   ");
}

#[test]
fn lines_are_replaced_and_inserted_by_number() {
    let mut e = Editor::new("F", &["F".into(), "'A'".into(), "'C'".into()], "");
    e.take("[1.5] 'B'");
    assert_eq!(e.prompt(), "[1.6] ");
    e.take("[2] 'D'");
    e.take("[0] Z←F");
    assert_eq!(e.take("∇").1, Step::Close);
    assert_eq!(text(&e), ["Z←F", "'A'", "'B'", "'D'"]);
}

#[test]
fn a_number_alone_prompts_for_that_line() {
    let mut e = Editor::new("F", &["F".into(), "1".into()], "");
    assert_eq!(e.take("[1]").0, Vec::<String>::new());
    assert_eq!(e.prompt(), "[1]   ");
}

#[test]
fn the_display_commands() {
    let mut e = Editor::new(
        "F",
        &["Z←F".into(), "Z←1".into(), "Z←2".into()],
        "2026-12-03 9.15.00 (GMT-8)",
    );
    assert_eq!(
        e.take("[⎕]").0,
        [
            "    ∇",
            "[0]   Z←F",
            "[1]   Z←1",
            "[2]   Z←2",
            "    ∇ 2026-12-03 9.15.00 (GMT-8)"
        ]
    );
    assert_eq!(e.prompt(), "[3]   ");
    assert_eq!(e.take("[⎕2]").0, ["[2]   Z←2"]);
    assert_eq!(e.prompt(), "[2.1] ");
    assert_eq!(e.take("[⎕1-2]").0, ["[1]   Z←1", "[2]   Z←2"]);
    assert_eq!(e.take("[⎕-1]").0, ["[0]   Z←F", "[1]   Z←1"]);
}

#[test]
fn delete_and_quit() {
    let mut e = Editor::new("F", &["F".into(), "1".into(), "2".into(), "3".into()], "");
    e.take("[∆1 3]");
    assert_eq!(text(&e), ["F", "2"]);
    assert_eq!(e.take("[→]").1, Step::Quit);
}

#[test]
fn a_command_on_the_opening_line() {
    let (mut e, shown, step) = Editor::open("F[⎕1]∇", &["F".into(), "1".into()], "").unwrap();
    assert_eq!((shown, step), (vec!["[1]   1".to_string()], Step::Close));
    let (_, shown, step) = Editor::open("G", &[], "").unwrap();
    assert_eq!((shown, step), (vec![], Step::Open));
    assert!(Editor::open("", &[], "").is_none());
    e.take("");
}
