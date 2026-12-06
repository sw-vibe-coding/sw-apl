//! (E) '95's workspace file: the active workspace written as APL2 that
//! rebuilds it -- the system variables a workspace keeps, each variable
//! assigned its value, each function between dels with its fix time --
//! and read back by running it. A file says it is (E)'s on its second
//! line, `⍝!MODES (E)`, as the other modes' files name theirs.

mod literal;
mod read;
mod write;

pub use literal::literal;
pub use read::load;
pub use write::text;
