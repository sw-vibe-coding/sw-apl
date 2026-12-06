//! (E) '95's workspace and library commands, as the APL2 Language
//! Reference (1994) chapter 10 gives them: `)WSID`, `)SAVE`, `)LOAD`,
//! `)COPY`, `)DROP` and `)LIB`, over library 1, the user's own, and
//! library 2, the supplied workspaces; sw-apl's own `)LIBS`, `)HELP`
//! and `)DIALECT` are apl-e95-own's.

mod copy;
mod load;
mod save;

use std::fmt;

use apl_e95_library::Store;
use apl_e95_state::State;

/// What the commands act on: the active workspace, its name, and
/// library 1.
pub struct Ctx<'a> {
    pub st: &'a mut State,
    pub wsid: &'a mut Wsid,
    pub user: &'a mut dyn Store,
}

impl<'a> Ctx<'a> {
    /// The commands' view of a session.
    pub fn new(st: &'a mut State, wsid: &'a mut Wsid, user: &'a mut dyn Store) -> Ctx<'a> {
        Ctx { st, wsid, user }
    }
}

/// The active workspace's identification: its library and name, or a
/// clear workspace's none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wsid {
    pub lib: usize,
    pub name: Option<String>,
}

impl fmt::Display for Wsid {
    /// `CLEAR WS`; the name; or, in library 2, `2 NAME`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.name {
            None => f.write_str("CLEAR WS"),
            Some(name) if self.lib > 1 => write!(f, "{} {name}", self.lib),
            Some(name) => f.write_str(name),
        }
    }
}

/// The answer to the command `name` with `args`: one of these, one of
/// sw-apl's own (apl-e95-own), or INCORRECT COMMAND.
pub fn command(name: &str, args: &[&str], cx: &mut Ctx) -> Vec<String> {
    match name {
        "WSID" => save::wsid(args, cx),
        "SAVE" => save::save(args, cx),
        "DROP" => save::drop(args, cx),
        "LOAD" => load::load(args, cx),
        "COPY" => copy::copy(args, cx),
        "LIB" => load::lib(args, cx),
        _ => apl_e95_own::command(name, args)
            .unwrap_or_else(|| vec!["INCORRECT COMMAND".to_string()]),
    }
}

/// A library number, if `args` begins with one, and the rest.
fn library<'a, 'b>(args: &'a [&'b str]) -> (Option<usize>, &'a [&'b str]) {
    match args.split_first() {
        Some((n, rest)) if n.chars().all(|c| c.is_ascii_digit()) => (n.parse().ok(), rest),
        _ => (None, args),
    }
}
