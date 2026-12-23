//! `)COPY`.

use apl_e95_state::State;

use crate::load::read;
use crate::{Ctx, library};

/// `)COPY`: the named objects, or all of them, from the workspace into
/// the active one, and `SAVED` and when; `NOT FOUND:` and the names it
/// does not have.
pub fn copy(args: &[&str], cx: &mut Ctx) -> Vec<String> {
    let (lib, rest) = library(args);
    let Some((name, names)) = rest.split_first() else {
        return vec!["INCORRECT COMMAND".to_string()];
    };
    let (from, stamp) = match read(lib.unwrap_or(1), &name.to_uppercase(), cx) {
        Ok(read) => read,
        Err(why) => return vec![why],
    };
    let missing: Vec<String> = wanted(names, &from)
        .into_iter()
        .filter(|n| !take(n, &from, cx.st))
        .collect();
    let mut out = vec![format!("SAVED {stamp}")];
    if !missing.is_empty() {
        out.push(format!("NOT FOUND: {}", missing.join(" ")));
    }
    out
}

/// The objects named, or with no names every object of `from` and the
/// system variables a workspace keeps.
fn wanted(names: &[&str], from: &State) -> Vec<String> {
    if names.is_empty() {
        let all = from.vars.keys().chain(from.fns.keys()).cloned();
        all.chain(["⎕IO", "⎕CT", "⎕PP", "⎕RL", "⎕FC"].map(String::from))
            .collect()
    } else {
        names.iter().map(|n| (*n).to_string()).collect()
    }
}

/// Copy the object `name` of `from` into `st`: whether `from` has it.
fn take(name: &str, from: &State, st: &mut State) -> bool {
    if let Some(sys) = name.strip_prefix('⎕') {
        return from.sys(sys).is_some_and(|a| st.set_sys(sys, &a).is_ok());
    }
    if let Some(a) = from.vars.get(name) {
        st.fns.remove(name);
        st.vars.insert(name.to_string(), a.clone());
    } else if let Some(d) = from.fns.get(name) {
        st.vars.remove(name);
        st.fns.insert(name.to_string(), d.clone());
    } else {
        return false;
    }
    true
}
