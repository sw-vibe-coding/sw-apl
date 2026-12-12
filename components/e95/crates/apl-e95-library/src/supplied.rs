//! Library 2: the supplied workspaces, built in from `ws/e95/`, so the
//! terminal and the page have the same ones.

/// The supplied workspaces, by name.
const WORKSPACES: [(&str, &str); 2] = [
    (
        "GRAPHS",
        include_str!("../../../../../ws/e95/GRAPHS.e.apl.ws"),
    ),
    ("LIFE", include_str!("../../../../../ws/e95/LIFE.e.apl.ws")),
];

/// Library 2, read-only.
#[derive(Clone, Copy, Debug, Default)]
pub struct Supplied;

impl Supplied {
    /// The supplied workspaces' names, in order.
    #[must_use]
    pub fn names() -> Vec<String> {
        let mut names: Vec<String> = WORKSPACES.iter().map(|(n, _)| (*n).to_string()).collect();
        names.sort();
        names
    }

    /// The supplied workspace `name`'s text.
    #[must_use]
    pub fn read(name: &str) -> Option<&'static str> {
        WORKSPACES.iter().find(|(n, _)| *n == name).map(|(_, t)| *t)
    }
}
