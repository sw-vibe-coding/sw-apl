//! sw-apl2: (E) '95, IBM APL2 Version 2 as the owner used it on a 3279
//! (docs/mode-e.md). One mode. Typed at the terminal a line at a time,
//! the session indents six spaces for input as APL2 does; with
//! `-f FILE` it runs the file, echoing each line at the indent; with
//! `--tui` the session is full screen, as on the 3279.

mod run;
mod term;
mod tui;

use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;

/// Full `-V` / `--version` block: name, copyright, license,
/// repository, then build information from `build.rs`.
pub const VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    "\nCopyright (c) 2026 Michael A Wright\n",
    "License: MIT\n",
    "Repository: https://github.com/sw-vibe-coding/sw-apl\n\n",
    "Build Information:\n  Host: ",
    env!("BUILD_HOST"),
    "\n  Commit: ",
    env!("GIT_HASH"),
    "\n  Timestamp: ",
    env!("BUILD_TIMESTAMP"),
);

/// IBM APL2, Version 2, as on a 3279: the (E) '95 mode of sw-apl.
#[derive(Debug, Parser)]
#[command(
    name = "sw-apl2",
    version = VERSION,
    about,
    long_about = "IBM APL2, Version 2, as on a 3279 color display under \
                  VM/CMS: the (E) '95 mode of sw-apl, a clean-room \
                  interpreter written in Rust, with arrays whose items \
                  may be arrays.",
    after_long_help = include_str!("cli_help.txt")
)]
struct Args {
    /// Run FILE in batch mode instead of the interactive session.
    #[arg(short = 'f', long = "file", value_name = "FILE")]
    file: Option<PathBuf>,

    /// Do not echo input lines (with their indent) in batch mode.
    #[arg(long = "no-echo")]
    no_echo: bool,

    /// Show the session full screen, as the 3279 did: 32 rows of 80,
    /// the input line at the bottom, in the 3279's colors.
    #[arg(long = "tui", conflicts_with = "file")]
    tui: bool,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let outcome = match &args.file {
        Some(path) => {
            std::fs::read_to_string(path).and_then(|text| run::batch(&text, !args.no_echo))
        }
        None if args.tui => tui::run(),
        None if std::io::stdin().is_terminal() => run::interactive(),
        None => std::io::read_to_string(std::io::stdin())
            .and_then(|text| run::batch(&text, !args.no_echo)),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("sw-apl2: {err}");
            ExitCode::FAILURE
        }
    }
}
