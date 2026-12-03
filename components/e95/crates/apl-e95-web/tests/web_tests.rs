use apl_e95_session::Session;
use apl_e95_web::{OFF, PICTURE, reply};

#[test]
fn a_line_in_and_the_screen_lines_out() {
    let mut s = Session::default();
    assert_eq!(reply(&mut s, "2 2⍴⍳4"), "1 2\n3 4");
    assert_eq!(reply(&mut s, "A←1"), "");
    assert_eq!(reply(&mut s, ")OFF"), OFF);
    assert_eq!(
        reply(&mut s, "A"),
        "VALUE ERROR\n      A\n      ^",
        "a clear session follows"
    );
}

#[test]
fn a_picture_comes_after_the_lines_as_one_line_of_json() {
    let mut s = Session::default();
    reply(&mut s, "126 ⎕SVO 2 6⍴'CTL126DAT126'");
    reply(&mut s, "DAT126←'A\"B'");
    reply(&mut s, "CTL126←514 2,509 0 0,506 50 100,502 10 20 3");
    assert_eq!(
        reply(&mut s, "CTL126←101 ⋄ 1+1"),
        format!(
            "2\n{PICTURE}{}",
            r#"{"field":[1,1,32,80],"marks":[{"line":[[0,0],[0.5,1]],"color":2,"style":0,"width":1},{"text":"A\"B","at":[0.1,0.2],"color":2}]}"#
        )
    );
}
