//! The call: its locals put in place, and put back.

use apl_e95_defn::Defn;
use apl_e95_func::{Func, Operand, Operands, listed};
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind};

use crate::body::{admit, body};

/// What a local name meant before the call: a variable's (or a system
/// variable's) value, a function, an operand function.
type Saved = (String, Option<Array>, Option<Defn>, Option<Func>);

/// Call the function `name` with its arguments, or the operator `name`
/// with its operands and arguments: its result, if its result name had
/// a value when it ended.
///
/// # Errors
/// VALUE ERROR for no such function; SYNTAX ERROR for a left argument
/// a monadic function cannot take, or an operator called without its
/// operands or a function with some; WS FULL past the depth; what its
/// lines report.
pub fn call(
    name: &str,
    ops: Option<Operands>,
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
    admit(h, ops, (l, r), st)?;
    let saved = locals(&defn, (ops, l, r), st);
    st.depth += 1;
    let ran = body(&defn, st);
    st.depth -= 1;
    let z = h.result.as_ref().and_then(|z| st.vars.get(z).cloned());
    restore(saved, st);
    ran.map(|()| z)
}

/// Put the call's local names in place: what each meant put aside, and
/// the arguments and operands given their values. What was put aside.
fn locals(
    defn: &Defn,
    (ops, l, r): (Option<Operands>, Option<&Array>, Option<&Array>),
    st: &mut State,
) -> Vec<Saved> {
    let (h, labels) = (&defn.header, defn.labels());
    let names = h
        .local_names()
        .into_iter()
        .chain(labels.iter().map(|(n, _)| n.clone()));
    let saved: Vec<Saved> = names.map(|n| save(&n, st)).collect();
    let args = [(&h.left, l), (&h.right, r)].into_iter();
    let args = args.filter_map(|(n, a)| Some((n.as_ref()?, Operand::Arr(a?.clone()))));
    for (name, value) in h.operands.iter().zip(listed(ops)).chain(args) {
        match value {
            Operand::Fun(f) => drop(st.operands.insert(name.clone(), f)),
            Operand::Arr(a) => drop(st.vars.insert(name.clone(), a)),
        }
    }
    saved
}

/// Put aside what `name` means now.
fn save(name: &str, st: &mut State) -> Saved {
    match name.strip_prefix('⎕') {
        Some(sys) => (name.to_string(), st.sys(sys), None, None),
        None => (
            name.to_string(),
            st.vars.remove(name),
            st.fns.remove(name),
            st.operands.remove(name),
        ),
    }
}

/// Give each name back what it meant, after the function's own uses
/// of it are gone.
fn restore(saved: Vec<Saved>, st: &mut State) {
    for (name, var, defn, operand) in saved.into_iter().rev() {
        if let Some(sys) = name.strip_prefix('⎕') {
            if let Some(a) = var {
                let _ = st.set_sys(sys, &a);
            }
            continue;
        }
        st.vars.remove(&name);
        st.operands.remove(&name);
        if let Some(f) = operand {
            st.operands.insert(name.clone(), f);
        }
        if let Some(a) = var {
            st.vars.insert(name.clone(), a);
        }
        if let Some(d) = defn {
            st.fns.insert(name, d);
        }
    }
}
