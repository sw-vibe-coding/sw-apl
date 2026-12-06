//! `)WSID`, `)SAVE` and `)DROP`.

use apl_e95_ws::text;

use crate::{Ctx, Wsid, library};

const IMPROPER: &str = "IMPROPER LIBRARY REFERENCE";

/// `)WSID`: `IS` and the identification; with a name, the workspace
/// takes it and `WAS` says what it was.
pub fn wsid(args: &[&str], cx: &mut Ctx) -> Vec<String> {
    match library(args) {
        (_, []) if args.is_empty() => vec![format!("IS {}", cx.wsid)],
        (lib, [name]) => {
            let new = Wsid {
                lib: lib.unwrap_or(1),
                name: Some((*name).to_uppercase()),
            };
            vec![format!("WAS {}", std::mem::replace(cx.wsid, new))]
        }
        _ => vec!["INCORRECT COMMAND".to_string()],
    }
}

/// `)SAVE`: the time stamp, and the name when it was not given.
pub fn save(args: &[&str], cx: &mut Ctx) -> Vec<String> {
    let (target, name) = match target(args, cx) {
        Ok(found) => found,
        Err(why) => return vec![why.to_string()],
    };
    if target != *cx.wsid && cx.user.read(&name).is_some() {
        return vec![format!("NOT SAVED, THIS WS IS {}", cx.wsid)];
    }
    let stamp = (cx.st.hooks.clock)();
    if let Err(why) = cx.user.write(&name, &text(cx.st, &stamp)) {
        return vec![why];
    }
    *cx.wsid = target;
    vec![if args.is_empty() {
        format!("{stamp} {name}")
    } else {
        stamp
    }]
}

/// Where `)SAVE` with `args` saves, and its name: not in a clear
/// workspace without a name, and not in library 2, the supplied
/// workspaces.
fn target(args: &[&str], cx: &Ctx) -> Result<(Wsid, String), &'static str> {
    let target = match library(args) {
        (_, []) if args.is_empty() => cx.wsid.clone(),
        (lib, [name]) => Wsid {
            lib: lib.unwrap_or(1),
            name: Some((*name).to_uppercase()),
        },
        _ => return Err("INCORRECT COMMAND"),
    };
    match &target.name {
        None => Err("NOT SAVED, THIS WS IS CLEAR WS"),
        Some(_) if target.lib != 1 => Err(IMPROPER),
        Some(name) => Ok((target.clone(), name.clone())),
    }
}

/// `)DROP`: the workspace gone from library 1, and the time.
pub fn drop(args: &[&str], cx: &mut Ctx) -> Vec<String> {
    match library(args) {
        (Some(lib), [_]) if lib != 1 => vec![IMPROPER.to_string()],
        (_, [name]) if cx.user.remove(&name.to_uppercase()) => vec![(cx.st.hooks.clock)()],
        (_, [_]) => vec!["WS NOT FOUND".to_string()],
        _ => vec!["INCORRECT COMMAND".to_string()],
    }
}
