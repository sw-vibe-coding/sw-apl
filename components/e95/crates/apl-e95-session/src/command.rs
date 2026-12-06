//! The system commands: those of the active workspace here, those of
//! workspaces and libraries in apl-e95-wscmd.

use apl_e95_wscmd::{Ctx, Wsid};

use crate::session::{Reply, Session};

/// The answer to `)` followed by `words`.
pub fn command(s: &mut Session, words: &str) -> Reply {
    let mut parts = words.split_whitespace();
    let name = parts.next().unwrap_or("").to_uppercase();
    let rest: Vec<&str> = parts.collect();
    let off = name == "OFF" && rest.is_empty();
    let lines = match (name.as_str(), rest.as_slice()) {
        ("CLEAR", []) => clear(s),
        ("VARS", []) => list(s.st.vars.keys()),
        ("FNS", []) => list(s.st.fns.keys()),
        ("ERASE", names) if !names.is_empty() => erase(s, names),
        ("OFF", []) => Vec::new(),
        (name, args) => {
            let mut cx = Ctx::new(&mut s.st, &mut s.wsid, &mut s.user);
            apl_e95_wscmd::command(name, args, &mut cx)
        }
    };
    Reply {
        off,
        ..Reply::text(lines)
    }
}

/// The names of variables or of functions, in order.
fn list<'a>(names: impl Iterator<Item = &'a String>) -> Vec<String> {
    let names: Vec<&str> = names.map(String::as_str).collect();
    if names.is_empty() {
        Vec::new()
    } else {
        vec![names.join("  ")]
    }
}

/// Erase `names`, and name those there were not.
fn erase(s: &mut Session, names: &[&str]) -> Vec<String> {
    let missing: Vec<&str> = names
        .iter()
        .copied()
        .filter(|n| s.st.vars.remove(*n).is_none() & s.st.fns.remove(*n).is_none())
        .collect();
    if missing.is_empty() {
        Vec::new()
    } else {
        vec![format!("NOT ERASED: {}", missing.join(" "))]
    }
}

/// A clear workspace, the session variables kept.
fn clear(s: &mut Session) -> Vec<String> {
    s.st = s.st.cleared();
    s.wsid = Wsid::default();
    vec![s.wsid.to_string()]
}
