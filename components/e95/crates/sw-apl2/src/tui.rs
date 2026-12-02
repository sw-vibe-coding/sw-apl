//! `--tui`: the session full screen, as the 3279 Model 3 showed it --
//! 32 rows of 80, the input line at the bottom, input in turquoise,
//! output in green and an error's message in red, on black. The
//! screen itself is `apl-e95-screen`'s model; this only draws it and
//! passes it the keys.

use std::io::{self, Write};

use apl_e95_screen::{COLUMNS, Kind, ROWS, Screen};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor};
use crossterm::terminal::{Clear, ClearType};
use crossterm::{cursor, execute, queue, terminal};

use crate::term::{color, key};

/// Run the session full screen until `)OFF`, Ctrl-C or Ctrl-D.
///
/// # Errors
/// I/O errors from the terminal.
pub fn run() -> io::Result<()> {
    let mut out = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(out, terminal::EnterAlternateScreen)?;
    let result = session(&mut out);
    execute!(out, ResetColor, terminal::LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    result
}

/// Draw, take a key, until the session ends.
fn session(out: &mut impl Write) -> io::Result<()> {
    let mut screen = Screen::default();
    while !screen.off() {
        draw(out, &screen)?;
        let Event::Key(press) = event::read()? else {
            continue;
        };
        if press.kind == KeyEventKind::Release {
            continue;
        }
        let ctrl = press.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && matches!(press.code, KeyCode::Char('c' | 'd')) {
            return Ok(());
        }
        if let Some(key) = key(press.code, press.modifiers.contains(KeyModifiers::ALT)) {
            screen.key(key);
        }
    }
    Ok(())
}

/// The screen's rows, the input line under them, the cursor in it.
fn draw(out: &mut impl Write, screen: &Screen) -> io::Result<()> {
    let (width, height) = size();
    let rows = screen.rows();
    let rows = &rows[rows.len().saturating_sub(height.saturating_sub(1))..];
    let input = (Kind::In, screen.input());
    let shown = rows.iter().map(|l| (l.kind, l.text.clone())).chain([input]);
    queue!(out, SetBackgroundColor(Color::Black), Clear(ClearType::All))?;
    for (row, (kind, text)) in (0u16..).zip(shown) {
        let text: String = text.chars().take(width).collect();
        queue!(
            out,
            cursor::MoveTo(0, row),
            SetForegroundColor(color(kind)),
            Print(text)
        )?;
    }
    let at = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
    queue!(
        out,
        cursor::MoveTo(at(screen.cursor().min(width)), at(rows.len()))
    )?;
    out.flush()
}

/// The columns and rows to draw in: the terminal's, no more than the
/// 3279's; a terminal that cannot say its size gets the 3279's.
fn size() -> (usize, usize) {
    let size = terminal::size().ok().filter(|&(w, h)| w > 0 && h > 0);
    size.map_or((COLUMNS, ROWS), |(w, h)| {
        (usize::from(w).min(COLUMNS), usize::from(h).min(ROWS))
    })
}
