//! (E) '95's libraries (docs/mode-e.md, "System commands"): library 1
//! is the user's own, kept in a directory at the terminal (and in the
//! browser's storage on the page, apl-e95-storage); library 2 holds
//! the supplied workspaces, built in. A workspace is a file named `NAME.e.apl.ws`,
//! the `e` saying it runs in (E) alone, so the other modes neither
//! list nor load it, and (E) lists and loads no other.

mod dir;
mod store;
mod supplied;

pub use dir::Dir;
pub use store::Store;
pub use supplied::Supplied;

/// The end of a workspace file's name: `NAME.e.apl.ws`.
pub const SUFFIX: &str = ".e.apl.ws";
