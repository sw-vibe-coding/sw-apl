//! A line in, the screen's lines out.

use apl_e95_session::Session;

/// The last line of a reply that ended the session, after which the
/// page starts a clear one.
pub const OFF: &str = "\u{1}OFF";

/// What `session` shows for `line`, a line to a line; a session ended
/// by `)OFF` adds [`OFF`] and begins again, clear.
pub fn reply(session: &mut Session, line: &str) -> String {
    let r = session.respond(line);
    let mut lines = r.lines;
    if r.off {
        *session = Session::default();
        lines.push(OFF.to_string());
    }
    lines.join("\n")
}
