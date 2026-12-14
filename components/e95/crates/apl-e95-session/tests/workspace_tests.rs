//! Workspaces and libraries in (E): )SAVE, )LOAD, )COPY, )DROP and
//! )LIB over library 1 (here a directory of the test's own) and
//! library 2, the supplied workspaces; and sw-apl's )LIBS, )HELP and
//! )DIALECT.

use apl_e95_library::Dir;
use apl_e95_session::Session;

/// A session whose library 1 is an empty directory of this test's own,
/// and whose clock always reads the same time.
fn session(test: &str) -> Session {
    let path = std::env::temp_dir().join(format!("sw-apl2-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    let mut s = Session {
        user: Dir(path),
        ..Session::default()
    };
    s.st.hooks.clock = || "2026-12-05 9.43.50 (GMT)".to_string();
    s
}

fn out(s: &mut Session, line: &str) -> Vec<String> {
    s.respond(line).lines
}

#[test]
fn save_load_and_drop_in_library_1() {
    let mut s = session("save");
    assert_eq!(out(&mut s, ")SAVE"), ["NOT SAVED, THIS WS IS CLEAR WS"]);
    out(&mut s, "A←(1 2) 'X' ⋄ ⎕IO←0");
    out(&mut s, "∇Z←TWICE X");
    out(&mut s, "Z←2×X");
    out(&mut s, "∇");
    assert_eq!(out(&mut s, ")SAVE NEWWS"), ["2026-12-05 9.43.50 (GMT)"]);
    assert_eq!(out(&mut s, ")WSID"), ["IS NEWWS"]);
    assert_eq!(out(&mut s, ")SAVE"), ["2026-12-05 9.43.50 (GMT) NEWWS"]);
    assert_eq!(out(&mut s, ")CLEAR"), ["CLEAR WS"]);
    assert_eq!(
        out(&mut s, ")SAVE NEWWS"),
        ["NOT SAVED, THIS WS IS CLEAR WS"]
    );
    assert_eq!(
        out(&mut s, ")LOAD NEWWS"),
        ["SAVED 2026-12-05 9.43.50 (GMT)"]
    );
    assert_eq!(out(&mut s, ")WSID"), ["IS NEWWS"]);
    assert_eq!(out(&mut s, "TWICE ⍳3"), ["0 2 4"]);
    assert_eq!(out(&mut s, "≡A"), ["2"]);
    assert_eq!(out(&mut s, ")LIB"), ["NEWWS"]);
    assert_eq!(out(&mut s, ")DROP NEWWS"), ["2026-12-05 9.43.50 (GMT)"]);
    assert_eq!(out(&mut s, ")DROP NEWWS"), ["WS NOT FOUND"]);
    assert_eq!(out(&mut s, ")LOAD NEWWS"), ["WS NOT FOUND"]);
    assert_eq!(out(&mut s, ")LIB"), Vec::<String>::new());
}

#[test]
fn copy_brings_objects_or_all_of_them() {
    let mut s = session("copy");
    out(&mut s, "A←1 2 3 ⋄ B←'TEXT'");
    out(&mut s, ")SAVE PARTS");
    out(&mut s, ")CLEAR");
    out(&mut s, "B←0");
    assert_eq!(
        out(&mut s, ")COPY PARTS A NONE"),
        ["SAVED 2026-12-05 9.43.50 (GMT)", "NOT FOUND: NONE"]
    );
    assert_eq!(out(&mut s, ")VARS"), ["A  B"]);
    assert_eq!(out(&mut s, "B"), ["0"]);
    out(&mut s, ")COPY PARTS");
    assert_eq!(out(&mut s, "B"), ["TEXT"]);
    assert_eq!(out(&mut s, ")WSID"), ["IS CLEAR WS"]);
}

#[test]
fn library_2_holds_the_supplied_workspaces() {
    let mut s = session("lib2");
    assert!(out(&mut s, ")LIB 2").concat().contains("LIFE"));
    assert_eq!(
        out(&mut s, ")LOAD 2 LIFE"),
        ["SAVED 2026-12-05 18.00.00 (GMT)"]
    );
    assert_eq!(out(&mut s, ")WSID"), ["IS 2 LIFE"]);
    assert_eq!(out(&mut s, "GLIDER")[0], ".*......");
    assert_eq!(out(&mut s, ")SAVE"), ["IMPROPER LIBRARY REFERENCE"]);
    assert_eq!(out(&mut s, ")LIB 3"), ["IMPROPER LIBRARY REFERENCE"]);
    assert_eq!(out(&mut s, ")DROP 2 LIFE"), ["IMPROPER LIBRARY REFERENCE"]);
}

#[test]
fn sw_apls_own_commands() {
    let mut s = session("own");
    assert_eq!(out(&mut s, ")DIALECT"), ["(E) '95"]);
    assert_eq!(out(&mut s, ")LIBS"), ["1 USER", "2 SUPPLIED"]);
    let help = out(&mut s, ")HELP");
    assert!(help[0].starts_with("SYSTEM COMMANDS IN (E) '95"));
    assert!(help.iter().any(|l| l.starts_with(")LIB ")));
    assert_eq!(
        out(&mut s, ")HELP DIALECT"),
        [")DIALECT -- THE MODE: (E) '95. SW-APL'S OWN."]
    );
    assert_eq!(out(&mut s, ")HELP NOSUCH"), ["NO HELP FOR NOSUCH"]);
}

#[test]
fn a_defined_operator_is_saved_and_loaded() {
    let mut s = session("operator");
    out(&mut s, "∇Z←L (F OVER G) R");
    out(&mut s, "Z←(G L) F G R∇");
    out(&mut s, ")SAVE OPS");
    out(&mut s, ")CLEAR");
    assert_eq!(out(&mut s, ")LOAD OPS"), ["SAVED 2026-12-05 9.43.50 (GMT)"]);
    assert_eq!(out(&mut s, "3 - OVER | ¯5"), ["¯2"]);
    assert_eq!(out(&mut s, "⎕NC 'OVER'"), ["4"]);
}
