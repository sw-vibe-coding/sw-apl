//! The call: its locals put in place, and put back.

use apl_e95_defn::Defn;
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Number};

use crate::body::{admit, body};

/// What a local name meant before the call: a variable's (or a system
/// variable's) value, a function.
type Saved = (String, Option<Array>, Option<Defn>);

/// Call the function `name` with its arguments: its result, if its
/// result name had a value when it ended.
///
/// # Errors
/// VALUE ERROR for no such function; SYNTAX ERROR for a left argument
/// a monadic function cannot take; WS FULL past the depth; what its
/// lines report.
pub fn call(
    name: &str,
    l: Option<&Array>,
    r: Option<&Array>,
    st: &mut State,
) -> AplResult<Option<Array>> {
    let defn = st
        .fns
        .get(name)
        .cloned()
        .ok_or_else(|| AplError::new(ErrorKind::Value))?;
    let h = &defn.header;
    admit(h, l, r, st)?;
    let (saved, before) = locals(&defn, l, r, st);
    st.depth += 1;
    let ran = body(&defn, st);
    st.depth -= 1;
    let z = h.result.as_ref().and_then(|z| st.vars.get(z).cloned());
    st.labels.truncate(before);
    restore(saved, st);
    ran.map(|()| z)
}

/// Put the call's local names in place: what each meant put aside, the
/// arguments given their values and the labels their lines. What was
/// put aside, and how many labels were running before.
fn locals(
    defn: &Defn,
    l: Option<&Array>,
    r: Option<&Array>,
    st: &mut State,
) -> (Vec<Saved>, usize) {
    let h = &defn.header;
    let labels = defn.labels();
    let names = h.local_names().into_iter();
    let names: Vec<String> = names.chain(labels.iter().map(|(n, _)| n.clone())).collect();
    let saved: Vec<Saved> = names.iter().map(|n| save(n, st)).collect();
    for (name, a) in [(&h.left, l), (&h.right, r)] {
        if let (Some(name), Some(a)) = (name, a) {
            st.vars.insert(name.clone(), a.clone());
        }
    }
    let before = st.labels.len();
    for (label, line) in &labels {
        let line = Number::Int(i64::try_from(*line).unwrap_or(0));
        st.vars.insert(label.clone(), Array::number(line));
        st.labels.push(label.clone());
    }
    (saved, before)
}

/// Put aside what `name` means now.
fn save(name: &str, st: &mut State) -> Saved {
    match name.strip_prefix('⎕') {
        Some(sys) => (name.to_string(), st.sys(sys), None),
        None => (name.to_string(), st.vars.remove(name), st.fns.remove(name)),
    }
}

/// Give each name back what it meant, after the function's own uses
/// of it are gone.
fn restore(saved: Vec<Saved>, st: &mut State) {
    for (name, var, defn) in saved.into_iter().rev() {
        if let Some(sys) = name.strip_prefix('⎕') {
            if let Some(a) = var {
                let _ = st.set_sys(sys, &a);
            }
            continue;
        }
        st.vars.remove(&name);
        if let Some(a) = var {
            st.vars.insert(name.clone(), a);
        }
        if let Some(d) = defn {
            st.fns.insert(name, d);
        }
    }
}
