use apl_e95_session::Session;
use apl_e95_web::{OFF, reply};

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
