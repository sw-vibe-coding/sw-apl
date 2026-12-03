//! A line in, the screen's lines out.

use apl_e95_session::Session;

use crate::picture::json;

/// The last line of a reply that ended the session, after which the
/// page starts a clear one.
pub const OFF: &str = "\u{1}OFF";

/// The start of a reply's last line when a request showed graphics:
/// the picture follows, as JSON.
pub const PICTURE: &str = "\u{1}PICTURE ";

/// What `session` shows for `line`, a line to a line; then any picture
/// a request showed, as [`PICTURE`] and its JSON; a session ended by
/// `)OFF` adds [`OFF`] and begins again, clear.
pub fn reply(session: &mut Session, line: &str) -> String {
    let r = session.respond(line);
    let mut lines = r.lines;
    if let Some(picture) = &r.picture {
        lines.push(format!("{PICTURE}{}", json(picture)));
    }
    if r.off {
        *session = Session::default();
        lines.push(OFF.to_string());
    }
    lines.join("\n")
}
