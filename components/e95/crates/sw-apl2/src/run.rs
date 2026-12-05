//! The session, in batch and at the terminal.

use std::io::{self, BufRead, Write};

use apl_e95_session::Session;

/// Run every line of `text`, stopping at `)OFF`, echoing each after
/// its prompt -- the indent, or the line editor's line number -- when
/// `echo` is set.
///
/// # Errors
/// I/O errors writing the transcript.
pub fn batch(text: &str, echo: bool) -> io::Result<()> {
    let mut session = Session::default();
    let mut out = io::stdout().lock();
    for line in text.lines() {
        if echo {
            writeln!(out, "{}{line}", session.prompt())?;
        }
        let reply = session.respond(line);
        for shown in &reply.lines {
            writeln!(out, "{shown}")?;
        }
        if reply.off {
            break;
        }
    }
    out.flush()
}

/// The session at the terminal: the prompt, a line, the reply, until
/// `)OFF` or the end of input.
///
/// # Errors
/// I/O errors reading or writing the terminal.
pub fn interactive() -> io::Result<()> {
    let mut session = Session::default();
    let stdin = io::stdin();
    println!("CLEAR WS");
    loop {
        print!("{}", session.prompt());
        io::stdout().flush()?;
        let mut line = String::new();
        if stdin.lock().read_line(&mut line)? == 0 {
            return Ok(());
        }
        let reply = session.respond(line.trim_end_matches(['\n', '\r']));
        for shown in &reply.lines {
            println!("{shown}");
        }
        if reply.off {
            return Ok(());
        }
    }
}
