//! The libraries: a directory keeps workspaces by name, lists only
//! (E)'s, and library 2 is built in.

use apl_e95_library::{Dir, Store, Supplied};

#[test]
fn a_directory_keeps_lists_and_drops_e_workspaces_only() {
    let path = std::env::temp_dir().join(format!("sw-apl2-lib-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    let mut lib = Dir(path.clone());
    assert!(lib.names().is_empty(), "no directory yet: an empty library");
    lib.write("ONE", "⍝!MODES (E)\n").unwrap();
    lib.write("TWO", "x").unwrap();
    std::fs::write(path.join("OTHER.ab.apl.ws"), "not ours").unwrap();
    assert_eq!(lib.names(), ["ONE", "TWO"]);
    assert_eq!(lib.read("ONE").as_deref(), Some("⍝!MODES (E)\n"));
    assert!(lib.read("OTHER").is_none());
    assert!(lib.remove("TWO") && !lib.remove("TWO"));
    assert_eq!(lib.names(), ["ONE"]);
    std::fs::remove_dir_all(&path).unwrap();
}

#[test]
fn library_2_is_built_in() {
    assert!(Supplied::names().contains(&"LIFE".to_string()));
    assert!(Supplied::read("LIFE").unwrap().contains("⍝!MODES (E)"));
    assert!(Supplied::read("NONE").is_none());
}
