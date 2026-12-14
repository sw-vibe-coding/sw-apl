<p align="center">
  <img src="images/sw-apl-logo.png" alt="sw-apl logo" width="96">
</p>

# sw-apl

[![A timeline of APL, the machines with a live demo on it](images/apl-timeline.webp)](https://sw-apl.softwarewrighter.com/)

**[A timeline of APL](https://sw-apl.softwarewrighter.com/)**: APL's
history and the machines it ran on, each one marked "my live demo"
opening sw-apl in that mode in the browser.

A clean-room APL interpreter, written in Rust from scratch, for the
terminal, a local service, and the browser. It brings back classic
APL the way it was used: traditional glyphs typed as Unicode, the
six-space prompt, a printed transcript, the del editor, and
workspaces saved and loaded by name.

## Modes

sw-apl runs in one of five modes, chosen when a session starts.
Each is modeled on an APL that shipped, and each lists and loads only
the workspaces that run in it, except (U), which keeps none.

| Mode | Modeled on | What it has |
|---|---|---|
| (A) '70 | APL\360, IBM's time-sharing APL for the System/360, used from an IBM 2741 terminal | The APL\360 language; I-beams for system values; `)ORIGIN`, `)DIGITS` and `)WIDTH` for the settings; groups |
| (B) '75 | The APL of the IBM 5100 family of desktop computers (the 5100, 5110 and 5120) | The same core, plus execute, format, and the quad system variables and functions (quad IO, quad FX and the rest); no I-beams, no settings commands, no groups |
| (C) '80 | APL80, Phelps Gates's APL for the TRS-80 Model I home computer | The same core with scan, less what APL80 left out: domino, lamination, the diagonal transpose, the hyperbolic functions, and two specifications in one statement; at most 32 functions of 255 lines. Functions are defined with `)DEF` and `)EDIT` as on APL80, not the del, and a workspace saved in (C) runs in (C) alone. It is typed in APL80's own characters: a lower-case letter for a symbol, as `p` for rho, `%` to divide, `_` to subtract, round brackets to index |
| (D) '83 | IBM Personal Computer APL, from the IBM Madrid Scientific Center, on a PC with both the monochrome and the color display | (B)'s language; ten digits in a line of 79; workspaces of its own; shared variables and AP205, the full-screen processor, drawing on the color display. PC APL's own extensions are not implemented |
| (U) '74 | University of Maryland APL, run as a batch job from punched cards on a UNIVAC 1110 | (A)'s language with scan, punched on an IBM 029, which has no APL characters: each is spelled as a dollar sign and two letters, `$RH` for rho. A deck of cards goes in, a line printer's listing comes out, an error pointing at its card and column. No system commands and no saved workspaces: the deck builds the workspace for its run (`docs/mode-u.md`) |

The 5100's APL is APLSV -- the APL that followed APL\360 at IBM,
adding shared variables, execute, format and the quad names -- cut
down by IBM for a machine with one user: no shared
variables, no time-sharing commands, a 64-column screen, and no
clock (in (B), the date is in 1900, unless a session is started
with `--clock hardware`). (B) follows the 5110 APL
Reference Manual; [docs/mode-b.md](docs/mode-b.md) lists every way it
differs from (A). It is not System/370 APLSV.

[docs/modes.md](docs/modes.md) compares the modes area by area:
data, functions, operators, system values, commands, defining
functions, workspaces, and typing and display.

None of these modes is APL2 or Dyalog: arrays are flat, with no
nesting and no each.

## (E) '95: APL2, a binary of its own

`sw-apl2` is IBM APL2, Version 2, as it ran on a 3279 color display
under VM/CMS in the mid-1990s: arrays whose items may be arrays,
strands, vector assignment, and each matrix column formatted on its
own. It is a separate interpreter with one mode, (E) '95; it uses
sw-apl's primitives for simple arrays and changes none of them.
[docs/mode-e.md](docs/mode-e.md) says what follows IBM's manuals and
what is sw-apl's own, and
[docs/apl2-differences.md](docs/apl2-differences.md) lists how APL2
differs from APL.

```bash
target/release/sw-apl2                        # a session at the terminal
target/release/sw-apl2 --tui                  # full screen, as on the 3279
target/release/sw-apl2 -f samples/99-nested-95.apl
target/release/sw-apl2 --help
```

`--tui` shows 32 rows of 80 with the input line at the bottom, input
in turquoise, output in green and an error's message in red. Alt with
a key, or with Shift and a key, types an APL character (on macOS, set
the Option key to send Meta), and Up and Down recall earlier lines.
[docs/glyph-entry.md](docs/glyph-entry.md) lists every key.

Functions are defined as APL2 defines them: a line that begins with
the del and a header opens the line editor, which prompts with each
line's number in brackets, and a del closes it; quad FX fixes a
function from its lines. Headers give a result, arguments and local
names, labels and branches make loops, and an error in a function is
reported with the function's name and line.
[samples/99-defined-95.apl](samples/99-defined-95.apl) shows them.

Workspaces are saved and loaded as in APL2: `)SAVE`, `)LOAD`, `)COPY`,
`)DROP` and `)LIB` work on library 1, the user's own -- the directory
`work` at the terminal, the browser's storage on the page -- and
library 2 holds the supplied workspaces: LIFE, and GRAPHS, which
draws line graphs, bar and column charts and pie charts after IBM's
GRAPHPAK (`)LOAD 2 GRAPHS`, then `DESCRIBE`). `)LIBS`,
`)HELP` and `)DIALECT` are sw-apl's own, as in the other modes.
[samples/99-workspaces-95.apl](samples/99-workspaces-95.apl) shows them.

In the browser, the (E) page's 3D button shows the screen in the
3279 itself, a 3D model of the display and its keyboard: the session,
and the pictures auxiliary processor 126 draws, appear on its glass,
and typing goes on as before.

sw-apl is not a port; the C interpreter `sw-cor24-apl` and
GNU APL served only as references for expected behavior and for the
conformance corpus in `samples/`.

## Try it

**[sw-apl in your browser](https://sw-apl.softwarewrighter.com/)**

| | | |
|:-:|:-:|:-:|
| <a href="https://sw-apl.softwarewrighter.com/demo.html?mode=A"><img src="pages/machines/70.webp" alt="(A) '70: APL\360 on an IBM 2741, in 3D" width="200"></a><br>(A) '70<br>APL\360 on an IBM 2741, in 3D | <a href="https://sw-apl.softwarewrighter.com/demo.html?mode=U"><img src="pages/machines/029.webp" alt="(U) '74: University of Maryland APL, punched on an IBM 029" width="200"></a><br>(U) '74<br>University of Maryland APL, punched on an IBM 029 | <a href="https://sw-apl.softwarewrighter.com/demo.html?mode=B"><img src="pages/machines/5100.webp" alt="(B) '75: The IBM 5100" width="200"></a><br>(B) '75<br>The IBM 5100 |
| <a href="https://sw-apl.softwarewrighter.com/demo.html?mode=C"><img src="pages/machines/80.webp" alt="(C) '80: APL80 on the TRS-80 Model I" width="200"></a><br>(C) '80<br>APL80 on the TRS-80 Model I | <a href="https://sw-apl.softwarewrighter.com/demo.html?mode=D"><img src="pages/machines/83.webp" alt="(D) '83: IBM PC APL, both displays" width="200"></a><br>(D) '83<br>IBM PC APL, both displays | <a href="https://sw-apl.softwarewrighter.com/demo.html?mode=E"><img src="pages/machines/3279g.webp" alt="(E) '95: APL2 on an IBM 3279, in 3D" width="200"></a><br>(E) '95<br>APL2 on an IBM 3279, in 3D |

The interpreter runs in the tab, compiled to WebAssembly; nothing
typed is sent anywhere, and once loaded it works with the network
off. The site opens on a timeline of APL: the machines with a live
demo are on it, and a click on one opens the demo in that mode. Scroll
sideways for the history before 1970 and the years since. The tabs at
the top of the demo switch mode (a new session, in a clear workspace). A keyboard
on the page gives every glyph a key, so a phone works too.

Some things to type:

```
      )LOAD 1 LEARN        new to APL? an introduction in nine lessons
      START                lesson 1; each lesson names the next
      )HELP                the commands this mode has
      )LIBS                the libraries: 0 yours, 1 CORE, 2 EXTENDED
      )LIB 1               the workspaces sw-apl ships
      )LOAD 1 TTTML        in (B): a machine that learns tic-tac-toe
      PLAY 1               play it; you move first
      )LIB 2               the workspaces in sw-apl-workspaces
      )LOAD 2 COURSE       a longer course, from that repository
```

Library 2 is the workspaces of
**[sw-apl-workspaces](https://github.com/sw-vibe-coding/sw-apl-workspaces)**,
a repository of its own: `)LIB 2` lists them and `)LOAD 2 COURSE`
loads the course. The page reaches it over the network, and at the
terminal it is one flag (see Libraries, below).

`)SAVE` keeps a workspace in the browser's own storage, and Help on
the page covers the rest. **Literate APL**, linked from the page's
footer, is BIRDS and TTTML written as literate programs: each
workspace with its prose, and every example run.

## Commands sw-apl adds

Three system commands no historical system had. They are commands,
never quad names, so no program or saved workspace can come to
depend on them.

| Command | What it does |
|---|---|
| `)DIALECT` | Says which mode the session is in: `(A) '70` or `(B) '75`. It only asks; the mode is chosen at the start |
| `)LIBS` | Lists the libraries the session reaches, by number and name |
| `)HELP` | Lists the commands this mode has; `)HELP LOAD`, or any command, or `)HELP TOPICS`, shows a page |

## Libraries

Workspaces are kept in numbered libraries, as on APL\360: `)LIB N`
lists one, `)LOAD N NAME` and `)COPY N NAME` read from one.

| Library | `)LIBS` name | What it is |
|---|---|---|
| 0 | USER | Yours: `)SAVE` writes here, `)LOAD NAME` reads here. A directory `work/` at the terminal; the browser's own storage in the page |
| 1 | CORE | What sw-apl ships, in `ws/lib1/` (below). Read-only |
| 2 and up | as configured | Any directory of workspaces, configured when the session starts. Read-only |

By convention library 2 is EXTENDED, the workspaces of the
[sw-apl-workspaces](https://github.com/sw-vibe-coding/sw-apl-workspaces)
repository (COURSE and more). The browser demo reaches it already.
At the terminal, name it with a flag:

```bash
target/release/sw-apl --mode 75 --lib 2=../sw-apl-workspaces/ws,EXTENDED
```

or in a file, `sw-apl.toml` in the current directory, or
`~/.config/sw-apl/config.toml`, or one named with `--config FILE`:

```toml
[[library]]
number = 2
name = "EXTENDED"
path = "../sw-apl-workspaces/ws"
```

A relative path is from the file's own directory, and a `--lib`
flag wins over the file for its number. `sw-apl-server` takes the
same flags. A library directory holds workspace files named as
library 1's are, and each mode sees only those that run in it.

## Run it on your machine

Needs [rustup](https://rustup.rs/) and, for the commands below,
[just](https://github.com/casey/just). The repository's
`rust-toolchain.toml` selects Rust 1.89.0 with rustfmt and Clippy;
rustup installs them automatically on the first build. Rust 1.89
or later is required by the CLI's line editor (file locking).

```bash
just release                                  # builds the four binaries
target/release/sw-apl                         # (A) '70 at the terminal
target/release/sw-apl --mode 75               # (B) '75
target/release/sw-apl --mode 80               # (C) '80
target/release/sw-apl -f samples/06-reduce.apl
target/release/sw-apl --help
```

Run it from the repository root, or pass `--library DIR`, so that
`)LOAD 1 NAME` finds the shipped workspaces in `ws/lib1`.

For LicheeRV Nano and Luckfox Pico RV1103, see
[cross-compiling and running on boards](docs/boards.md).

## A 2741 terminal and a service

sw-apl also runs the way APL\360 ran: a service holding one session
per connection, and terminals connecting to it. Everything stays on
your machine -- the service listens on the loopback address only.

`sw-apl-server` is the service, and its mode is every session's
mode. `aplterm` is a 2741 in a terminal window, with the 2741
keyboard and its overstrikes; it takes the mode from the service.

```bash
# (A) '70
target/release/sw-apl-server --mode 70
target/release/aplterm                        # connects to 127.0.0.1:2741

# (B) '75
target/release/sw-apl-server --mode 75
target/release/aplterm
```

Both at once, each service on ports of its own:

```bash
target/release/sw-apl-server --mode 70 --listen 127.0.0.1:2741 --http 127.0.0.1:8360
target/release/sw-apl-server --mode 75 --listen 127.0.0.1:2775 --http 127.0.0.1:8375
target/release/aplterm --connect 127.0.0.1:2741    # (A)
target/release/aplterm --connect 127.0.0.1:2775    # (B)
```

`just demo` builds everything, starts the service and opens a
terminal page in your browser at `http://127.0.0.1:8360/`; `just
demo 75` does the same in (B). `nc 127.0.0.1 2741` works too, as an
emergency client: the protocol is one line each way. If a port is
already in use, the service says so and names the flag to change;
most often an older service is still running, and `aplterm` would
otherwise be talking to that older build.

## Library 1

The workspaces sw-apl ships, in `ws/lib1/`. Each is a plain text
file, and each has a `DESCRIBE` that says what it holds. A file's
name says the modes it runs in, by letter: `NAME.ab.apl.ws` for both,
`NAME.a.apl.ws` or `NAME.b.apl.ws` for one, and `NAME.c.apl.ws` for (C),
which shares no file with the others.

| Workspace | Modes | What it is |
|---|---|---|
| LEARN | both | An introduction to APL, from nothing: `START`, then `LESSON 2` to `LESSON 9` |
| LIFE | both | Conway's Life on a torus: `GLIDER`, then `RUN 4` |
| LIFE | (C) | Conway's Life on a torus, as APL80 types it: `RUN 4`, then `GLIDER` to start again |
| RACE | both, and (C) | A horse race, written to be read; (C)'s is typed in APL80's characters |
| EDIT | both | A workspace to practice the del editor on; its `FACT` is wrong by one on purpose |
| BIRDS | a version for each | Combinators, after Smullyan's birds. In (A) and (C), the ones APL\360 can write; in (B), every one in the list, by execute |
| TTTML | (B) | A machine that learns tic-tac-toe by playing itself, then plays you |
| (all of the above) | (D) | A copy of each that runs in (B), listed and loaded in (D) alone |

## What works

| Area | |
|---|---|
| Language | Every APL\360 primitive and operator on arrays of any rank; bracket indexing and indexed assignment; characters; mixed output; quad and quote-quad input and output, where a system command typed in reply runs and the question is asked again, and an error in the reply is reported and asked again |
| (B) additions | Execute and format; the quad system variables (`IO`, `CT`, `PP`, `PW`, `RL`, `LX` and the rest), which can be made local; the quad system functions (`CR`, `FX`, `EX`, `NL`, `NC`, `CC`) |
| Functions | The del editor and definition mode, locals (functions as well as variables), labels and branching, recursion, locking with del-tilde |
| Errors | The APL\360 error display with its caret; a failing function suspends, `)SI` shows where, and a branch takes it up again; Ctrl-C (ATTN) stops a run |
| Workspaces | `)SAVE`, `)LOAD`, `)COPY`, `)PCOPY`, `)DROP`, `)LIB` over numbered libraries, library 2 and up configured from outside; a saved workspace is plain APL you could have typed |
| Session | The six-space prompt, a printed transcript, output shown as it is printed, batch runs of a script, `)OFF`; `)HELP`, `)DIALECT` and `)LIBS`, sw-apl's own |
| Input | The 2741 keyboard and overstrikes in `aplterm` and the browser; Espanso and Emacs keymaps |
| Browser | The session compiled to WebAssembly: both modes, library 1 in the page, library 0 in the browser's storage, library 2 fetched; installable, and working offline once loaded |
| Literate | An Emacs mode and an Org Babel language for sw-apl; BIRDS and TTTML as literate programs whose code tangles to the shipped workspaces |

`docs/parity.md` is the row-by-row picture for each mode, and
[docs/emulation-policy.md](docs/emulation-policy.md) says what sw-apl
does where the machine, not the language, decided: the clock, the
terminals, the workspace size.

## Documentation

This README is plain ASCII, so it reads the same everywhere; the
documents show real APL glyphs.

Using sw-apl:

- [Language reference](docs/language.md) -- the shared core, what (B)
  adds, what (A) has that (B) has not, and exactly which Unicode is
  accepted
- [Session](docs/session.md) -- the prompt, error display, system
  commands, libraries, the DESCRIBE convention
- [System commands reference](docs/commands-reference.md) -- every
  command, what it replies and refuses, and which mode has it
- [Using the del editor](docs/del-editor-guide.md) -- writing and
  changing a function, line by line
- [Workspaces](docs/workspaces.md) -- what one holds, the libraries
  and their file names, saving and loading, locking
- [Entering glyphs](docs/glyph-entry.md) -- keymaps, OS layouts, and
  every 2741 overstrike
- [The 2741 and the service](docs/terminal.md) -- the keyboard, the
  protocol, and what a session is
- [Literate APL](docs/literate.md) -- an Emacs mode and an Org Babel
  language, so an Org document runs its APL as it is read

The modes and the workspaces:

- [The (B) '75 mode](docs/mode-b.md) -- what (B) is modeled on, its
  sources, and every way it differs from (A)
- [The (C) '80 mode](docs/mode-c.md) -- APL80 on the TRS-80: how it differs,
  which workspaces port, and the naming of workspaces for four modes
- [Emulation policy](docs/emulation-policy.md) -- the clock, the
  terminals, the workspace size: what each mode answers, and why
- [APL timeline](docs/apl-timeline.md) -- the APLs sw-apl models,
  and the ones around them
- [Learning tic-tac-toe in 64 KB](docs/learn-tic-tac-toe-strategy.md)
  -- how TTTML learns, and why it fits a 5110
- [BIRDS](docs/birds.md) and the [combinators
  reference](docs/combinators.md)
- [I-beam reference](docs/i-beam-reference.md) and [index origin
  considerations](docs/index-origin-considerations.md)

The project:

- [Parity checklist](docs/parity.md) -- the definition of done, a
  column for each mode
- [Master plan](docs/plan.md) -- phases, decisions, what comes next
- [Glyph table](docs/glyphs.txt), [Testing](docs/testing.md),
  [Architecture](docs/architecture.md), [Design decisions](docs/design.md),
  [Requirements](docs/prd.md)

## Building and testing

Each directory under `components/` is its own cargo workspace; they
share one `target/` at the repository root.

```bash
just test            # cargo test in every workspace
just clippy          # clippy, warnings as errors
just fmt-check
just gates           # markdown and code-shape checks
scripts/reg.sh run   # transcript regressions (reg-rs), one per sample
just publish         # the browser build into pages/, with the facts
                     # of the build the page's footer shows
just check-pages     # the browser build, checked in Chrome
just test-emacs      # the Emacs mode and Org Babel language (ERT)
just literate        # run, tangle and export the literate documents
just check-literate  # they agree with their workspaces and pages
```

`just precommit` runs the lot in order. Commit `pages/` as built:
the published demo is the committed folder.

## Repository layout

```
components/   one cargo workspace per component: the interpreter,
              the CLI, the service (web), the 2741 (term), the
              parts only one mode has (a70, b75), and e95, the
              APL2 interpreter and sw-apl2
data/         the glyph tables and the )HELP pages
docs/         reference, plan, requirements, architecture;
              literate/, the literate documents; emacs/, the Emacs
              input method, mode and Org Babel language
pages/        the timeline the site opens on; the browser demo: a page, a worker, and the session
              compiled to WebAssembly; literate/, the documents as
              web pages
samples/      conformance corpus: glyph-form APL programs
ws/lib1/      the workspaces sw-apl ships
scripts/      change log, sample runner, reg-rs wrappers, gates
images/       logo, and redistributed material
```

## Links

- Blog: [Software Wrighter Lab](https://software-wrighter-lab.github.io/)
- Discord: [Join the community](https://discord.com/invite/Ctzk5uHggZ)
- YouTube: [Software Wrighter](https://www.youtube.com/@SoftwareWrighter)

## Copyright

Copyright (c) 2026 Michael A Wright. See [COPYRIGHT](COPYRIGHT).

## License

MIT License. See [LICENSE](LICENSE). sw-apl's own code, documentation
and workspaces are all under it.

One directory is not, and deliberately so. `images/redistributed/`
holds material sw-apl did not write and redistributes under the terms
it came with, one directory per work, each with its own `LICENSE` and
an `ATTRIBUTION.md` naming the author and saying whether the file was
changed. One is the IBM 2741 APL keyboard layout
([images/redistributed/apl-keyboard](images/redistributed/apl-keyboard)),
by the Wikimedia Commons user Rursus, under CC BY-SA 3.0 -- a
share-alike license, so any modified version of it stays under CC
BY-SA and lives in that same directory rather than becoming MIT by
moving. A build or a page that ships the picture ships its license
with it. `scripts/check-provenance.sh` is the gate: borrowed material
cannot be committed there without the terms it travels under.

The other is the APL385 Unicode font the browser demo draws its
glyphs in, so they look the same on every machine
([images/redistributed/apl385-font](images/redistributed/apl385-font)),
by Adrian Smith, who placed it in the public domain.
