//! `)LOAD` and `)LIB`, and reading a workspace for `)COPY`.

use apl_e95_library::Supplied;
use apl_e95_state::State;
use apl_e95_ws::load as read_into;

use crate::{Ctx, Wsid, library};

/// The workspace `name` in library `lib`, read into a clear workspace
/// that keeps the session's variables: it, and when it was saved.
pub fn read(lib: usize, name: &str, cx: &Ctx) -> Result<(State, String), String> {
    let text = match lib {
        1 => cx.user.read(name),
        2 => Supplied::read(name).map(String::from),
        _ => return Err("IMPROPER LIBRARY REFERENCE".to_string()),
    };
    let text = text.ok_or_else(|| "WS NOT FOUND".to_string())?;
    let mut st = cx.st.cleared();
    let stamp = read_into(&text, &mut st)?;
    Ok((st, stamp))
}

/// `)LOAD`: the workspace replaces the active one and names it; `SAVED`
/// and when.
pub fn load(args: &[&str], cx: &mut Ctx) -> Vec<String> {
    let (lib, [name]) = library(args) else {
        return vec!["INCORRECT COMMAND".to_string()];
    };
    let (lib, name) = (lib.unwrap_or(1), name.to_uppercase());
    match read(lib, &name, cx) {
        Ok((st, stamp)) => {
            *cx.st = st;
            *cx.wsid = Wsid {
                lib,
                name: Some(name),
            };
            vec![format!("SAVED {stamp}")]
        }
        Err(why) => vec![why],
    }
}

/// `)LIB`: the workspaces of library 1, or of the one named, their
/// names at nine-column intervals within the print width.
pub fn lib(args: &[&str], cx: &mut Ctx) -> Vec<String> {
    let names = match library(args) {
        (None | Some(1), []) => cx.user.names(),
        (Some(2), []) => Supplied::names(),
        (Some(_), []) => return vec!["IMPROPER LIBRARY REFERENCE".to_string()],
        _ => return vec!["INCORRECT COMMAND".to_string()],
    };
    let mut lines: Vec<String> = Vec::new();
    for name in names {
        let width = name.chars().count().div_ceil(9).max(1) * 9;
        let cell = format!("{name:<width$}");
        match lines.last_mut() {
            Some(line) if line.chars().count() + width <= cx.st.pw => line.push_str(&cell),
            _ => lines.push(cell),
        }
    }
    lines.iter().map(|l| l.trim_end().to_string()).collect()
}
