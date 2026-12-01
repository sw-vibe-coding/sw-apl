//! The system commands (E) has so far.

use crate::session::{Reply, Session};

/// The answer to `)` followed by `words`.
pub fn command(s: &mut Session, words: &str) -> Reply {
    let mut parts = words.split_whitespace();
    let name = parts.next().unwrap_or("").to_uppercase();
    let rest: Vec<&str> = parts.collect();
    let lines = match (name.as_str(), rest.as_slice()) {
        ("CLEAR", []) => clear(s),
        ("WSID", []) => vec![s.wsid.clone()],
        ("WSID", [new]) => vec![format!(
            "WAS {}",
            std::mem::replace(&mut s.wsid, (*new).to_string())
        )],
        ("VARS", []) => vars(s),
        ("ERASE", names) if !names.is_empty() => erase(s, names),
        ("OFF", []) => {
            return Reply {
                lines: Vec::new(),
                off: true,
            };
        }
        _ => vec!["INCORRECT COMMAND".to_string()],
    };
    Reply { lines, off: false }
}

/// The variables' names, in order.
fn vars(s: &Session) -> Vec<String> {
    let names: Vec<&str> = s.st.vars.keys().map(String::as_str).collect();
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
        .filter(|n| s.st.vars.remove(*n).is_none())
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
    s.wsid = "CLEAR WS".to_string();
    vec![s.wsid.clone()]
}
