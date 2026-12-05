//! `⎕FX` and `⎕CR`, and what fixing a definition asks.

use apl_e95_defn::Defn;
use apl_e95_state::State;
use apl_e95_value::{AplError, AplResult, Array, ErrorKind, Item, Number};

use crate::class::{expunge, name_class};
use crate::text::{classes, matrix, rows};

/// `⎕name r`, for the four this crate answers; `None` for another.
pub fn quad(name: &str, l: Option<&Array>, r: &Array, st: &mut State) -> Option<AplResult<Array>> {
    if l.is_some() && ["FX", "CR", "NC", "EX"].contains(&name) {
        return Some(Err(AplError::new(ErrorKind::Syntax)));
    }
    let answer = |f: &dyn Fn(&str, &mut State) -> i64, st: &mut State| {
        let (names, one) = rows(r)?;
        Ok(classes(
            names.iter().map(|n| f(n.trim(), st)).collect(),
            one,
        ))
    };
    Some(match name {
        "FX" => fx(r, st),
        "CR" => cr(r, st),
        "NC" => answer(&|n, st| name_class(n, st), st),
        "EX" => answer(&expunge, st),
        _ => return None,
    })
}

/// Fix the function whose lines are `text` in `st`, stamped now: its
/// name, or the row at fault -- 0 for a header that is not one, or
/// names a variable or a label.
///
/// # Errors
/// The row at fault.
pub fn fix(text: &[String], st: &mut State) -> Result<String, usize> {
    let defn = Defn::fix(text, &(st.hooks.clock)())?;
    let name = defn.header.name.clone();
    if st.vars.contains_key(&name) || st.labels.contains(&name) {
        return Err(0);
    }
    st.fns.insert(name.clone(), defn);
    Ok(name)
}

/// `⎕FX r`: the name fixed, or the row at fault in index origin.
fn fx(r: &Array, st: &mut State) -> AplResult<Array> {
    let (lines, _) = rows(r)?;
    match fix(&lines, st) {
        Ok(name) => Ok(Array::vector(name.chars().map(Item::Char).collect())),
        Err(row) => {
            let row = i64::try_from(row).unwrap_or(i64::MAX) + st.io;
            Ok(Array::number(Number::Int(row)))
        }
    }
}

/// `⎕CR r`: the function's lines as a matrix; an empty one for a name
/// that is not a function's.
fn cr(r: &Array, st: &State) -> AplResult<Array> {
    let (names, _) = rows(r)?;
    let name = names.first().map_or("", |n| n.trim());
    Ok(st
        .fns
        .get(name)
        .map_or_else(|| matrix(&[]), |d| matrix(&d.cr())))
}
