# sw-apl Master Plan

This is the single source of planning truth for sw-apl. Every
instruction from the project owner lands here first; agentrail
sagas and steps are derived from the phases below, never invented
ad hoc. When direction changes, edit this file, then re-plan the
saga (`agentrail plan --update`, `agentrail insert`).

Companion docs: `parity.md` (the definition of done: every
APL\360 feature with its status), `prd.md` (what and why), `language.md` (the APL
subset), `session.md` (terminal look and feel, system commands),
`architecture.md` (crate layout), `design.md` (decisions),
`testing.md` (TDD + reg-rs), `glyph-entry.md` (typing glyphs).

## Goal

A clean-room, from-scratch implementation in Rust of IBM APL as it
looked on the machines the owner used it on, in **modes**: the '70
mode is pure APL\360 on an IBM 2741, and the '75 mode is the APL of
the IBM 5100, 5110 and 5120 (owner direction 2026-09-21; Phase 9). What
follows describes the '70 mode, which is the whole of the
implementation until Phase 9 adds the second.

The '70 mode is pure IBM APL\360: its primitives, its session
conventions, its I-beam system functions, and its `)ORIGIN`,
`)DIGITS`, `)WIDTH` settings commands. Quad and quote-quad are the
I/O forms; there are no quad-named system variables or functions
(those came with APLSV, and reach sw-apl in the '75 mode). Traditional glyphs are the only surface
syntax: Unicode input, no Latin keyword aliases, no name-to-glyph
translation layer.

Two delivery surfaces, in order:

1. `sw-apl`, a CLI interpreter for macOS and Linux (this plan).
2. A Yew/WASM interactive live demo in the browser (later phase,
   same interpreter crates compiled to wasm32).

## Non-goals (for now)

- Not APL2 and not Dyalog in the flat modes (A) to (D) and (U); (E)
  '85 is APL2 by the owner's direction of 2026-11-27, below. In the
  flat modes: no nested arrays, no each operator, no
  enclose/disclose/pick, no dfns, no union/intersection, no dyadic
  tilde ("without"), no diamond statement separator.
- Not a port of `sw-cor24-apl` (C) or of GNU APL. Those are
  references for behavior and for the conformance corpus only.
- In the '70 mode, not the 5100's APL: no quad system variables or
  functions (quad-IO, quad-CT, quad-EX, quad-NL, ...), no execute,
  no format. Their APL\360 counterparts are I-beams, `)ORIGIN`,
  `)DIGITS`, `)WIDTH`, `)ERASE`, `)FNS`, `)VARS`. The '75 mode has
  them, as the IBM 5100 family did, and the '70 mode does not change
  to make room for it.
- Shared variables, even in the '75 mode: they are APLSV's own
  subject, but they exist to talk to other processes and devices,
  and sw-apl has one user and no hardware. Revisit only if asked.
- No embedded targets, no shared variables for hardware I/O.
- No file system primitives beyond workspace save/load.

## Guiding constraints

- Rust edition 2024, one cargo workspace per `components/<name>/`,
  shared `target/` via `.cargo/config.toml`.
- `sw-checklist` metrics are design gates, not afterthoughts:
  design new code to <= 25 LOC per function, <= 4 functions per
  module, <= 4 modules per crate.
- TDD (red, green, refactor) on every step. Unit tests live next
  to the crate; end-to-end transcripts are `reg-rs` regression
  tests driven by the `samples/` corpus.
- `README.md` and every other top-level `.md` (CLAUDE.md,
  CHANGES.md, samples/README.md) are ASCII-only so GitHub renders
  them predictably; `sw-markdown-checker` gates them. `docs/*.md`
  may contain APL glyphs (UTF-8); README links to those docs
  rather than showing glyphs itself. `docs/glyphs.txt` stays the
  machine-readable source for the lexer's glyph table.
- Floating point is first-class: numbers are one semantic type
  with an integer fast path and tolerant comparison using the
  fixed APL\360 fuzz (1E-13 relative).

## Phases

Each phase becomes one agentrail saga. Step slugs are stable
identifiers; prompts are written when the saga is planned.

### Phase 0: bootstrap (saga `bootstrap`)

1. `repo-scaffold` -- COPYRIGHT, LICENSE, .gitignore,
   .gitattributes, .cargo/config.toml, justfile, scripts,
   `/mw-cp` command, CLAUDE.md project notes, README skeleton,
   samples corpus copied from sw-cor24-apl (APL\360-scope only).
2. `planning-docs` -- this plan plus prd, architecture, design,
   language, session, glyphs, testing, glyph-entry, saga docs.
3. `cli-skeleton` -- `components/cli` workspace with the `sw-apl`
   binary: `--help`, `--version`, `-f FILE`, stdin batch mode, a
   REPL loop with the six-space indent prompt that reports
   "not implemented" for every line; reg-rs harness scripts and
   the first baseline; README build instructions verified.

### Phase 1: MVP REPL, then foundations (saga `core-mvp`)

The first two steps are a deliberately thin vertical slice so the
owner can evaluate simple APL at the six-space prompt (with the
Espanso or Emacs keymaps) as early as possible. The later steps
widen each layer to the full APL\360 set.

1. `mvp-scalar-arithmetic` -- create `components/value`
   (`apl-value`: Array, Number Int/Float, Char, errors),
   `components/lex` (`apl-lex`: numbers with high minus, strands,
   names, the glyphs plus minus times divide upstile downstile
   stile star left-arrow lamp, parentheses), `components/parse`
   (`apl-parse`: right-to-left, monadic/dyadic, strands,
   assignment, parentheses), `components/eval` (`apl-eval`:
   scalar extension, variables), `components/display`
   (`apl-display`: integers, floats to quad-PP, high minus,
   vectors) and wire `sw-apl` to them. `2+2`, `1 2 3 times 4`,
   `A left-arrow 5`, `A divide 2` work at the prompt; errors print
   in APL\360 form with the caret. reg-rs baselines for
   `samples/01` to `03`.
2. `mvp-iota-rho-reduce` -- iota, rho (shape and reshape), ravel
   and catenate, reduce over the last axis, matrix display with
   aligned columns, the index origin. `plus reduce iota 10` and
   `2 3 rho iota 6` work. reg-rs baselines for `samples/04` to
   `06`. This is the MVP: the owner can play.
3. `value-model-complete` -- tolerant equality (fixed fuzz),
   promotion and demotion rules, empty arrays, rank > 2, full
   error enum.
4. `display-complete` -- exponential form, `)WIDTH` wrapping with
   six-space continuation, character arrays, empty output, mixed
   int/float columns.
5. `lexer-complete` -- every glyph in `glyphs.txt`, quoted
   strings with doubled quotes, delta letters, system
   command lines, del sentinel, CHARACTER ERROR for lookalikes.
6. `parser-complete` -- operators reduce/scan/inner/outer with
   axis brackets, bracket indexing, indexed assignment, branch,
   quad and quote-quad on both sides of assignment, first-axis
   glyphs, mixed output (`'TEXT';X` semicolon lists, the APL\360
   feature that stands in for the later format primitive).
7. `scalar-functions-complete` -- every monadic and dyadic scalar
   primitive with rank and length checking, boolean results,
   residue and floor with tolerance, circular, factorial and
   binomial, roll.

### Phase 2: mixed functions and operators (saga `core-mixed`)

1. `ravel-catenate-laminate` (axis forms; iota and rho land in
   Phase 1).
2. `take-drop-reverse-rotate-transpose` (monadic and dyadic
   transpose, first-axis variants).
3. `compress-expand-membership-indexof`.
4. `grade-encode-decode-deal-roll` (workspace random link, which
   starts from the APL\360 initial value 16807 in a clear
   workspace, so transcripts that use `?` are reproducible).
5. `reduce-scan` first-axis forms, axis brackets, scan, identity
   elements for empty reductions.
6. `inner-outer-product`.
7. `indexing-and-indexed-assignment` honoring the index origin.
8. `axis-operator` for the structural functions that take one.

### Phase 3: functions, control, and the session (saga `core-session`)

1. `user-functions` -- del header forms (niladic, monadic,
   dyadic, with or without result), locals, dynamic scoping,
   recursion, the state indicator.
2. `branch-and-labels` -- right arrow forms, labels as local
   constants, exit and empty branch.
3. `del-editor` -- definition mode prompt `[n]`, display,
   insert, replace, delete, fractional line insertion, header
   edit, lock (del-tilde).
4. `error-display` -- APL\360 error text, statement echo, caret
   line, function name and line prefix inside functions, state
   indicator accumulation and clearing with right arrow.
5. `quad-io` -- quad and quote-quad input and output, including
   quad input inside defined functions.
6. `i-beams` -- the I-beam system functions: 20 time of day, 21
   CPU time, 22 workspace available, 23 terminals connected, 24
   sign-on time, 25 date, 26 current line, 27 state indicator
   lines (all in sixtieths of a second where APL\360 used them);
   `)ORIGIN`, `)DIGITS`, `)WIDTH` with the `WAS n` reply.
7. `reg-normalization` -- use reg-rs as it is meant to be used:
   a preprocess filter so a baseline can hold output that varies
   between runs, rather than samples contorted into determinism.
   (Owner direction 2026-09-17.)
8. `terminal-feel` -- six-space indent prompt, printer-style
   scrollback, interrupt handling, line editing with Unicode
   input, history file.
9. `script-files` -- an executable `.apl` file: skip a leading
   `#!` line so a shebang script runs without a CHARACTER ERROR,
   and document running a workspace file from the shell.
   (Owner direction 2026-09-17.)
10. `cli-tests-to-reg` -- reg-rs is for CLI regression testing in
    general, not only for transcripts that vary. Move what
    `cli_tests.rs` checks by spawning the binary into reg-rs
    tests; Rust tests keep the unit, function and integration
    testing of the libraries. (Owner direction 2026-09-17.)

### Phase 4: workspaces (saga `workspaces`)

1. `ws-model` -- the workspace as a value: symbol table, saved
   settings, state indicator, DESCRIBE convention.
2. `ws-file-format` -- plain-text UTF-8 workspace file that is
   both human readable and re-executable.
3. `system-commands-ws` -- )CLEAR )WSID )SAVE )LOAD )DROP )LIB
   )COPY )PCOPY )CONTINUE )OFF. Library 0 is `work/`, which is not
   tracked; the first `)SAVE` creates it rather than failing.
   `)LOAD` runs the file, so it takes the saved origin; `)COPY`
   must take the definitions and leave the settings, or it
   changes the origin under code already written. See
   `index-origin-considerations.md`. `)LOAD` prints the SAVED
   line and nothing else: no DESCRIBE hint, no latent
   expression, strict parity. (Owner direction 2026-09-17.)
4. `workspace-quota` -- a workspace is a bounded space, not the
   whole of the process's memory. Give it a size, with a sensible
   default and a way to change it, so that `⌶22` reports
   something true and `WS FULL` can be raised: on assignment, on
   a definition, and on a `)LOAD` or `)COPY` of a workspace too
   big to fit. The figure is an account of what the workspace
   holds, not of Rust allocations, so it must be stable across
   runs and machines. The quota belongs to the session, not the
   workspace: like the console and the clock it is not saved, so
   a workspace saved under a large quota may not load under a
   small one -- which is what happened on a real APL\360.
   (Owner direction 2026-09-17.)
5. `system-commands-inquiry` -- )FNS )VARS )GRPS )GRP )GROUP
   )ERASE )SI )SIV )ORIGIN )DIGITS )WIDTH )SYMBOLS.
6. `library-workspaces` -- numbered public libraries (`)LOAD 1
   CLASS` style) mapped to directories; ship starter workspaces
   in `ws/lib1/`, each carrying a DESCRIBE function. Tracked
   workspaces are ones we wrote: give each a provenance line and
   gate on it, so material from elsewhere cannot be committed by
   mistake. (Owner direction 2026-09-17.) Give the library root a
   command-line option too: a sample that runs `)SAVE` or `)LIB`
   writes into, and reads, the user's own library 0, so a reg-rs
   baseline changes the moment the user saves a workspace of their
   own. Sample 61 lost its `)LIB` line for exactly that reason.
7. `locked-workspace-file` -- a workspace holding a locked
   function is not written as plain text: `)SAVE` obscures it
   (rot-13 to begin with) and `)LOAD` reads both forms. A text
   workspace shows what the del editor refuses to, which is the
   one place sw-apl's lock is weaker than APL\360's binary
   workspaces. Obscuring is not encryption and the docs must not
   claim it is. (Owner direction 2026-09-17, deferred.)
8. `command-error-messages` -- a command that names a workspace
   which is not there answers INCORRECT COMMAND, which is wrong:
   the manual keeps that for a command given an argument it does
   not take, and has `WS NOT FOUND` for a name that is not there,
   `OBJECT NOT FOUND` for an object a `)COPY` cannot find, and
   `IMPROPER LIBRARY REFERENCE` for a library number that is not
   one. Work through the trouble-report table in the APL\360
   User's Manual (Aug 1968) and give each command the reply it
   should give, `)DROP` included. (Owner report 2026-09-18:
   `)LOAD RACE` and `)LOAD 1 RAXE` both said INCORRECT COMMAND.)

### Phase 5: numerics (saga `numerics`)

1. `domino` -- matrix inverse and least-squares divide.
2. `numeric-edge-cases` -- overflow, tolerance, large iota,
   exponent notation round trips, `)DIGITS` extremes.
3. `ibeam-reference` -- `docs/i-beam-reference.md`: what each
   I-beam reports, in what units, what it does on a machine with
   no such thing to report, and what a left argument does. The
   eight-row table in `language.md` says what they are and not
   how to use them, and the units (sixtieths of a second, MMDDYY)
   are the sort of thing a reader needs spelled out with worked
   examples. (Owner request 2026-09-18.)

### Phase 6: the system commands, said properly (saga `commands`)

Raised by the owner 2026-09-18, on finding no reference for the
system commands and no mention anywhere of `)MSG`, `)OPR` and
`)PORTS`. Checking that turned up two parity gaps behind the
documentation one.

1. `commands-reference` -- `docs/commands-reference.md`: every
   system command APL\360 had, what it does, what it replies, what
   it refuses and with which trouble report. Including the ones
   sw-apl does not implement and will not: `)NUMBER`, `)OFF HOLD`,
   `)CONTINUE HOLD`, `)MSG`, `)MSGN`, `)OPR`, `)OPRN`, `)PORTS` are
   the multi-user surface of a shared machine with accounts, ports
   and an operator, and saying so per command is the deliverable.
   `session.md` keeps its tables and links here; `parity.md` keeps
   the status.
2. `command-abbreviation` -- the manual: "Where the first word of a
   command form is more than four characters long, only the first
   four are significant. The others are included only for mnemonic
   reasons, and may be dropped or replaced, as desired. For
   example, )CLEAR, )CLEA, )CLEAVER, etc., are all equivalent."
   sw-apl requires the exact spelling, so `)CLEA` and `)ORIG 0`
   answer INCORRECT COMMAND. Add the rule, and a parity row, which
   it has never had.
3. `copy-replies` -- `)COPY` and `)PCOPY` print nothing. The
   manual gives both "SAVED, followed by the time of day and the
   date that the source workspace was last stored", and `)PCOPY`
   also "NOT COPIED:, followed by the names of objects not
   copied". A protected copy that quietly skipped the name you
   asked for cannot be told from one that worked. (Found while
   writing the reference, 2026-09-18.)
4. `save-lock-syntax` -- `)SAVE NAME:PASSWORD` stores a workspace
   literally called `NAME:PASSWORD`, because the `[LOCK]` and
   `[KEY]` password forms are not parsed and the colon is taken as
   part of the name. Locks are the multi-user surface again and are
   not wanted; a colon in a workspace name should be refused rather
   than silently making a strangely named workspace. Decide the
   reply against the manual's table and record it.

### Phase 7: the last parity rows (saga `parity`)

Owner direction 2026-09-18: clear the checklist before starting a
new component. Two of the remaining rows are real and two are
restrictions to be written down rather than closed.

1. `valence-syntax-error` -- a glyph used in a valence it does not
   have answers NOT IMPLEMENTED (`1~0`, `1⍋2`), and so does a
   reduction or product by a glyph with no dyadic scalar form, and
   an axis form belonging to APL2. In APL\360 there is no such
   function, so the sentence does not parse: all of them are SYNTAX
   ERROR. Removing `ErrorKind::NotImplemented` altogether is what
   takes the "must reach zero" row to zero.
2. `open-definition-guard` -- NOT WITH OPEN DEFINITION, the
   manual's report 6. `)COPY`, `)PCOPY`, `)SAVE` and `)CONTINUE`
   carry it; `)LOAD` does not, which is worth understanding before
   implementing rather than after.
4. `open-output-line` -- `⍞←` leaves the output line open, and it
   survives inside a function but not across a statement in
   immediate execution, because `Reply` carries complete lines and
   an unterminated one cannot cross that boundary. Worth fixing
   before the web demo rather than after, since the demo is a third
   caller of the same API. (Found sorting the rows, 2026-09-18.)
3. `documented-restrictions` -- a saved workspace does not keep a
   suspended function, and WS LOCKED and NOT SAVED, WS QUOTA USED
   UP cannot arise here. These are not work to be done; they are
   what this implementation is. Give `parity.md` a Restrictions
   section that says so, and stop carrying them as todo.

### Phase 8: the 2741 and a local service (saga `terminal`)

Owner direction 2026-09-19, Linux prototype: first build and test an
isolated Rust CLI terminal and TCP server in `experimental/terminal2741`.
The `aplterm` client translates physical keyboard input and composes
overstrikes into Unicode before sending complete lines. Keep the existing
interpreter and CLI unchanged. Publish the tested prototype on a feature
branch before integrating the broader server and browser work below.

Linux validation follow-up: make the legacy bare-shebang regression portable
and correct the quoted heredoc delimiters in the obscured-load and workspace-file
regression commands. These three existing fixtures fail on Linux independently
of the prototype; their baselines remain unchanged in this slice.

Owner direction 2026-09-20: the keyboard is the 2741's, and the
picture of it comes with a license.

The owner types on a keyboard relabeled as a 2741's, so the map is
not a convenience to be chosen -- it is a physical fact to be matched.
Two keys are wrong today: the semicolon key sends `]` and shifted it
sends `)`. ATTN is Escape, which is the same byte as Ctrl-[, and
Ctrl-] is the 2741's backspace, which is the key a glyph is struck
with. The last two are already what sw-apl does, in the terms the
manual uses for them.

The authority is the IBM 2741 APL keyboard itself, and the article
about it carries no key table -- the layout is only in the picture.
So the picture is the source: the keymap is read out of it rather
than remembered, and the two are kept together where a reader can
check one against the other.

That picture is `File:APL-keybd2.svg` by Wikimedia Commons user
Rursus, under CC BY-SA 3.0. The owner wants it redistributed with
sw-apl, which the license allows on its terms: credit the author,
link the license, say whether it was changed, and pass the same
license on. It goes in `images/redistributed/apl-keyboard/` with the
license text beside it, kept apart from sw-apl's own MIT material so
that what is ours and what is borrowed is never in doubt -- the same
distinction `ws/` and `work/` already make.

Owner direction 2026-09-20, second: the browser offers the keyboard
as an aid to typing.

The picture is not only reference material -- a reader who has not
relabeled their keycaps cannot type APL at all, and the page should
show them the board. It is offered rather than imposed: shown on
request, pinnable to the top or the bottom of the window, and
resizable, because a keyboard that cannot be got out of the way is
worse than none. This is the keyless path the sw-tos lesson asks for,
arriving before the clickable board rather than with it: seeing which
key carries a glyph is most of the help, and clicking it is the rest.

Owner direction 2026-09-20, fourth, from using the demo: the browser
page does no key translation and shows no keyboard, and `)LIB 1`
answers nothing.

Both are known gaps and both are already steps, but the owner met
them in that order, so they come in that order. The page takes raw
Unicode: `apl-keyboard` is compiled into `aplterm` and not into the
page, so the 2741 layout, the overstrikes and the `:` key exist in
one client and not the other. That is the browser half of
`terminal-2741`, and it is what the crate was kept free of I/O for.

And the shipped workspaces should be *preloaded into local storage*,
not baked in read-only as `browser-workspaces` first said. The owner
asked for the three of them to be there on arrival, which makes
library 1 and library 0 the same kind of thing in a browser -- one
store, seeded -- and means a reader can `)LOAD 1 LIFE`, change it,
and `)SAVE` it without the two halves behaving differently.

Order: these two before the attention key, which nobody is waiting
on.

Owner direction 2026-09-20, third: the keyboard picture is also how
you type, without a keyboard at all.

The board becomes the input method for a reader with a touch screen
and no APL keycaps. Caps Lock is the mode, as it was the mode on the
2741 itself: click it and the shifted glyphs light up while the
unshifted ones dim; click a key and its lit glyph is typed; click
Caps Lock again and the letters light instead. The owner's worked
example is `)WSID` -- Caps Lock, `)`, Caps Lock, W, S, I, D, and the
big return key -- typed without touching a keyboard.

This is what the picture being an SVG buys, and it is also where
share-alike starts to bite. The file is all outline paths: no text
elements, no identified keys, nothing to attach a click to. Two ways
out, and they are not equal. Overlaying hit-boxes computed from the
key grid leaves the file untouched and the license simple. Giving the
paths identifiers is a change to the work, which CC BY-SA allows and
which then obliges us to say what we changed and to pass the same
license on. Prefer the overlay, and if the grid turns out not to be
regular enough for it, take the modification deliberately and record
it -- not by accident.

Owner direction 2026-09-19, fourth: a public demo, an attention key,
and what a workspace library means with no filesystem under it.

**`./pages`, tried locally first.** A static bundle in `pages/`, run
from a plain file server before GitHub Pages is configured at all.
Pages is static, so there is no service to dial: the demo runs the
interpreter in the browser after all. What makes that possible now is
that the blocking read has a place to block. `apl-serve` runs in a Web
Worker; `Link` is implemented a third time over a `SharedArrayBuffer`
with `Atomics.wait`, so `recv` parks the worker until the page posts a
line. `Console::read` stays synchronous and `Session` is not touched --
the worker blocks exactly as the service's connection thread blocks.
The terminal above it is the same terminal: three transports, one
client, one overstrike table.

Cross-origin isolation is the price. `SharedArrayBuffer` needs COOP
and COEP headers, which GitHub Pages will not set, so the bundle
carries `coi-serviceworker` to install them -- at the cost of one
reload on first visit, and of failing where service workers are
refused. Trying it locally first is what tells us whether that is
acceptable before any of it is published.

**ATTN is Escape.** Owner direction: Escape -- which *is* Ctrl-[, the
same byte, exactly as Ctrl-H is backspace -- stands in for the 2741's
ATTN key in both clients. Escape already quotes the next key in
`aplterm`, and the two do not collide, because they are never both
possible: while a line is being typed the terminal is reading keys and
Escape quotes; while the service is working the terminal is waiting
for a frame and Escape is ATTN. The mode decides, and nothing is
rebound. In the browser Escape is free, and `Ctrl-[` arrives
distinguishably besides.

Two things have to change under it. The protocol gains a message the
terminal may send unprompted, which a typed line can never be mistaken
for; and a connection gains a reader that is listening while the
session thread is inside `eval`, which is the channel-fed read the
service was always described as having. The third is below
`apl-serve` and so is asked for explicitly here: `apl-call` keeps the
interrupt flag as one process-global `static STOP`, set by the CLI's
signal handler. A server holding sixteen sessions would interrupt all
of them, so the flag becomes per-session state that the CLI's handler
sets for its own session like any other client.

**Libraries without a filesystem.** `)LIB 1` and `)LOAD 1 NAME` work
in the browser: `ws/lib1/` is baked into the bundle and read-only,
which is what it already is in spirit. `)SAVE` writes library 0 into
the browser's local storage rather than being refused -- a saved
workspace is small UTF-8 text, so there is nothing about it that needs
a file. That wants a seam under `apl-session` saying where workspaces
live and how they are listed, read and written, with the native
implementation being the filesystem it is today: the CLI's behavior,
and reg-rs, must not move.

Order: prove the worker and the blocking read with the plain page
first, since it is the only part nobody has done before; then the
attention key, which is testable with `aplterm` and `nc` alone; then
the libraries; then the 2741 in the browser and the keyboard, which
are presentation on top of all three.

Owner direction 2026-09-19, promotion: the prototype is the
implementation. `experimental/terminal2741` moves into the component
layout under the ordinary gates -- `components/web` for the protocol,
the service and the two listeners, `components/term` for the keyboard,
the paper and `aplterm` -- and `experimental/` goes away. The JSON
frame the prototype settled on stays the protocol: it is `Reply` on
the wire, a browser parses it without help, and a client already
speaks it.

Owner question 2026-09-19, answered: the browser terminal can be Yew
and WASM, and should be. The blocking read is what made an in-browser
interpreter impossible, and it now lives in the service; what is left
in the browser is a terminal. `apl-keyboard` is the whole overstrike
state machine and depends on nothing but `apl-strike` and a keymap, so
it compiles to `wasm32-unknown-unknown` as it stands and the browser
reuses it rather than repeating it in JavaScript. What the browser
replaces is `apl-paper` and `apl-typing`, the crossterm halves: DOM
rendering, and `keydown` instead of terminal events. It can key the
2741 layout off the physical key, which a terminal cannot -- a
terminal receives characters and so cannot tell Caps Lock from Shift.
The costs are a wasm toolchain in `just demo`, the chords a browser
reserves, and IME and touch keyboards, which is why the keyless path
stays. That is step 3, not step 2; the plain HTML page the service
ships is the fallback with no build step, and the thing that proves
the protocol.

Owner direction 2026-09-19, replacing the in-browser interpreter
that was planned here. The browser runs a 2741 terminal; the
interpreter runs in a local server it talks to.

This is the 1968 architecture. A 2741 talking to a time-sharing
service is what APL\360 *was*, and the self-contained browser
interpreter was the anachronism. It also dissolves the hard part:
`Console::read` is synchronous, and a browser cannot stop and wait
for a keystroke in the middle of a statement, which would have cost
us `⎕`, `⍞` and every line of the del editor. On a server the
blocking read happens where blocking is free. The filesystem seam
disappears with it -- the server has a real one, so `)SAVE`, `)LOAD`
and `ws/lib1/` simply work.

Hosting: local only. `just demo` starts the server and opens the
terminal; the README carries a recording for readers who will not
clone. No always-on service, no accounts, no ops.

Owner direction 2026-09-19, second: base, backspace, overstrike is
how an APL glyph is typed. A 2741 formed `⍟` from `○`, backspace,
`*`, and the owner's keyboard carries only the foundational glyphs
on its caps, as a 2741's did. So this is the input method, not a
curiosity, and it lands in the CLI first where it will be used
daily.

The front end composes, both hosts, one state machine. A 2741 sent
the three characters and let the mainframe compose them, and sw-apl
does not, for a reason that settles it: the CLI has no server, so
composition has to happen in the front end there regardless. Doing
it front-end in both means one mechanism and one table fed two
ways, rather than two composition points that can disagree. The
wire protocol then carries ordinary lines, which is what
`Session::respond` wants.

The backspace key cannot be the key, because a line editor needs it
for delete. It is a separate keystroke, and `Ctrl-H` cannot be that
either: `Ctrl-H` *is* `0x08`, byte-identical to backspace, and
rustyline already binds it. `Ctrl-]` (0x1D) is free in rustyline,
is not a terminal signal (SIGQUIT is `Ctrl-\`), and is claimed by
no browser shortcut known; `Ctrl-^` (0x1E) is the fallback. The
owner's keyboard sends it from a repurposed, relabeled keypad key.

Two lessons from `sw-embed/web-sw-tos`, whose frontend assists with
keystrokes rather than forwarding them: name the key in one
constant so the help text cannot drift from the binding, and keep a
path that needs no keyboard at all, because a key can still be lost
to a platform nobody tested.

1. `overstrike-input` -- base, backspace, overstrike as a way of
   typing, and the overstrike table in `data/glyphs.toml` where
   both hosts read it.
Owner direction 2026-09-19, third: both clients talk to the same
service over a socket, so the server can run on one machine and the
terminal on another. The CLI is a client too -- `sw-apl --connect
host:port` -- and not only the browser. That is the 2741 dialling
in, and it makes the server testable without a browser at all.

One protocol, two transports: a TCP port for CLI clients, and an
HTTP/WebSocket port for browsers, which cannot open a raw socket.
Framing is plain UTF-8 lines, so `nc host port` is an emergency
client and a debugging window -- though a bare `nc` gets no
overstrike composition, because that belongs to the front end.

Not telnet: no IAC, no option negotiation.

`sw-apl` with no `--connect` holds its session in process exactly as
it does today. The reg-rs suite is the check.

The listener binds to localhost unless told otherwise. A service
holding `)SAVE` and `)LOAD` is a file-writing primitive for whoever
can reach it, and APL\360's own answer to that -- sign-on numbers
and passwords -- is out of scope here. Safe default, explicit flag
to open it to the LAN, and the docs saying which.

2. `terminal-server` -- `sw-apl-server` and the CLI client: one
   session per connection, a line protocol over TCP and WebSocket,
   and a blocking read that works because the server may block.
3. `wasm-session` -- the interpreter in a Web Worker, `Link` over a
   `SharedArrayBuffer` with `Atomics.wait`, and `pages/` built and
   served locally. The plain page is the client; `)SAVE` and `)LOAD`
   report that there is nowhere to write yet.
4. `attn-interrupt` -- Escape as ATTN: a per-session interrupt flag,
   an unprompted message in the protocol, a connection that listens
   while the session works, and the key in `aplterm` and in the page.
5. `browser-workspaces` -- a seam under `apl-session` for where
   workspaces live; the filesystem underneath it natively, library 1
   baked into the bundle and library 0 in local storage in the
   browser. `)LIB 1`, `)LOAD 1 NAME`, `)SAVE`.
6. `terminal-2741` -- the browser terminal: the printing-terminal
   feel, the carriage, ATTN as interrupt, and the overstrike
   sequence sent rather than composed -- the table it needs is
   already in `data/glyphs.toml` by then, which is the reason to
   compile the terminal from Rust rather than write it in
   JavaScript with a second copy.
8. `del-tilde-opens` -- `⍫` opens a locked definition as well as
   closing one: "used instead of ∇ to open or close a function
   definition". sw-apl takes it only to close, so `⍫R←SECRET` is a
   SYNTAX ERROR. (Found writing the overstrike sample, 2026-09-19.)
7. `glyph-keyboard` -- the IBM 2741 APL layout, a clickable board,
   and the expansions already in `docs/espanso/` and
   `docs/emacs/`; a first screen worth arriving at.

## Phase 9 (owner direction 2026-09-21): modes, '70 and '75

The owner, after BIRDS: sw-apl gains modes. The header already shows
the current one as a tab, `Ⓐ '70`, built as a row holding one tab so
another could be added; the second is `Ⓑ '75`, modeled on the IBM 5100. This reverses
the non-goal that kept APLSV's additions out, for that mode only.

Names (owner, 2026-09-21), used interchangeably in conversation: (A)
'70 is APL\360 is the IBM 2741; (B) '75 is the IBM 5100, 5110 and
5120. (A) is named '70 for the APL\360 the owner used in 1972 -- the
December 1970 APL\360-OS/DOS release, which is also where sw-apl's
domino comes from (owner, 2026-09-21, later); every reference was
changed from the earlier '68, and `--mode 70` replaced `--mode 68`.
Only records that are history keep '68: completed saga steps, the
saga's own plan and step descriptions, and commit subjects in
CHANGES.md. (B) is named '75 for the IBM 5100's release, September 1975
(owner, 2026-09-21, later); every reference was changed from the
earlier '72. Only records that are history keep '72: completed saga
steps, the saga's own plan and step descriptions, and commit
subjects in CHANGES.md. The keyboard matches the hardware. But the names sw-apl shows
are its own (owner, 2026-09-21, later): the app is sw-apl and its
modes are (A) '70 and (B) '75, so as not to borrow IBM's possibly
trademarked names. IBM names appear only as descriptions of what a
mode is modeled on. The tab shows the letter and the year; its
tooltip, which today reads "APL\360 compatible", is reworded to
carry no IBM name. The owner settled the wording (2026-09-21, later):
"APL\360-inspired" for (A) and "IBM 5100-inspired" for (B), in step
014.

Where the modes sit among the APLs, and the dates behind their names,
is in `docs/apl-timeline.md` (owner direction 2026-09-21: four-digit
years there).

What (B) is (owner, 2026-09-21, later): a recreation of the owner's
two APL experiences -- learning APL on a 2741 connected to APL\360,
and using it professionally on the IBM 5100 to 5120. "The goal is an
IBM 5120 on my phone, not a 370 APLSV." APLSV was named only because
it is what the 5100 family's APL derives from. So (B) follows the IBM
5110 APL Reference Manual -- the 5120 ran the 5110's APL -- wherever
it departs from APLSV: no I-beams, no `)ORIGIN`, `)DIGITS` or
`)WIDTH` (`⎕IO`, `⎕PW`, `⎕PP` instead), a clear workspace 64 wide
with 5 digits, a screen editor's `[n⎕]` and `[∆n]`. The findings are
in `docs/mode-b.md`, which replaces the planned `docs/aplsv.md`. The owner has
named other possible modes -- APL\1130, System/370 APLSV, and APL2,
or the runtime repackaged as one binary per flavour -- as future
possibilities; no plan is needed for them yet, and none is made
here.

What a mode is:

- A language. '70 is APL\360 exactly as sw-apl has it; '75 is the
  IBM 5110's APL.
- A pair of libraries. Library 1 differs per mode -- '75 gets its own
  workspaces, and BIRDS there can fly the birds that `NOTHERE` says
  need an execute. Library 0 differs per mode too: a workspace saved
  in '75 is saved in '75's library 0, and `)LIB` in '70 never sees
  it.
- Recorded in what it saves, so a '75 workspace cannot be loaded into
  '70 as though it were one.

How the implementation is arranged, which the owner settled: three
parts, visible in the code and not only in checks.

- **Shared.** What exists today is the shared core, taken as it
  stands. The 5100's APL is very nearly a superset of APL\360, so it
  is most of the code, and it does not move to make room.
- **'70-only.** What (B) dropped is pulled out of the shared core
  into crates of its own, so that it is plainly APL\360's and '75 does
  not carry it. The sources confirm the list: the I-beams, and the
  `)ORIGIN`, `)DIGITS` and `)WIDTH` commands (`docs/mode-b.md`).
- **'75-only.** What (B) adds -- execute, format, the quad system
  variables and functions -- is new code in new crates.

A profile on the workspace, set by the host, decides which of the
mode-only parts are reachable, and it is read at the few places the
two differ -- from data where it can be, as the glyph table's
`[[later]]` entries already are.

Nothing done for '75 may move '70. Every existing sample is a '70
sample and reg-rs is the proof: a '75 step that changes a '70
transcript is wrong, not rebased. A correctness fix to '70 itself --
single-element extension, if the manual says so -- may move one, with
its source as the reason.

Workspaces and modes (owner, 2026-09-21). A workspace runs in the
modes it runs in, and is listed and loaded only there:

- Each workspace says which modes it runs in, on a line of its own
  near the top: `(A)`, `(A)(B)` or `(B)` -- `(A)` for '70, `(B)` for
  '75, with later modes added as they come.
- A workspace that uses something only one mode has must be listed and
  loaded in that mode alone. One using only what both share runs in
  both, and is listed in both.
- Keeping such a workspace once and showing it in both is an
  optimization the reader never sees; a library is still a mode's.
- `)SAVE` should decide the line from what the workspace uses, not
  from the mode it was saved in: a workspace saved in '75 that uses
  nothing '75 added is `(A)(B)`. So the same name can stand for a
  '70-only workspace and a different '75-only one -- BIRDS in each, the
  '75 one flying the birds execute makes possible.
- What must differ in what is written, and what can be shared, is a
  question the sources have now answered for the settings. The file
  format today writes them as `)ORIGIN`, `)DIGITS` and `)WIDTH`
  lines, and (B) has none of those commands, so every workspace ever
  saved would be '70-only by that rule alone, which is plainly wrong.
  Step 005 writes the settings in a form both modes read, as the
  random link already is, in `⍝!` directives, and still reads the old
  lines in (A).

The keyboard (owner, 2026-09-21): the same treatment. '70 has the
2741's; '75 has the IBM 5100's. The 5100 and 5110 share a layout
(the 5110 adds a lowercase mode and shift+ATTN), and the 5120's is
reported the same with other keycap colors. A picture of one needs
its own license, as the 2741's has; see `docs/mode-b.md`.

The del editor: the owner expected it to be the same in both modes;
the 5110 manual says it is not quite. The screen machines replace
APL\360's character-editing line with `[n⎕]`, editing the line in
place, and add `[∆n]` to delete a line (`docs/mode-b.md`). APLSV's
way of defining a function from characters is a second route to the
same functions, and must agree with the editor.

Sources: the APL\360 User's Manual has been the reference for
everything so far. '75's is the IBM 5110 APL Reference Manual, with
the 5100's beside it; step 004 found them and recorded what differs,
in `docs/mode-b.md`, before any '75 behavior is built. Where the manual is not to hand, a guess is
labeled as one.

Not in this phase: shared variables (see non-goals), and APL2 -- the
owner mentioned a '84 tab, but where APL2 is to live is not settled,
and nothing is planned for it here.

Priorities and milestones (owner, 2026-09-21): the mode plumbing is
high priority, and format is the lowest -- it can come after the rest
of '75.

**Milestone 1: every APL\360 test and demo works in (A) mode.** The
mode exists, the '70-only parts are pulled out, and the whole of what
sw-apl has today -- the reg-rs corpus, the unit tests, the browser
demo -- runs in (A) unchanged.

**Milestone 2: the 5100's own tests and demos, except format, work in (B)
mode.** Format follows soon after.

Order:

1. The iota bug carried from Phase 8, first: `⍳⍴A` is a RANK ERROR,
   and correctness comes before features. Then deal and rotate, the
   same bug found beside it.
2. Scope: CLAUDE.md and prd.md say what sw-apl now is. The README and
   the user docs wait until '75 is something a reader can use.
3. The 5100 family's sources, and a record of how '75 differs from
   '70 (`docs/mode-b.md`).
4. The profile, the modes line in a workspace, and listing and
   loading by mode, with '70 unchanged.
5. The '70-only parts the sources name, pulled out of the shared core
   into '70-only crates, still with '70 unchanged. **Milestone 1.**
   Reached 2026-09-21 (step 007): `components/a70/` holds the
   I-beams and the settings and group commands; the whole reg-rs
   corpus, run as it stands and again with `--mode 70` given, the
   unit tests and `just check-pages` all pass with no transcript
   moved.
6. Single-element extension, once the manual says what APL\360's rule
   is.
7. The glyph table gains the mode a glyph arrives in; execute.
8. The quad system variables.
9. The quad system functions.
10. The docs, the README, and the `Ⓑ '75` tab (moved up,
    2026-09-22). Done 2026-09-22 (step 016): the tab starts a (B)
    session with a (B) board, after a dialog that says the workspace
    in hand is not carried across, and the mode is remembered; the
    user docs describe a shared core and what each mode has alone,
    and parity.md has a column per mode. Library 1 was not empty in
    (B) after all: the four shipped workspaces are `(A)(B)`.
11. Library 1 for '75, BIRDS first. **Milestone 2.** Reached
    2026-09-22 (step 020): (B)'s BIRDS flies every bird in the list,
    the Mockingbird and the Sage by execute; the (B) samples (76, 77,
    78, 80) and every (B) session test pass in (B), and Milestone 1
    still holds in (A). Workspace files are named for their modes
    (`BIRDS.a-70.apl.ws`, `BIRDS.b-75.apl.ws`); LIFE, RACE and EDIT
    are the same in both modes and stay one file each, as the owner
    set out for a workspace that does not differ.
12. The keyboard per mode.
13. Format.

Owner direction 2026-09-22: the `Ⓑ '75` tab moves up, ahead of
library 1 and the keyboard, and lands straight after the system
functions. The reader gets the second mode in the demo as soon as
there is a language to use in it, rather than waiting on the
presentation around it. The tab therefore opens on an empty library
1 and the '70 keyboard picture, and library 1 (now step 19) and the
keyboard per mode (step 20) follow it. Format still comes after the
tab, so the tab ships without it.

Owner direction 2026-09-22: **the browser opens in (B) '75.** A
first visit, and any visit that has not chosen a mode, starts in
(B); a reader who switches to (A) comes back to (A), as the tab
remembers today. The CLI and the service keep 70 as their default,
so every transcript and script is unchanged.

Owner direction 2026-09-22: **library 1 per mode.** A shipped
workspace may differ between the modes -- BIRDS, for one, is simpler
in (B), where execute can do what (A) needs more functions for.
`)LIB 1` lists, and `)LOAD 1 NAME` loads, the version for the mode
the session is in. A workspace that is the same in both keeps one
file, `NAME.apl.ws` with `⍝!MODES (A)(B)`, and is listed and loaded
in both. One that differs has one file per mode, each with its own
modes line and both listed as `NAME`. The browser bundle ships every
file. This belongs to the library 1 step.

File names (owner, 2026-09-22): a listing of the file tree must show
at a glance which modes a workspace runs in. The mode goes in the
name, and is left out when a workspace runs in both:

| Runs in | File |
|---|---|
| (A) and (B) | `NAME.apl.ws` |
| (A) only | `NAME.a-70.apl.ws` |
| (B) only | `NAME.b-75.apl.ws` |

So TTTML, which is (B) only, is `ws/lib1/TTTML.b-75.apl.ws`, and a
BIRDS that differs by mode is `BIRDS.a-70.apl.ws` beside
`BIRDS.b-75.apl.ws`. The `⍝!MODES` line inside stays the authority,
and a file whose name and modes line disagree is an error for the
library tests and `scripts/check-provenance.sh` to catch. The same
scheme replaces library 0's `NAME@B.apl.ws`: `)SAVE` writes the name
its modes line calls for, and still reads an `@` file it finds. The
placement of the mode, just before `.apl.ws`, is a guess at the
owner's words; the extension stays `.apl.ws`, so everything that
looks for a workspace by its extension still finds it.

**Milestone 2 moves with the work it names, not with the tab.** The
tab step's own words -- "APLSV's own tests and demos, except format,
work in (B)" -- are true only once BIRDS flies in (B)'s library 1, so
the milestone is claimed at library 1, not at the tab.

Then the Phase 8 steps still pending: cup and cap, the base
conversion sample, the Linux regression fixtures, and the offline
shell.

## Phase 10 (owner direction 2026-09-24): help, libraries, and LEARN

Owner direction (2026-09-28): install persistent CLI and server
binaries with libraries on both boards, and connect the host aplterm
to each board. Extend the cross-build commands and document operation.

Owner direction (2026-09-28): cross-compile the standalone sw-apl
CLI for LicheeRV and Luckfox boards before the host-clock work.
Use the existing local LicheeRV Nano and Luckfox RV1103 static-musl
targets, provide repeatable builds and deployment instructions, and
distinguish cross-build validation from testing on real hardware.

Owner report (2026-09-28): the Linux clone fails to build after
working on macOS. Before the host-clock flag, reproduce the failure,
declare the required Rust toolchain, and verify the release build and
quality gates on Linux.

Phase 9 is done: both modes, the (B) tab, library 1 per mode,
TTTML, live output, the keyboard per mode, and format. The owner,
after reading an AI chat's answers saved untracked as
`docs/research2.txt` (not ours; never committed or quoted), directs:

- **Three sw-apl commands the historical systems never had**:
  `)LIBS`, `)DIALECT` and `)HELP`. They are system commands, never
  quad names, so a program or a saved workspace cannot come to
  depend on them and stays APL\360's or the 5110's.
- **A LEARN workspace** in this repository: an introduction for a
  newcomer to APL, from nothing, in sw-apl.
- **Workspaces from another repository.** The owner starts a
  separate repository for the other workspaces (converted or
  clean-room classics, and the rest). sw-apl needs a way to
  configure, find and use a library kept there -- at the CLI, the
  service and the browser. Importing classic binary workspaces
  (APLCOURSE from the MTS tapes, STATPAK and so on) belongs to that
  repository, not this one.

The design, from the owner's discussion and this repository's rules:

- `)DIALECT` is an inquiry: it answers `(A) '70` or `(B) '75`. It does
  not switch; the mode is chosen when a session starts (`--mode`, the
  browser's tab). A switching form, if ever, would start a clear
  workspace and is not planned.
- `)HELP` is discovery: with no argument, the commands grouped as the
  manuals group them, each marked historical or an sw-apl extension;
  with a topic (`)HELP LIBS`, `)HELP DIALECT`, a command's name, and
  topics such as EXTENSIONS and RESTRICTIONS), a short page. The text
  is data, shared by the CLI, the service and the browser, and says
  only what the current mode has.
- `)LIBS` lists the libraries a session can reach: number, name,
  where it comes from, and whether it can be written (only library 0
  can). Library numbers stay APL\360's: 0 is yours, 1 is what sw-apl
  ships, and 2 and up are configured.
- **Configuring a library** is outside the language, at session
  start: a TOML file (`--config FILE`, else `./sw-apl.toml`, else the
  user's config directory) mapping library numbers to directories,
  with names; and `--lib N=DIR` to add or override one. The service
  takes the same. A library outside the repository is read-only and
  keeps the file naming and modes lines of library 1.
- **In the browser**, a library is fetched from a URL -- the other
  repository published as a static site, whose GitHub Pages answer
  with `Access-Control-Allow-Origin: *` -- through an index file
  listing its workspaces. The page reads its library list from a
  file beside it, and the session starts with those libraries
  loaded, as library 1 is baked in today.
- **LEARN**, in library 1, runs in both modes (a version per mode
  only where one must differ). Lessons a reader moves through at
  their own pace, a few drills that make exercises and check the
  answers read with quad (in the spirit of APLCOURSE's TEACH and
  EASYDRILL, written fresh), and an opening that uses `)DIALECT`,
  `)LIBS` and `)HELP`, so a newcomer learns where they are and how to
  find out more.
- **Emulation policy**, a document: `docs/emulation-policy.md` sets
  out what sw-apl does where the historical machine decided -- the
  5110's clock (`⎕TS` is 1900, kept), processor time, the multiuser
  commands of a time-shared 360 (absent) -- beside `parity.md`, which
  keeps what is done and what is restricted. An `--environment
  historical|host` switch is the owner's to decide, and not planned.
  Written (step 012): the classes historical, host, fixed,
  unavailable and extension, and every machine-decided case. The
  switch is documented as not implemented; the owner is asked whether
  it should replace the planned host-clock flag (last step) or not be
  built.
  Owner decision 2026-09-26: "default no clock; optional flag for
  providing a clock, maybe --clock={none|hardware} default none". So
  step 020 is `--clock none|hardware`, `none` by default, at the CLI
  and the service (and the same key in sw-apl.toml): `none` is (B)'s
  1900 time stamp as today, `hardware` gives `⎕TS` the host's clock.
  No general --environment switch.

Decisions for the owner, with the defaults the steps take until told
otherwise: the config file's name and places (above); a library
beyond 1 is numbered by the config, not named in `)LOAD`; the browser
learns its extra libraries from `pages/libraries.json`.

Owner direction 2026-09-24, second:

- **Short term**: LEARN, the three commands, and a documented and
  tested way to configure, list and load compatible (A), (B) or
  both-mode workspaces kept in directories outside this repository --
  the owner's or a third party's.
- **The owner's other repository** will hold original COURSE, DRILL,
  STATS and other mathematics workspaces. Writing them is out of scope
  here; the mechanism for using them is in scope. The convention, from
  the research's `)LIBS` (0 USER, 1 CORE, 2 EXTENDED): library 2 is
  that repository's directory, configured, so `)LIB 2` lists what in
  it runs in the mode -- COURSE, DRILL, MATH, STATISTICS -- and
  `)LOAD 2 COURSE` loads one. The docs and tests use that layout as
  their example, with a fixture standing in for the repository.
- **Importing classic workspaces** is deferred: low priority, a
  possible future goal, not planned.
- **The clock** keeps its historical default -- `⎕TS` is 1900 in (B).
  A flag to use the host's clock is low priority; plan it, document
  how it would be enabled, and test it, later (the last step).
- **LEARN is a subset.** The research gives LEARN's opening -- where
  you are, with `)DIALECT`, `)WSID`, `)LIBS`, `)LIB 1` and `)HELP` --
  and a short note on the host environment; it does not lay out
  COURSE or DRILL. So LEARN is the orientation and the essentials, and
  exercise generators belong to DRILL and a full curriculum to COURSE,
  in the other repository. LEARN's lessons:

  1. Where you are: system commands begin with `)`; `)DIALECT`,
     `)WSID`, `)LIBS`, `)LIB 1`, `)HELP`.
  2. Numbers and arithmetic: `+ - × ÷`, the high minus, right to left.
  3. Vectors: strands, scalar extension, `⍳`, `⍴`, reshape.
  4. Reduction and a few mixed functions; indexing.
  5. Names: assignment, `)VARS`, `)ERASE`.
  6. Errors: reading a report -- the name, the statement, the caret --
     and the common ones, SYNTAX, VALUE, DOMAIN, LENGTH, RANK, INDEX.
  7. Functions: the del, a header, a result, locals, `)FNS`; a failing
     function suspends, and `→` clears it.
  8. Saving work: `)SAVE`, `)LOAD`, `)CLEAR`, library 0 and library 1.
  9. Where next: the two modes and how they differ, the host
     environment (the 5110 had no clock), and other libraries --
     COURSE, DRILL and more -- reached through `)LIBS` when
     configured.

  One file, both modes; each lesson prints its text and a few
  expressions to try, and says what the next lesson is.

Order, recommended (owner may reorder):

1. The Linux regression fixtures, carried from Phase 8: a test that
   fails on Linux is a correctness debt, and cheap.
2. `)DIALECT`.
3. `)HELP`, with its text as data.
4. Library configuration and `)LIBS`, at the CLI and the service.
5. Libraries by URL in the browser.
6. LEARN.
7. `docs/emulation-policy.md`.
8. Then the rest of Phase 8's carried steps: cup and cap, the base
   conversion sample, and the offline shell.

Owner report 2026-09-24, from the other repository's first lessons:
quad input is not what the manuals describe, and LEARN, COURSE and
DRILL all read answers with it. So before LEARN:

- **A system command in reply to `⎕`** runs, and the input request
  repeats -- today it is a SYNTAX ERROR against the reading line.
  The inquiries (`)SI`, `)FNS`, `)LIBS`, `)HELP` and the rest) run
  and the prompt returns; `)LOAD`, `)CLEAR` and `)OFF` may abandon
  the request. The 5110 manual is checked for (B).
- **An error in the reply to `⎕`**: today the report names the
  reading function's line while `)SI` shows the caller suspended.
  What the manuals do (repeat the request, or suspend) decides which
  is right, and the two are made to agree.
- Then the APL385 Unicode font for the page (the other half of the
  atomic vector report), and the `)COPY` bug found while testing
  library 2: copying a function the workspace already holds is a
  DEFN ERROR, where `)COPY` replaces it.

## Owner direction (2026-10-26): overstrikes on the board, one tap each

"New users have difficulty figuring out how to compose overstruck
characters. I need a way to provide buttons for each overstruck
character (filtered by the two APL flavors, i.e. do not show
invalid/unused characters for each mode). Arbitrary overstruck
characters can still be composed via the backspace button (or the
Ctrl-] key)." A row of buttons below the picture, in the board's
APL mode only, one per overstrike the mode has, most used first.

- **What is on it** comes from `data/board.json` (`overstrikes`),
  where a test runs every entry in each mode it is offered in,
  like the commands and idioms. A test also holds it to the
  `[[overstrike]]` table in `data/glyphs.toml`: every glyph in the
  table is on the board, in no mode the table does not give it.
  So `⌶` is (A) only (in (B) an I-beam is a NONCE ERROR), and `⍎`
  and `⍕` are (B) only.
- **How each is made** -- its two parts -- is shown on the button,
  so that a tap also teaches the backspace recipe. The page reads
  it from a copy of the table made at build time
  (`pages/overstrikes.json`), never from a copy in JavaScript.
- **Order**: by use, not by name. Comment, the rotations and
  transpose, log, the grades, execute and format, then the rest;
  `⌶` and `⍙` last.
- The underscored letters are not on it: twenty-six buttons for
  letter-backspace-underbar would bury the rest.

Saga `overstrike-row`, one step.

Then, the same day: "Is there a way we could add an 'Underscored'
toggle button under the keyboard on the ABC tab? like a caps-lock it
lets you type an underscore letter. Maybe a way to click once for one
underscore letter and click twice to keep it depressed?" Settled as
a phone's Shift:

- A key `A̲` in the controls row, on the ABC tab only. One tap: the
  next letter is underscored, then it lets go -- for mixed names
  such as `A̲BC`. Two quick taps: locked, every letter, until tapped
  again -- for names underscored throughout. A tap while it is on
  turns it off.
- Only A-Z are struck. Digits, `∆` and `⍙` type as themselves,
  neither spending a single tap nor releasing the lock.
- A letter it underscores is sent as letter, overstrike, `_`: the
  board's own composer makes the one struck glyph, so Erase takes it
  whole and nothing new reaches the line.
- Leaving the ABC tab turns it off, so a lock never acts where it
  cannot be seen. Each state looks different and says itself to a
  screen reader. The physical keyboard is unchanged: letter,
  Ctrl-], `_`.

Step `002-underscore-key`.

## Owner direction (2026-10-26, later): a strike that cannot be finished

Found by the owner on the board: letters, some underscored, then
Erase, then the picture's ← (BACKSPACE, the 2741's overstrike key).
The carriage turned into a hollow box that reads as `⎕`, and no key
did anything -- each blinked -- until Erase. Cause: ← holds the last
glyph for a strike; a pair that forms no glyph rang the bell and left
the strike waiting; an underscored letter can never be struck, so
nothing could finish it; Enter rings on a half-typed glyph; ATTN only
stops a run; and only Erase cancels, which nothing said. "Do all
four":

1. **No strike that cannot be finished.** The overstrike key rings
   and holds nothing when the glyph before the carriage is the base
   of no overstrike in the mode: an underscored letter, a digit, a
   blank.
2. **A pair that forms no glyph ends the strike.** It rings, drops
   the key, and typing goes on as normal, the base unchanged.
3. **The overstrike key again cancels it,** as Erase does.
4. **The page says so.** While a strike waits, a note under the line
   names the glyph being struck and how to cancel, ← is lit, and the
   carriage no longer looks like `⎕`.

1-3 are in `apl-keyboard`, which `aplterm` shares, so the terminal
gets them too; 4 is the page's. Also asked: hover text on the
board's buttons, the underscore key above all -- every key below the
picture, and every key on it, carries a tooltip.

Then: "hovertext does not work on a smartphone browser (or PWA), so
how can we improve the help for phone users?" A tooltip is for a
mouse. On a phone the board says itself: the note under the line
that point 4 adds shows whatever special state the board is in --
a strike waiting, the underscore key on for one letter or locked --
in words, as it happens, so the reader learns a key by tapping it.
And Help gains a short list of the board's special keys: ←, Erase,
`A̲`, the overstrike row, Caps Lock, ATTN, and the size and place
keys.

Then: "is there a way to provide an Android alternate keyboard for a
PWA in general and for this APL demo in particular?" and "write up
the keyboard analysis in docs/phone-keyboards.md". Written up there:
a web page cannot supply a system keyboard; the demo has nothing
focusable, so no soft keyboard rises over it and none can type into
it; the board stays the way in on a phone. A layout file for an
existing Android keyboard, and an opt-in input path the system
keyboard could type into, are options, not planned.

Then: "the help dialog should have an (X) at the top right corner and
also dismiss with a click outside the dialog or on the X. Also, when
re-opening the help, it should be scrolled to the top." Step
`002-help-dialog`.

Saga `strike-fixes`, two steps.

## Owner direction (2026-10-26, evening): say the near miss

A reader tried to type the lamp as cap struck with jot, `∩` and `∘`,
and nothing formed: the lamp is `∩` with `○`, the circle. The strike
rang and the note under the line went away, which said nothing about
why. "Add the near-miss hint": when a strike forms no glyph, the note
under the line says so and lists what the base does form, in the
mode -- for `∩` and `∘`, that `∩` with `○` makes `⍝`. The hint stays
until the next key.

The hint text is built in `apl-strike` from the mode's table, so it
cannot drift from what strikes; `apl-keyboard` remembers the pair
that missed; the board hands it to the page. Saga `near-miss`, one
step.

## Owner direction (2026-10-27): `[n⎕m]` line editing

"Add `[n⎕m]` line editing to the plan." Prompted by a 2741 user's
memory of spacing along under a printed line to change it. The del
editor today has `[n]`, `[⎕]`, `[n⎕]`, `[∆n]` and `[0]`; it has no way
to change part of a line short of retyping it.

**(A) '70, APL\360's form**, from the APL\360-OS and APL\360-DOS
User's Manual (SH20-0906-0, December 1970), "Line editing", p. 3.18,
and its worked example on p. A.5:

1. `[N⎕M]`, M an integer, displays statement N and stops the carriage
   under position M.
2. Under the displayed statement the reader may type a letter, a
   digit or `/`; any other character is ignored.
3. On Return the statement is displayed again: a character under `/`
   is deleted, one under a digit K has K blanks put before it, one
   under a letter has 5×R, R the letter's place in the alphabet. The
   carriage then stops at the first blank put in, and the reader goes
   on as usual. The effect is exactly as if the whole line had been
   typed; a blank marks line leaves the statement as it was.
4. The statement number is part of the displayed line: changing it
   puts the edited statement under the new number and leaves N as it
   was.

The example (`[1⎕9]` over `Z←(33×Q+(R×5)-6`, marks `/   1 /1`, the
reader then filling the gaps to `Z←(3×Q)+(T×5)-6`) places the carriage
under the statement's first `3`: positions are columns from the left
margin, from 0, and the statement starts at column 6 after `[1]`.

In a line-at-a-time session: the displayed statement is output; the
marks line is read behind a prompt of M blanks, so the reader's first
character is at column M; the edited line is output and the next line
is read behind a prompt of the edited line up to its first gap (all of
it when there is none). What the reader types there lands on the
edited line by column, as on paper: a blank keeps what is there, a
character fills a blank, and a character over a character is an
overstrike -- the glyph the pair forms, or CHARACTER ERROR. The result is taken as a typed line.
Improper requests (no such statement, M not an integer) are DEFN
ERROR, as the manual's list of causes says.

**(B) '75.** The 5110 has no slash line (`mode-b.md`, "The del editor
differs"): `[n⎕]` and `[n⎕m]` put the line in the input area to edit
in place, m dropped. On the board and at a terminal, that is the line
offered for editing with the carriage at its start. Whether (B) also
accepts the slash line is decided in that step, as `mode-b.md` says.

**Where it runs.** The editor is in the session, so the slash line
works wherever a line can be typed: the CLI, `aplterm`, the service,
and the browser demo. The (B) form needs a front end that can hand
the session a prefilled line to edit; the CLI's line editor and the
browser board can, the plain protocol needs a way to say it.

**Not in this.** The 2741's backspace-then-ATTN correction while a
line is typed (ATTN drops the line from the carriage on, with a caret
printed under the cut). Asked about, not planned.

Then: "make this a saga, continue", and asked whether Help covers the
del editor: it does not -- no `)HELP` page and no section in the
demo's Help. Saga `line-edit`:

1. `001-slash-line`: `[N⎕M]` in (A), TDD in `apl-editor`, a sample
   and its reg-rs transcript, parity.md, `del-editor-guide.md`,
   `session.md`.
2. `002-display-forms`: APL\360's `[N⎕]` and `[⎕N]` (below).
3. `003-editor-help`: a `)HELP` topic for the del editor and line
   editing, and a section in the demo's Help.
4. `004-b-in-place`: (B)'s in-place form, the line offered to edit.

Found while reading the manual for step 1: APL\360's display commands
are not sw-apl's. The manual (p. 3.18, "Display"): `[N⎕]` displays
statement N alone and awaits its replacement; `[⎕N]` displays from N
on and awaits replacement of the last; `[⎕]` the whole function.
sw-apl's `[n⎕]` displays from n on and leaves the prompt. Step
`002-display-forms` corrects (A), with the manual as the reason for
any transcript it moves, and checks the 5110 manual before touching
(B).

## Owner direction (2026-11-09): a landing page before the demos

A page at the site root with four captioned thumbnails, the owner's
menu of A, B, C and D: a 2741, captioned `A'70`, opening the demo in
(A); a 5100, `B'75`, opening it in (B); a TRS-80, `C'80`, and an IBM
PC, `D'83`, the letters underscored, each of the last two opening a
placeholder that says "Coming soon...". The tiles' tooltips, large text on a see-through shim over the
picture, are
APL\360, APLSV, APL-80 and IBM PC APL. The demo moves to `demo.html`,
and an old address carrying `?mode=` is forwarded there. The owner
intends emulations for C and D; this page is only their placeholders.

The pictures are the owner's own renders of their own 3D models.

Superseded 2026-11-10: the timeline is the landing page, and this tile
page is dropped (below).

## Owner direction (2026-11-09, later): when each feature arrived

"A document that details when each APL feature was added", from
APL\1130 through the 1968 and 1970 APL\360, 1975 APLSV, APL-80, IBM
PC APL and APL2. It is `docs/apl-feature-history.md`, each cell
traced to a manual. (A) is the 1970 column. APL\1130 is the owner's
separate project, listed for the history and not modeled here.

## Owner direction (2026-11-09, later): no scan in (A)

"Correct a'70 - remove scan (keep in b'75)." Writing the feature
history found scan in neither APL\360 manual (A) follows, August 1968
or December 1970, in their text or their index; APLSV's guide has a
section on it, and the 5100 manual of May 1976 has it. A correctness
fix to (A), so its transcripts move with the manuals as the reason.

In (A) a scan is SYNTAX ERROR when the line runs, as APL\360 reports
an expansion with no array on its left. (B) keeps scan. A saved
workspace whose code scans is (B) only. The library workspaces that
ran in both were fixed first, in sw-apl-workspaces: POLY's scans
became APL\360 expressions, and COURSE says scan is (B)'s.

## Owner direction (2026-11-10): American spelling

"I am American, APL is American. Please use US spellings." Then: "do
the whole repo sweep as its own step", and make CLAUDE.md and AGENTS.md
say so. The sweep changes prose, UI strings, data, workspace text,
identifiers, test names, comments and scripts. Generated and
append-only files (CHANGES.md, `.agentrail/`), the research notes, the
title of a published source and third-party text stay as they are.
Transcripts that move are rebased, with this as the reason.

## Owner direction (2026-11-10): a timeline of APL, and the site opens on it

"Design a Rust/Yew/WASM scrollable timeline widget using our landing
page images in the callouts", after a hand-drawn timeline the owner
supplied: some events as text, the key ones as pictures with text. The
owner's directions, as they came:

- The strip opens at 1970, with the A'70 demo whole in view; earlier
  history is to the left, the years since to the right, and the
  owner's own array languages past today. The title brings the view
  back; arrows either side of it scroll, with tooltips.
- Pictures: the four live demos (A'70 the 2741, B'75 the 5100, C'80
  the TRS-80, D'83 the IBM PC) each with its name, letter underscored,
  and "my live demo" (C and D "coming soon"), and a tooltip on the
  picture as the landing page had. The 1053 for APL\1130, the 029
  keypunch for University of Maryland APL, the 3279G for APL2 Release
  2 and the COR24-TB for sw-cor24-apl say "Future demo" and have no
  link. sw-MLPL and X_eTaL link to their live demos. Every picture is
  the owner's, from their own procedural models.
- Text: the APL history around them, each with a source, including the
  standards (ISO 8485, ISO/IEC 13751) and the newer array languages
  (APL*PLUS, MCM/70, SHARP APL, A+, J, K, q, Dyalog, GNU APL, Futhark,
  BQN, Kap, Uiua, TinyAPL).
- A legend of the owner's own APL years: 1972 APL\360, 1976 University
  of Maryland 1100\APL, 1977 APLSV, 1980 APL80, 1983 IBM PC APL,
  1990 APL2.
- No leader crosses another or runs through a box; callouts move aside
  on a slanted leader before the strip grows taller; boxes are measured
  so no words are cut off; a strip taller than the window is drawn
  smaller to fit.
- Previewed locally before anything is pushed or published.
- Then: "We can now make this timeline the landing page." The tile page
  goes; the timeline links every demo. The coming-soon page's Back and
  the demo's title lead to the root, and an old address with `?mode=`
  still reaches the demo. `docs/apl-timeline.md` is brought up to date
  with it, and pushed with it.

## Owner direction (2026-11-10, later): (C) '80, APL80 on the TRS-80

"Start a new plan to implement APL80 (or APL-80) for the TRS-80, as a
live demo variation of the existing demos. Figure out which
workspaces can be ported to this target. Create saga/step(s) to
implement this and link to it from the timeline." And: "consider a
naming scheme for the workspaces to identify if a workspace can run
on a, b, c, and/or d. c is apl80."

`docs/mode-c.md` is the design: what APL80 changes, the two decisions
for the owner (typing and display; the machine's hardware), which
workspaces port, and the naming scheme `NAME.<modes>.apl.ws`.

Saga `c80`:

1. `c80-names` -- the naming scheme in both repositories: every
   workspace renamed, the gates and `gen-pair.sh` taught the letters,
   `shipped.rs` and the docs updated. No behavior changes.
2. `c80-mode` -- (C) as a mode: `Mode::C` in `apl-modes`, `--mode 80`,
   a workspace listed in (C) only when its line says so, a tab on the
   demo, and APL80's limits as a profile: no domino, lamination,
   diagonal transpose or hyperbolic functions; encode, decode,
   factorial and binomial limited; one assignment a statement; 32
   functions and 255 lines.
3. `c80-commands` -- `)DEF`, `)EDIT` and the line commands in place of
   the del in (C); `)TRON )TROFF )PS )PD )AUTO )EXEC`; the `f` format
   statement and the `d` axis operator; `#` and `s`.
4. `c80-screen` -- typing and display as APL80 had them: its
   characters, substitutes and dotted shifted letters on a 64-by-16
   screen; peek, poke and call on a modeled memory, and a small
   `)DOS`, as docs/mode-c.md decides.
5. `c80-workspaces` -- the workspaces that port, as `.c` variants or
   with `c` added; samples and transcripts for each.
6. `c80-lessons` -- LESSON1 to LESSON5 for (C): new lessons in the
   spirit of APL80's lost disk lessons, in the order of its manual's
   Using APL chapter. Owner direction: no APL80 source, disk image or
   manual text is redistributed unless its license allows it.
7. `c80-demo-link` -- the demo's (C) tab live, and the timeline's C'80
   callout linking to it, its tooltip "My live demo of APL-80".

Owner direction (2026-11-10, on the decisions): "be compatible. make
it look like it did originally, do not change appearance. emulate a
subset of peek, poke, )DOS within reason, give errors for some."
And, of `∆`: APL80 has none, so its names become `D.` names in the
(C) variants, made by script; `docs/mode-c.md` records all three.

Owner direction (2026-11-10, later): "how do you plan to support
different flavors of APL while sharing code yet not breaking existing
demos? we plan to add D (IBM PC APL) and possibly U of Maryland punch
card APL flavor, and even might add the 1130\APL subset of APL\360."
The answer is `docs/architecture.md`, "Adding a mode": the core stays
APL\360; a mode is a profile of capabilities, not a match on `Mode`;
typing and display translate at the edges; grammar changes are parser
options off by default; reg-rs proves no earlier mode moves. (C) goes
first, then APL\1130, (D), and the punched-card mode. No saga yet for
any but (C).

Owner direction (2026-11-11), relaying a reader's feedback: add the
missing APLs, with their dates and links, and say that IBM PC APL
needed a math coprocessor. The reader named I-APL, the free APL the
British APL Association backed for schools and small computers (the
BBC Micro among them), and TryAPL2, IBM's free APL2 for DOS. The
owner had a coprocessor in their own PC for APL. Step
`c80-timeline-apls`, inserted in saga `c80` before `c80-mode`: I-APL
(version 1.0, January 1988) and TryAPL2 (about 1990) as notes on the
timeline; the IBM PC APL callout says it required the 8087; sources in
`citations.md`.

Owner direction (2026-11-11, later): "do c80-commands next, then
help-groups." And, during it: "we need an approach to making A80 like
the original; that means that its workspaces should NOT use del
editor if A80 uses )DEF instead. A80 workspaces will be only good for
this mode and will have to duplicate code (probably needs different
code anyway)." So:

- (C) has no del. `∇` is an error in (C); functions are defined with
  `)DEF` and changed with `)EDIT` and the line commands.
- A workspace saved in (C) runs in (C) only (`NAME.c.apl.ws`, `⍝!MODES
  (C)`), and none saved in (A) or (B) runs in (C). A workspace ported
  to (C) is a `.c` file of its own, written for APL80, beside the (A)
  and (B) files of the same name; `c80-workspaces` writes them so.
- A (C) workspace file is written as APL80 would type it: each
  function as `)DEF` with its header, its lines, and the empty line
  that stands for BREAK; a latent expression as `)AUTO`.

Owner direction (2026-11-12): "pasting multiline clipboard loses the
carriage returns, look at ../../softwarewrighter/reva-fork to see how
it fixed the paste to paste on more than one line" -- for the A, B and
C demos alike. Step `demo-paste-lines`: as reva-fork's commit 4ee2956
does, a paste is split at its line breaks (CR LF, CR, LF; pages/lines.js,
checked by scripts/check-lines.mjs); each complete line runs as if
typed and entered, one at a time as the session waits for a line
again; the last, unfinished one stays in the line; ATTN drops the rest.

And: the checklist warnings c80 left (19, missed because `just gates`
prints only a summary) are cleared first, step `c80-checklist`, which
splits five small crates out where crates were full.

Owner report (2026-11-12, during c80-machine): "the Help dialog in C'80
mode is incorrect, shows 2741, not TRS-80, keyboard; need C'80 mode
help to be only for this mode". Step `c80-help`, after `c80-machine`
and before `c80-demo-link`, since (C) goes live there: the demo's Help
in (C) describes (C) alone -- APL80's board, the shifted letters drawn
dotted, `)DEF` and `)EDIT`, `)RAM` and `)DOS` -- and nothing of (A)'s
or (B)'s; theirs are unchanged. The same day the owner asked why ⍳
shows as a dotted I: it is APL80's own display (decision 1 of
docs/mode-c.md), which that Help will say.

Owner request (2026-11-12, during c80-machine): "can we have a mode
that uses this [a render of the owner's 5100 model] and types within
the CRT part. with a zoom-in option to fill the screen with just the
CRT (using the reflection effect via a translucent scrim?" Step
`b75-crt`, after `c80-demo-link`: (B) '75's demo can show the machine
-- the owner's render, the session drawn inside its CRT -- and zoom
to the CRT alone, filling the window, with the glass's reflection as a
translucent scrim over the text. Open: the render's file, and its
panel's maker's name, since the UI names no maker (mode names).
Resolved in the step: the render is the one the owner attached
(`pages/machines/5100-crt.webp`), and its panel stays as rendered --
later replaced by the front view of the owner's improved model
(`pages/machines/5100-front.webp`), also the timeline's picture --
it is the owner's picture, and the page already calls (B) "IBM
5100-inspired". During it the owner reported (C)'s screen "is only
using the top third or quarter of the screen. Can we use most of the
screen?": (C)'s 64 by 16 screen now sizes its text to fill the room
between the header and the bar. Then (owner): "make the TRS-80 screen
larger", the monitor filling the screen and the green text within its
CRT, from a render of the owner's model (`pages/machines/trs80-monitor.webp`).
Then (owner, 2026-11-12): "when will B'75 display show the large 5100
front view zoomed in with all text within the CRT (like the TRS-80
demo)?" Step `b75-crt-default`: (B) opens on the zoomed 5100, the
glass and a little bezel filling the room.

Owner direction (2026-11-13): "start a new docs/ibm-pc-apl-plan.md and
corresponding saga/step(s), to emulate that APL as D'83 using the dual
monitor image for the live-demo. Text in the green monochrome monitor
and graphical output in the CGA monitor. Find examples of code that
can draw graphics, like a wireframe cube in color." Then: "be sure to
plan ../sw-apl-workspaces for mode=d case, probably cannot reuse a, b,
or c workspaces; plan to copy workspaces to a mode=d compatible format
for saving/loading." And, of PC APL putting its APL characters on the
color display only: "I used a custom eeprom on my MDA." The design is
`docs/ibm-pc-apl-plan.md`: (B)'s language plus PC APL's extensions;
APL text on the green screen (the owner's EPROM); graphics through
AP205's bit-mapped fields on a modeled CGA, as the 1983 product had
it; `NAME.d.apl.ws` copies of (B)'s workspaces, made by script and
tested in (D); a GRAPHICS workspace with a colored wireframe CUBE.
Steps `d83-mode`, `d83-workspaces`, `d83-shared-variables`,
`d83-ap205`, `d83-graphics`, `d83-demo`, `d83-extensions`, in saga
`c80` after `c80-lessons`.

`c80-screen` is split in three, each a step (2026-11-11):

1. `c80-keys` -- (C) types and shows APL80's characters: shifted
   letters as the lower-case codes (`p` is ⍴), `% @ $ & "` for ÷ ⍟ ≠ ∧
   ∘, `-` the negative sign and `_` subtract, `↑ ↓` grade when monadic,
   round-bracket indexing, `1d` the axis, `f` the format statement, `s`
   status, names with `.` and `-`. The TRS-80's arrow codes `[ \ ] ^`
   type ↑ ↓ ← →. Function lines are kept as typed and translated
   when they run, so `G(X)` is a call or an index by what G is then;
   what is shown is translated back. An APL glyph is a CHARACTER
   ERROR in (C). (C) workspace files are in these characters.
2. `c80-screen` -- the demo's (C) tab: a 64-by-16 TRS-80 screen,
   shifted letters drawn dotted, unshifted keys typing capitals, and
   the screen codes `#` sends.
3. `c80-machine` -- `)RAM` with peek, poke and Call on a modeled
   memory, and a small `)DOS`, as the owner decided.

Owner direction (2026-11-11, during c80-screen): "the A, B, and C demos
no longer need the menu at the top, just the sw-apl link back to the
timeline, and the underlined-{A,B,C} '{70,75,80} for the current mode
only. I think people are confused by the original two "tab" approach
(the "tabs" were not obvious/styled-like-tabs)." Done in
`c80-screen`: the demo's header is the sw-apl link and the current
mode's name; a mode is chosen from the timeline, by its callout.

Owner direction (2026-11-11, later still): "we need a document that
compares a, b, and c modes now (and d later) showing which
feature/operator/type is supported across all three, or only by some,
or one." Step `modes-table`, after `c80-commands`: `docs/modes.md`, one
table per area -- data types, scalar and mixed functions, operators,
system commands, system values, defining functions, workspaces,
typing and display -- a column per mode and room for (D), each cell
done, partial or absent, and a `)HELP MODES` pointer to it.

## Owner direction (2026-11-18): the 2741 printing in (A)'s demo

The owner, pointing at the printer of ibm-1130-rs and at apl-horse-race
(sw-comp-history, both the owner's, MIT): "These emulate a selectric
terminal with an APL character set type element (golfball). I want a
similar demo for my APL\360 ... demo. Green bar paper, optional sound,
but I also want to use the ../../softwarewrighter/console-3D IBM 2741
model and it has a demo that moves the print head. So we want to
combine these techniques. The model should advance (using Three.js?)
the type element and use the sound effect (type or CR) if enabled, and
the paper should advance (green bar paper). Like the D'83 demo, there
should be a 2D and 3D view."

And, of the timeline and the demos: it is a history of real hardware,
"No need to hide names and logos ... Fair use." The model keeps its
badge.

What is reused:

- **Pacing from apl-horse-race**: about 15 characters a second with a
  little jitter, a pause for the carriage return and the line feed.
- **Sound, recorded** (owner, 2026-11-18, of the tones first used:
  "the sound is from one demo that sounds fake. tinny 8-bit sound is
  not what I want. I had a demo that used heavier more accurate
  typing sounds and a thud for a carriage return"): the key and space
  bar samples of ibm-1130-rs's printer demo, and the thud
  text-to-sfx-gen generates for the return; the feed has none of its
  own. Off until turned on, and started by a gesture as browsers
  require. Both are the owner's, MIT (citations.md).
- **Green-bar paper** as both draw it: stripes a line high, each line
  printed on its stripe, in APL385.
- **The 2741 from console-3D** (the owner's, MIT): its rigged model,
  built by Blender there (`just render-2741`) to `ibm2741.glb` and
  `mechanism.json`, and `selectric-machine.mjs`, which moves the
  carrier, tilt and spin of the type element by name and keeps the
  mechanism apart from the drawing. Three.js r170 as console-3D
  vendors it (MIT).

What is new:

- **Paced printing.** What the session prints reaches the paper a
  character at a time, at the 2741's speed, as events -- a character
  at a column, a backspace (overstrikes), a return, a feed -- that
  each view follows. Typing stops nothing that is printing; a faster
  setting prints at once.
- **The 2D view**: the paper, the line being typed on it and a
  marker for the type element over its column, the paper rising a
  line at each feed.
- **The 3D view**: the 2741 in Three.js, its type element moving to
  each column and back on a return; the paper advancing. The model's
  paper does not move, so the printed lines are drawn into a texture
  on it and scrolled a line at each feed, which also shows the
  printing in 3D. Loaded only when the 3D view is chosen.
- **Views as (D) has them**: 2D and 3D, and sound, each a button,
  each remembered.

Owner direction during `a70-selectric` (2026-11-18): the paper "should
be continuous fan-fold not single sheet"; the 3D view "need[s]
different zoom levels; one for reading, one for the 3D model showing
1/2 or all of the 2741, for demos, but the close up is the most
important when typing", looking down over the type element, not
through it; and the prompt's indent is spaced over and heard, as the
2741 did, not tabbed. Done: a fan-fold strip over the top and down
behind, Close (the default), Half and Whole, closer and farther; the
prompt printed by the printer and shown by the typed line.

Steps, after `d83-extensions` and ahead of the rest of (D)'s:

1. `a70-printing` -- the paced printing and its events, with sound,
   on the page as it is.
2. `a70-paper` -- the 2D view: green-bar paper, the type element's
   marker, the paper rising.
3. `a70-selectric` -- the 3D view: the 2741 built in console-3D and
   brought into pages/, its type element and paper moving with the
   printing.

## Owner direction (2026-11-22): (U) '74, UMD APL on punched cards

The owner: a simulation of running University of Maryland APL on a
UNIVAC 1110 from punched cards. "We are not building a UNIVAC
emulator, we are demonstrating UofM APL syntax, e.g., $RHO, on punch
cards by letting a user type on a keypunch virtual keyboard to
produce cards in a deck to be submitted as a batch APL job with a
greenbar printout returned." Mode letter and tab: **U '74**, UMD APL
(1974), the academic distribution later repackaged as Sperry APL
1100. The letter E is reserved for a 3279G mode and is not to be
used for anything else.

What is reused, all the owner's:

- the keypunch simulator in sw-comp-history/ibm-1130-rs (the owner
  called it s1130-rs): `components/src/components/keypunch.rs`,
  `crates/punch-card-core` (cards, Hollerith codes);
- console-3D's IBM 029 model (`Ibm029.xtl`, `make-ibm029.xtl`),
  combined with the keypunch as the 2741 model was combined with the
  printer for (A), but not interactive the same way: a batch job, not
  a session;
- (A)'s green-bar paper, in 2D, for the printout.

Phase 1: pick a pre-punched demo deck, view the cards one at a time,
submit the deck as a batch APL job, and get back a green-bar printout
to scroll through. Phase 2: punch your own cards on the virtual 029
keyboard while reading a reference of the UMD symbols supported;
submit the deck; the printout returns after an "A few moments
later..." title card (our own, in that spirit, not the show's
artwork); typos give errors in the printout, and the printout and
the deck sit side by side so replacement cards can be punched and
the deck resubmitted.

Steps, after `d83-transfer-form`; `d83-ap210` follows them (owner, 2026-11-23: the punched-card demo first):

1. `u74-sources` -- `docs/mode-u.md`: the UMD APL 1100 sources, the
   `$` spellings of the glyphs (`$RHO` and the rest), the card layout
   (columns, continuation), the job cards around the APL, the
   printout and its error reports. Sources listed in
   docs/citations.md; nothing third-party committed.
2. `u74-mode` -- mode U in apl-modes and the CLI: a deck of 80-column
   card images in, a line-printer listing out (each card echoed with
   its number, the results, errors pointing at card and column).
   TDD; reg-rs samples that are decks.
3. `u74-deck` -- the demo, phase 1: demo decks, the card viewer with
   the 029 model, Submit, the green-bar printout.
4. `u74-keypunch` -- phase 2: the virtual 029 keyboard, the symbol
   reference, the title card, the side-by-side printout and deck to
   repunch, replace, insert or remove cards and resubmit.
5. `u74-demos` -- the U tab, the timeline's link to it, check-pages.

Owner, 2026-11-26, the deck page being live: the timeline still said
Future demo, so `u74-demos` moved ahead of `u74-keypunch` -- the
timeline links to U '74 once phase 1 is out, and the keypunch follows as
an update to a page already linked.

Owner, 2026-11-26: more demo decks in the page's picker, "like life,
plotting, etc.", drawn from the UMD or APL 1100 manuals if they offer
examples. A search the same day found neither manual online again --
bitsavers has only Sperry sales and Datapro summaries that name APL
1100 -- so the decks are ours, in the spirit of the APL demos of the
day, written only in what U has (`docs/mode-u.md`): Conway's life on
a small torus with rotate, a character plot of a function, primes by
the outer product, a little statistics, and a sort with grade. Each
is a sample under `samples/` with its reg-rs transcript, and the
page's picker lists it. Step `u74-more-decks`, after `u74-keypunch`.

Owner, 2026-11-26, on the keypunch: the 2741's sounds stand in for
the 029's -- a key's strike for a column punched, the carriage
return's thud as a card ejects to the left and up. Helpers for a deck
punched from scratch -- a new deck with its control cards, buttons
for `@RUN`, `@APL,I` and `@FIN`, idioms punched a card at a time, the
`$` reference punching what is chosen -- are their own step,
`u74-scratch-helpers`, after `u74-keypunch`. Asked whether UMD APL
kept workspaces on disk for a deck to load or copy: APL 1100 was a
time-sharing product with sizable workspaces (Minker; Datapro), but no
source says a batch deck could include a saved workspace, and nothing
says Albany did. The owner: skip anything to do with UNIVAC disks;
the demo is batch card decks only.

### What the owner's research gives (2026-11-23)

The owner's notes (a chat with Gemini, `docs/research3.txt`, kept out
of git: it carries the chat app's sidebar) give the history and a
reconstructed specification. The history: UMD APL was written in
1973-74 at the University of Maryland Computer Science Center under
Patrick E. Hagerty, for UNIVAC 1100 machines under EXEC 8, and went
out to other universities from 1974; Sperry Univac later sold it as
APL 1100 (product 6172-00). The owner ran it from cards on SUNY
Albany's UNIVAC 1110 in 1976-77 and remembers a University of
Maryland banner, so the demo is the academic distribution: U '74,
"University of Maryland APL (1974)", our label, not one used then.

The specification is an LLM's reconstruction, not a manual -- the
notes say the manuals are not online -- and parts of it are wrong on
their face, so `u74-sources` treats it as a starting point to check,
records every choice in `docs/mode-u.md`, and says which are ours:

- **The card.** 80 columns: 1-72 the statement, 73-80 a sequence
  number, which the listing shows and the interpreter ignores.
- **The run stream.** `@` control cards in column 1 around the APL:
  `@RUN` (user, account, project, time, pages), `@APL,I`, the APL
  cards, `)OFF`, `@FIN`. The printout opens with the processor's
  banner naming University of Maryland APL, then CLEAR WS.
- **The `$` mnemonics.** A glyph the 029 cannot punch is `$` and two
  letters: `$RH` rho, `$IO` iota, `$AL` assignment, `$RA` branch,
  `$DL` del, `$TA` take, `$DR` drop, `$RV` reverse and rotate, `$TR`
  transpose, `$EP` epsilon, `$FM` format, `$DM` domino, `$CE`
  ceiling, `$FL` floor, `$AB` stile, `$LO` log, `$CI` circle, `$RO`
  roll, `$LE` `$GE` `$NE`, `$AN` `$OR` `$NT`, `$NG` high minus, `$QD`
  quad, `$QQ` quote quad, `$CM` lamp, `$SO` jot, `$IB` I-beam. The
  owner remembers two-letter names; the earlier note's `$RHO` is the
  same rho. To settle in `u74-sources`: the notes give `$DE` to both
  del and execute, put NAND on `⊼` (not an APL glyph) and NOR on `⍲`
  (which is NAND), and offer execute and domino, which a 1974 APL may
  or may not have had (domino was 1970-72 at IBM; execute arrived with
  APLSV in 1973).
- **What an 029 punches.** Letters, digits, blank and the 029's
  specials: `& - / . < ( + | ! $ * ) ; ¬ , % _ > ? : # @ ' = "` and
  the cent sign. No `[ ]`, no `\`, no `^`. So indexing, scan and
  anything else that needs a character the 029 lacks must have its
  own `$` mnemonic or is out; `u74-sources` decides each, and
  `u74-keypunch`'s keyboard has only the 029's keys, the card code of
  each from ibm-1130-rs's `punch-card-core`.
- **The system commands.** `)CLEAR`, `)VARS`, `)FNS`, `)WSID`,
  `)SAVE`, `)LOAD`, `)ERASE`, `)OFF`, as APL\360's.
- **The printout.** Each card listed with its sequence number, the
  results in APL glyphs as the 1110's printer could not show them --
  the demo shows both, the card as punched and the line in glyphs --
  and errors in APL\360's words with the card and column.
- **The first demo deck,** from the notes: a 2 by 2 system solved
  with domino, `A $AL 2 2 $RH 2 1 1 3`, `B $AL 5 10`, `X $AL B $DM A`,
  `$QD $AL X`, printing `1 3`.

### Owner direction (2026-11-24) and `u74-sources`' decisions

The owner: "UMD (or our simulation of it) does not have disk storage,
workspaces, )COMMANDS per se. It has decks of APL source code to
construct the current workspace for a batch run." And: the APL
keyboard does not apply to U; input is the keypunch's virtual
keyboard and the computer's keyboard.

`docs/mode-u.md` records the rest. In short: Minker's history (p. 38)
is the one primary source, and says Hagerty's print bar printed APL
characters, so the listing shows glyphs beside each card as punched;
the language is (A)'s, without execute, format or shared variables; a
card is one statement, no continuation; the notes' `$` names kept,
NAND and NOR put on the right glyphs, and ours added for `[ ] \ ⌿ ⍀ ⊖
⊥ ⊤ ⍋ ⍒ ∆`; `¬` punched means `~`; no `)` commands, so no `)OFF`;
`$DL` cards define a function, no editing; `⎕` and `⍞` read the next
card; an error is listed with its card and the run goes on.


## Owner direction (2026-11-27): (E) '85, APL2 on the 3279G

The owner: "start planning for the 3279G APL2 (R2) demo. maybe we can
call this E'85. We will need to implement the APL2 features to match
what IBM documentation says (not what gnu-apl does)."

So the letter reserved for the 3279G is used: **E '85**, modeled on
IBM APL2 Release 2 as seen on an IBM 3279 color graphics display.
This supersedes, for (E) only, the non-goal "Not APL2" above; (A) to
(D) and (U) stay flat, and nothing done for (E) may move them --
reg-rs is the proof, as it was for (B).

What governs it:

- **IBM's documentation is the source**, chiefly the APL2 Language
  Reference of the release, and nothing is taken from GNU APL's
  behavior or code. Where IBM's manuals are silent the gap is named
  in `docs/mode-e.md` and the choice labeled as ours, as for (B) to
  (D). Release 2 is the target; what it added over Release 1 is
  established from IBM's own documents and dated.
- **Sources first.** A first step, `e85-sources`, finds what IBM
  documentation is online (a background search was begun the same
  day; it lists, it does not download), reads it with the owner's
  leave to download, and writes `docs/mode-e.md`: the language
  (nested arrays, each, enclose and disclose, pick, first, depth,
  match, find, the axis and bracket rules, selective assignment,
  strand notation, the system functions and variables of the
  release), the system commands, the 3279's screen and keyboard, and
  what of the graphics (GDDM through an auxiliary processor) the demo
  can show.
- **Nested arrays are a new value model,** not an extension of the
  flat one. Per "expand, don't squeeze", (E) gets its own crates
  (`components/e85/`) for the nested value, its primitives and its
  operators. (Amended 2026-11-28, below: (E) is a separate
  implementation and the shared core is not edited for it.)

What the first search found (2026-11-27; listings and catalog pages
only, nothing downloaded):

- **Release 2's own Language Reference is not online**, nor Release
  1's (SH20-9227-0 and -1), nor the System Services Reference of the
  time (SH20-9218). The nearest is the 1994 Language Reference,
  SH21-1061-01 (Version 2), with the 1994 Migration Guide
  (SH21-1069-01), which says how the language changed between
  releases. Both are on bitsavers, `ibm/apl/APL2/`.
- **Of the period:** *An Introduction to APL2*, SH20-9229-1, December
  1985, for Release 2 (bitsavers, 12 MB); the APL2 Reference Card,
  December 1985 (Internet Archive); *An Overview of APL2*,
  GG24-1627-0, September 1985 (Release 1), and IBM technical reports
  of 1984-86 on APL2's principles, syntax and migration (Computer
  History Museum's software preservation site); *APL2 at a Glance*
  (1988).
- **The 3279:** *3270 Color and Programmed Symbols*, GA33-3056-0
  (1979), and the 3270 data stream reference (1981) are on bitsavers;
  the 3279's description is not. Nothing of the period on APL2's GDDM
  processor (AP 126) or GRAPHPAK was found; the later System Services
  Reference describes AP 126.
- **Dates:** Release 1 in 1984 by several secondary sources; Release
  2's manual is dated December 1985, so late 1985, inferred, not an
  announcement date. No announcement letter was found.

So `e85-sources` reads the December 1985 Introduction as the
Release 2 source of record, checks each feature against the 1994
Language Reference and Migration Guide, and labels anything taken
only from the later manual as such in `docs/mode-e.md`. Each download
is asked for first.

Owner, 2026-11-28: "I'd like to see E'85 sooner than some of the
other planned items." So (E) comes before the unscheduled work
(APL\1130, the doc tooling, the rest), and its page goes live early:
after the sources, the mode and the nested values, `e85-demo` puts
(E) on a 3279G page with the timeline linking it, and the steps after
it are updates to a page already live -- as (U)'s keypunch was.

Steps, to be confirmed once `e85-sources` reports (each TDD, with
reg-rs samples in (E)): `e85-sources`; `e85-mode` (the letter, the
CLI's `--mode 85`, workspaces named for (E)); `e85-nested-values`;
`e85-demo` (the page on the owner's 3279G picture, the timeline's
link live); `e85-structural` (enclose, disclose, first, pick, depth, match,
strands); `e85-operators` (each, the APL2 operator rules,
derived functions); `e85-selective` (selective assignment, the
remaining primitives the manual lists); `e85-system` (the release's
system functions, variables and commands).

Owner, 2026-11-28: "you can make a separate implementation for APL2,
possibly reusing some shared code, but copying it okay for a first
pass. Do not risk changes to a-d and u." So (E) is its own
interpreter, not a fifth profile on the shared core:

- **A separate component,** `components/e85/`, with its own nested
  value, lexer, parser, evaluator, display and session. Code from the
  shared core is copied in where it serves and changed there freely;
  depending on a shared crate unchanged is allowed, editing one for
  (E) is not.
- **The shared core and the A-D and U crates are not edited** by any
  (E) step. Where (E) must be reached from the outside -- the CLI's
  mode switch, the pages' timeline -- the change is a dispatch to the
  (E) component and nothing more, and reg-rs, run unrebased, proves
  every other mode unmoved. A step that needs anything more in shared
  code stops and asks.
- **Folding back later is optional.** Duplicated code is accepted for
  the first pass; whether any of it is shared again afterwards is a
  later decision, made only if it puts no flat mode at risk.

Owner, 2026-11-29, on graphics: "we want to create a demo that was
actually possible with APL2 on a 3279G", and then "We want to create
our own equivalent to the GRAPHPAK workspace (a demonstratable
subset)". So (E) gets a plotting workspace of our own, written in
APL2 as defined functions, modeled on what IBM's GRAPHPAK manual
describes and copying none of its code: line graphs (PLOT, VS, AND),
titles and axis labels, bar and pie charts, colors, the scaling
viewport and window as global variables, VIEW between the session and
the graph. It reaches the screen the way GRAPHPAK did, through shared
variables with auxiliary processor 126, which (E) provides as a
processor drawing on the page's 3279 graphics field (32 by 80, Model
3, eight colors). The GDDM call codes not given in IBM's manuals are
ours, and labeled so in `docs/mode-e.md`. The owner also noted
having used APL2 in the mid-1990s and asked whether (E) should be
'95; settled below.

## Owner direction (2026-11-29): (E) '95, GRAPHS, and the timeline

The owner: "1. E'95 -- update the timeline: (1st add 1962 APL paper;
change the 1985 (or 84?) to mention public availability of APL2, and
then move E'95 to 1995 on the timeline); 2. GRAPHS".

- **(E) is E '95:** APL2 Version 2 as the owner used it in the
  mid-1990s, on a 3279 Model 3 under VM/CMS. This supersedes the '85
  naming above; the letter stays E. The 1994 manuals become the source
  of record -- the Language Reference (SH21-1061-01), the System
  Services Reference (SH21-1054-01), Using the Supplied Routines
  (SH21-1056-01), the Migration Guide -- with GRAPHPAK's guide for
  the plotting workspace and the 1985 Introduction as background.
  What Version 2 has, the diamond among it, is in scope; anything
  taken from a manual later than 1995 is labeled so.
- **The timeline:** Iverson's *A Programming Language* (1962) is
  added; 1984's APL2 note says it went on sale, as an IBM Program
  Product; and the 3279 picture moves from 1985 to 1995, as APL2
  Version 2.
- **GRAPHS** is the name of (E)'s plotting workspace, our own
  equivalent of a demonstrable subset of GRAPHPAK, in library 2:
  `)LOAD 2 GRAPHS`.

Steps, renamed from `e85-` to `e95-`, with the graphics after the
first page: `e95-sources` (the step under way); `e95-mode` (the
separate component, `components/e95/`, with flat APL2 copied in and
the CLI's dispatch); `e95-nested-values`; `e95-demo` (the first live
page and the timeline's link); `e95-ap126` (auxiliary processor 126
drawing on the page's 3279 graphics field); `e95-graphs` (GRAPHS:
PLOT, VS, AND, TITLE, axis labels, CHART, PIECHART, USE, the
viewport and window variables, VIEW, RESTORE, ERASE);
`e95-structural`; `e95-operators`; `e95-defined-operators` (split
from `e95-operators`, 2026-12-13); `e95-selective`; `e95-complex` (complex numbers, their arithmetic, powers and logarithms, and the circle functions, split from `e95-selective`, 2026-12-14); `e95-scalar-rest` (floor, ceiling, residue, factorial and binomial on complex numbers, and decode and encode with them, split from `e95-complex`, 2026-12-16; APL2's and and or are Boolean only, so there is no GCD or LCM to extend); `e95-partition` (partition, with and without an axis, found missing in that step's survey of [LR] chapter 5); `e95-complex-matrix` (matrix divide and inverse on complex numbers, from the same survey); `e95-system` (which owns execute and format, monadic and dyadic, also found missing). On 2026-12-20 `e95-system` was split by what depends on what, as it was too large for one step: `e95-execute-format` (execute and monadic format; the system functions that execute, `⎕EA`, `⎕EC` and `⎕FX`, need it), `e95-format-dyadic` (format by specification and by example, with `⎕FC`), `e95-sysvars` (the system variables) and `e95-sysfns` (the system functions, with the state indicator and its commands).

## Owner direction (2026-11-30): sw-apl2, a CLI of its own for (E)

The owner: "goal: to be able to have an sw-apl2 CLI that runs in a
terminal, with optional TUI, so sw-apl CLI has modes A-D, and
sw-apl2 has one mode, E."

- **Two binaries.** `sw-apl` keeps the modes it has, (A) to (D) and
  the punched-card (U), and gains no (E): its code is not touched for
  (E), not even to dispatch. `sw-apl2` is (E)'s own binary, built in
  `components/e95/`, with one mode and no `--mode`: a terminal
  session, line by line like `sw-apl`'s, and batch with `-f FILE`.
- **An optional TUI.** `sw-apl2 --tui` shows the session full screen
  in the terminal, as the 3279 Model 3 showed it: 32 rows of 80, its
  colors, the input line at the bottom. It is a step of its own,
  `e95-tui`, after the first live page.
- **reg-rs** runs (E)'s samples with `sw-apl2 -f`: a sample whose
  first line is `⍝!MODES (E)` is (E)'s.
- **The shared crates are used unchanged where they serve.** (E)
  calls the core's primitives (`apl-prims`), number formatting and
  scalar functions through a bridge on its simple arrays, and does
  in its own crates what APL2 does differently -- its parser, its
  nested value, its display. Nothing shared is edited.

So `e85-mode` becomes the skeleton of that component (its session,
the CLI's dispatch, clear-workspace defaults and the command set),
and `e85-nested-values` builds its value model and display inside it.

## Owner direction (2026-12-23): (U)'s printer, with or without the APL print bar

Running a deck in (U), the owner asked whether UMD APL would have
printed the glyph echo at all, or only Latin characters. Minker says
Hagerty's print bar printed APL characters and UNIVAC offered it to
every customer; not every site bought it. Owner: "add a setting to
allow/disallow APL glyphs. could be a checkbox to the top right of
the keyboard: [x] Printer with APL characters -- selected by
default, Supresses the APL glyphs in printout when unchecked".

- **`u74-print-bar`**, inserted after `machines-refresh`: the run
  takes a printer, with the APL print bar (as now, the default) or
  without. Without it the listing has no glyph echo (the card as
  punched is the statement), an error shows the card's statement as
  punched with the caret under its column, and any character the 029
  cannot punch prints as its `$` spelling (the 029's `¬` for `~`).
  The deck page's checkbox, at the keyboard's top right, chooses it
  and is remembered.
- `machines-refresh` closes after its 3D views, thumbnails and the
  2741 and 029 fixes; its second part, (C)'s monitor and (D)'s desk
  rendered again from the new models, is its own step,
  `machines-2d-frames`, after `u74-print-bar`.

## Owner direction (2026-12-23): the machines refreshed from console-3D

"look at the updated models in ../console-3D and replace your 3D
models with the newer more correct ones", then "so for each
thumbnail and each 2D and 3D view in each APL demo, use the updated
model". console-3D published new GLBs (`docs/live/`) and renders
(`images/*-render.png`) on 2026-12-23 for the 2741, 029, TRS-80, PC
with both displays and 3279; the 5100 (s5100-3D) is unchanged.

- **`machines-refresh`**, inserted before `e95-sysvars`, in two
  pushes so the timeline and the 3D views can be seen first:
  1. The 3D views of (A), (C), (D), (E) and (U) load the new GLBs,
     checked for the node and screen names each page reads; the
     timeline and README thumbnails are the new renders.
  2. The 2D views that are renders, (C)'s monitor and (D)'s desk,
     are rendered again from the new models, with the screens'
     glass measured again.
- In `e95-sysvars` (2026-12-23), `⎕EM`, `⎕ET`, `⎕L`, `⎕R` and
  `⎕LC` describe the state indicator's top line, which (E) has not
  got, and `⎕PR` acts only on `⍞` input, which (E) has not got
  either. They move to two steps after it: `e95-state-indicator`
  (suspension, `)SI`, `)SINL`, `)SIS`, `)RESET`, resuming with a
  branch, and those five variables) and `e95-quad-input` (`⎕` and
  `⍞` input, with `⎕PR`).

## Owner direction (2026-12-17): C's output, paced and held

Owner: in the C '80 demo, `)LOAD 1 BIRDS` then `DESCRIBE` scrolls off
the 16-line screen with no way back. The APL80 manual's answer is to
hold the space bar to freeze printed output and to press BREAK to
stop; the owner adds the TRS-80's Shift-@, which pauses until another
key is pressed. Decided:

1. **Slower.** C's screen prints a line at a time at a pace a reader
   can catch, not all at once.
2. **Held and paused.** Holding the space bar freezes the printing
   until it is let go (APL80's manual); Shift-@ pauses it until another
   key is pressed (the TRS-80's). The on-screen board has a key for
   each, and BREAK.
3. **BREAK stops it.** Escape, or the board's BREAK, drops what is
   still to print and stops a running function, as BREAK did.
4. **DESCRIBE pages.** A C workspace's DESCRIBE longer than the screen
   shows a screenful, then waits with PRESS ENTER TO CONTINUE.
5. **"THIS APL", not APL\360.** C's BIRDS talks about the APL it runs
   in; it said APL/360, copied from A's.

No scroll-back: APL80 had none.

## Owner direction (2026-12-15): every demo starts in 3D

The owner, finding (E)'s page opening on its screen with the 3D view
behind a button: "yes, they should all start in 3D, consistently".
(A) and (C) open in 3D, and (B) does with `b75-3d`; (U) and (E) open
on their 2D card and screen.

- **`opens-3d`**, inserted after `b75-3d`: (U)'s card and (E)'s
  screen open in 3D as the others do, 2D remembered when chosen;
  check-pages checks every demo's first view is 3D.

## Owner direction (2026-12-14, night): every machine in 3D, ambient occlusion baked

console-3D baked ambient occlusion into the 2741 again (sharper), the
029 and the 3279; s5100-3D baked it into its clean 5100; console-3D
has the TRS-80 and the PC with both displays as models too. The
owner: "we need to update the currently static 3D views with
interactive zoomable views, with presets like "CLOSEUP, HALF, FULL,
2D, +, -" right? may need work done in s5100-3D for its model".

- **`machines-ao`**: the 2741, 029 and 3279 GLBs replaced by
  console-3D's baked ones; every page that copies a material carries
  its `aoMap` across (the 029's unlit copy). The views' presets read
  the same everywhere: Closeup, Half, Full, then 2D, + and −; (A)'s
  Whole becomes Full.
- **`b75-3d`**, **`c80-3d`**, **`d83-3d`**: (B), (C) and (D), which
  show still renders, get three.js views of the owner's models, the
  5100 from s5100-3D and the TRS-80 and the PC from console-3D, with
  the same presets and the session's screen drawn on the model's
  screen, as (E)'s 3279 does. Work a model needs (a named screen
  surface, node names) is asked of its repository, not done here.

## Owner direction (2026-12-14, evening): the demos' pictures in the README

"can we update the README.md to show thumbnails of the 3D images for
each demo as appropriate?"

- **`readme-thumbnails`**, inserted after `footer-closeup`: under Try
  it, a table of the six live demos, each with the render the
  timeline shows for it (the owner's own, `pages/machines/`), linking
  to that demo's mode on the site.
- Then: "the README should make the logo smaller, lead with a
  screenshot of the APL timeline and a link to it." The logo drops to
  96 pixels; under the title, a screenshot of the timeline links to
  the site.

## Owner direction (2026-12-14, later): the X_eTaL footer, and Closeup

"so can we have a footer like other ../../softwarewrighter/X_eTaL*
demos: copyright, license, repo link, "build(<host> <short-sha>
<timestamp>)" and change the "Close" button to "Closeup""; then: "the
buttons at the top right still say "Close Half Whole + -" but s/b:
"Closeup Half Whole + -"".

- **`footer-closeup`**, inserted after `a70-shading`: the demo's and
  the landing page's footers read as console-3D's and the X_eTaL
  pages' do: "Copyright (c) 2026 Michael A. Wright", "MIT License"
  linking the LICENSE, "GitHub" linking the repository, the page's
  own links, and last `build(<host> <short-sha> <yyyymmddThhmm>)`,
  UTC, from build-info.json. (A)'s first view button reads Closeup.

## Owner direction (2026-12-14): A '70's 2741, baked and lit

console-3D baked ambient occlusion into the 2741's model (its commit
e943831): every material carries a glTF occlusion texture on a second
UV set, and its preview page compares four shadings. The owner: "can
we update the live demo for A'70 to have the baked model and lighting
buttons?"

- **`a70-shading`**, inserted after `e95-defined-operators`: (A)'s 3D
  view loads the baked 2741 and offers the preview's four shadings as
  buttons, Flat (as it was), Flat with the baked AO, Lit, and Lit
  with the baked AO, remembered like the view's other choices. Lit
  keeps the model's own materials, with a room environment, one key
  light and filmic tone mapping. The rig, the sheet and the printing
  are unchanged.

## Owner direction (2026-12-11): the Pages deploy in two jobs

The deploy of step 052 failed four times running: the workflow's one
job uploads `pages/` as an artifact, the upload is finalized, and a
second later the deploy step finds no artifact of that name. GitHub
reported no incident. Asked whether to split the workflow, the owner
answered "y".

- **`pages-deploy-split`**, inserted after `e95-keys`: the workflow
  uploads in one job and deploys in another that needs it, as
  GitHub's own Pages template does, so the artifact is listed before
  it is asked for. Nothing is built in CI; the site is still the
  committed `pages/`, byte for byte.

## Owner direction (2026-12-05): returning from the graphics, and E's commands

"some issues: )WSID works )LIBS and )LIB fail. After running sine wave
demo (which shows a graphic as expected) other drop down selections
have no visible effect. I cannot run life in 2D or 3D (after graphics
demo). How to exit, reset? Why doesn't this demo have )LIBS and other
commands like the APL\360 or APLSV demos do?"

- **Returning from the graphics** (`e95-graphics-return`, inserted
  before workspaces): a Try example or a palette character chosen
  while AP 126's picture is up returns to the session first, so the
  line is there to enter; a hint under the screen says a key, a click
  or a Try example returns. The help says `)CLEAR` starts over.
- **E's commands:** `e95-workspaces` brings `)SAVE`, `)LOAD`, `)COPY`,
  `)LIB`, `)DROP` with libraries 1 and 2, and with them `)LIBS` and
  `)HELP`, sw-apl's own commands, as (A) to (D) have them, answered in
  APL2's terms.
- **`)DIALECT`** too (owner, 2026-12-05: "go; and include )DIALECT"):
  `)DIALECT` answers `(E) '95`, as (A) to (D) answer theirs.
- **The palette** has every character APL2 reads: the del was missing
  (owner: "the symbols list seems incomplete, missing ∇ for example").
  Fixed with the workspaces step, and a page check keeps it whole.
- **E's keys** (`e95-keys`, inserted after workspaces; owner: "where
  is Alt+G documented and what are all the other keys that have
  Alt+<?> versions?", then "yes, insert e95-keys after 051"): the E
  page and `sw-apl2 --tui` take the 2741's typeball keymap, which has
  no key for most of APL2's characters (`⍟ ⌽ ⊖ ⍉ ⍋ ⍒ ⌹ ⍎ ⍕ ≡ ⍷ ⍲ ⍱
  ⌿ ⍀ ⍞ ⍝ ⋄ ⍙`), and the page reads every number and punctuation key
  as its shifted one, so `×` and `→` cannot be reached. E gets a
  layout of its own covering every character APL2 reads, the second
  layer on Alt with Shift, in components/e95 only; the page and the
  terminal take it alike; the page's help shows every key, and
  `docs/glyph-entry.md` gives the table.

## Owner direction (2026-12-04): the 3279 in 3D, after defined functions

"look at ../../softwarewrighter/console-3D for today's work on 3279G",
then "record it and insert the step after 048".

- **The model** is the owner's (console-3D, MIT), as the 2741's is: a
  Blender build of `build_3279` through `make-ibm3279.xtl` to
  `ibm3279.glb` (about 350 KB, 6,902 triangles, 20 meshes) -- the
  display with its rounded cabinet, pedestal and convex color CRT,
  and the sculpted keyboard. It is copied into `pages/machines/` as
  `3279.glb`, as `2741.glb` was.
- **The screen is live.** The CRT's material ("3279 graphics screen")
  is UV mapped and emissive; the page draws the session's 32 rows of
  80, in the 3279's colors, and AP 126's picture when one is shown,
  into a canvas that is the CRT's texture, as the 2741's paper is.
- **2D and 3D views** on `apl2.html`: the flat screen as it is, and
  the 3279 in three.js (r170, as console-3D vendors it), typing at
  either. The keys have no legends in the model and stay plain.
- **The step** `e95-console-3d` goes right after `e95-defined`, before
  workspaces and GRAPHS: it is independent of both and gives the live
  demo its 3D console sooner.

## Owner direction (2026-12-03): the legend's APL2 year, and what GRAPHS needs first

"the timeline header mentions 1990 APL2 -- should it say 1995?"

- **The legend** of the owner's APL years says 1995 APL2, as the E'95
  entry does: the owner used APL2 Version 2 in the mid-1990s.
- **GRAPHS needs defined functions and workspaces,** which (E) has not
  got: `e95-graphs` is "written as APL2 defined functions" and is
  loaded with `)LOAD 2 GRAPHS`. Two steps go before it:
  - `e95-defined`: defined functions as APL2 has them -- the header
    with its result, arguments and locals, every function ambivalent,
    labels (the last of duplicates counts), branching, `∇` definition
    in the line editor, `⎕FX` and `⎕CR`, `⎕NC`, `)FNS`, and errors in
    a function reported with its name and line.
  - `e95-workspaces`: `)SAVE`, `)LOAD`, `)COPY`, `)LIB`, `)DROP` and
    `)WSID` with libraries 1 and 2, library 2 holding the supplied
    workspaces; the time stamps as [Intro] prints them; on the page,
    library 2 shipped with it and library 1 kept in the browser.

## Owner direction (2026-09-29): the documents, checked against the code

"Is the README up-to-date? Scan documents for stale info or
'planned' work that is actually done." Found, each checked against
the code or a test:

- **Interrupting** is described as unable to stop one long statement
  (parity.md, session.md) and as not reaching a running statement
  over the service (parity.md). Both work and are tested
  (`attention_stops_one_long_statement`, the socket and WebSocket
  ATTN tests).
- **architecture.md**'s crate tree predates about 25 crates and
  names one that does not exist (`apl-error`); its library 1 line
  lacks LEARN and TTTML. Regenerate it from each crate's own
  description.
- **mode-b.md**: "Step 005 must write the settings" as directives
  (every workspace already does), and decision 5's "Step 014 changes
  them" (done); the decisions list should say what was decided.
- **prd.md**: domino "in a later phase" and a browser build "via Yew
  and Trunk" -- domino is done, and the browser build is wasm-pack
  and plain JavaScript.
- **terminal.md** and the service's terminal page: the page's
  keyboard and overstrikes "not implemented yet" / "come later" --
  true that it has none, but nothing plans them: say it present
  tense, and point at aplterm and the browser demo.
- **README**: the recipes lack `just publish`, `just literate`,
  `just check-literate` and `just test-emacs`; the layout lacks
  `docs/literate/`, `docs/emacs/` and `pages/literate/`; What works
  does not say the demo runs offline.

## Owner direction (2026-09-25): literate APL, with Org Babel

"I want to add a literate programming example using an Emacs org-mode
document with babel. So first we need to implement ob-sw-apl and use
it in some worked examples. The footer in the live-demo should link
to an index page with several .org files published as html with
color syntax htmlize." The worked examples: BIRDS, its (B) '75
version, and TTTML, annotated in WEB/weave style. The model is the
sw-ml-study demos' literate documents (demo-decision-model): colors
from htmlize faces set in the document's HTML head, a nav bar, and a
gate that the tangled code equals the committed files.

Design, the defaults the steps take:

- **`ob-sw-apl`** (`docs/emacs/ob-sw-apl.el`, beside the input
  method), with a small major mode `sw-apl-mode`
  (`docs/emacs/sw-apl-mode.el`) whose font-lock faces are
  what htmlize colors: primitives, system names and commands,
  numbers, strings, comments, the del. A source block runs through
  `sw-apl --no-echo` in batch; `:mode 70` or `:mode 75` chooses the
  mode (default 75); `:session` is not supported. ERT tests under
  `emacs --batch`, as a just recipe that is skipped where there is
  no Emacs.
- **The documents** live in `docs/literate/`. Each is WEB in spirit:
  prose and code in the order a reader understands, and the code
  tangles to the shipped workspace file, byte for byte -- BIRDS to
  `ws/lib1/BIRDS.b-75.apl.ws`, TTTML to `ws/lib1/TTTML.b-75.apl.ws`.
  Runnable examples are blocks with recorded results, which a gate
  re-runs.
- **Published** by `emacs --batch` export with htmlize (css classes),
  into `pages/literate/` with an index page; the demo's footer links
  to it. The HTML is committed, as the pages are, and a gate checks
  it equals a fresh export where Emacs is present.

Order: `ob-sw-apl` and the mode; then BIRDS with the export, the index
and the footer link, so the link lands with the first document; then
TTTML. They come before the steps still carried (the base-conversion
sample, the offline shell, the host-clock flag).

## Owner direction (2026-09-22): TTTML, a machine that learns tic-tac-toe

A new library 1 workspace for (B) '75, `TTTML`: the machine plays
tic-tac-toe against itself, learns from the games, and then plays a
person with what it learned. It shows that a 1975 desktop APL could
do a small piece of machine learning, in array code.

`learn-tic-tac-toe-strategy.md` explains the method in full: how it
learns, and how it fits in 64 KB, with the prototype's listing.

**The owner's starting point** was an AI chat's answer, saved
untracked as `docs/research.txt` (not ours, so never committed or
quoted; see `docs/citations.md` if anything from it is used). It
proposed tabular Q-learning: a table of 3*9 states by 9 moves, filled
by self-play with an epsilon-greedy choice and a Bellman update. It
was checked in (B) on 2026-09-22, and does not run as written:

- `⋄`, `⊃` and underscores in names are not in the 5100's APL (each
  is a CHARACTER ERROR), and `⍏` is not a glyph at all.
- `(3*9) 9⍴0` puts a parenthesised value in a strand, a SYNTAX ERROR
  in APL\360 and the 5100.
- `(?1000)÷1000<EPS` divides by the comparison, so it is a DOMAIN
  ERROR every time, not an exploration test.
- The greedy move takes the first of `⍋`, the lowest value, not the
  highest.
- The update adds the opponent's best next value to the mover's
  reward. With one table for both players that teaches the wrong
  thing: in a two-player game it must be the mover's own next
  position, or the opponent's value negated.
- The table is 177,147 numbers, about 1.4 MB: WS FULL in sw-apl's
  default 1 MB workspace, and far beyond a 5110, whose memory went
  up to 64 KB.

**What to build instead**, prototyped in (B) on 2026-09-22 and found
to work. It follows Sutton and Barto's tic-tac-toe example, not
Q-learning:

- One value per position after a move (an "afterstate"), from the
  point of view of the player who made it: 1 won, 0 lost, 0.5 draw.
  The machine chooses the move whose afterstate is worth the most.
- A position is keyed by its base-3 code, `3⊥S+1`, made canonical
  under the board's 8 symmetries: the least of the 8 codes, all
  computed at once from an 8 by 9 permutation matrix. The table is
  two vectors, `KEYS` and `VALS`, grown as positions are met and
  searched with `⍳`. Self-play meets about 750 positions, so the
  whole "model" is about 1,500 numbers (roughly 12 KB), well inside
  a 5110-sized workspace.
- The candidate afterstates of a move are one matrix,
  `T+TURN×P∘.=⍳9`, valued in one lookup. A win is found by
  `WL+.×S`, with `WL` the 8 lines of the board as an 8 by 9 matrix.
- After each game the values are backed up from the end: each
  afterstate moves a step (0.2) towards the mover's next afterstate,
  or towards the result. Exploration is a random move one time in
  ten.
- In the prototype, 6,000 self-play games took about 10 seconds
  natively. The learned player then lost none of 500 games against a
  random player as X, and none of 500 as O, and greedy self-play
  drew.

**Swapping the model to tape is not needed.** The owner asked
whether the 5100's tape could hold the model to stay within 64 KB.
The table above is about 12 KB, so it fits in the workspace, and
`)SAVE` keeps it with the workspace, as a 5110 kept a saved
workspace on tape or diskette. Programs reached a 5100's tape files
through shared variables, which sw-apl does not have
(`mode-b.md`, decision 2). If a later model outgrows the workspace,
that is the time to decide on shared variables.

**The workspace.** Its modes line is `(B)`: it uses `⎕RL` to seed
the learning, and names like `⎕WA` to show the model's size. It
ships trained, so that `PLAY` works at once, with `TRAIN N` to learn
again from nothing and a `DESCRIBE`. Names are APL names (no
underscores), there are no diamonds, and every line fits the 5110's
64-column screen where it can. A browser session is slower than the
CLI, so `TRAIN` reports its progress. A sample pins training with a
fixed `⎕RL` and a game against the learned table; `samples/README.md`
and `workspaces.md` list the workspace. It goes after library 1 for
(B), which it needs.

## Owner direction (2026-09-20, third): a demo that fits a phone

The owner opened the demo on a simulated phone in Chrome and found
the page unusable there. The footer prose -- what the interpreter is,
where a saved workspace goes, the whole of how the keyboard works --
runs to a dozen lines and takes more of a phone screen than the
transcript does. The paper is squeezed into the top third and the
line being typed is pushed off the bottom.

The text is not wrong, it is in the wrong place. A first-time reader
needs it; a reader who has come back needs the transcript. So it
belongs behind something asked for -- a help dialog, or links that
open one -- and the page itself should be paper, prompt, and as
little else as will do. What stays visible is what a reader cannot
work without and cannot get back: that nothing leaves the browser is
a claim worth keeping in sight, and the license and the keyboard
picture's attribution have to be reachable wherever they are put.

The owner also wants the demo installable as a PWA, and points at
`sw-fun/suduko` for how: a `manifest.json` with names, colors,
scope and icons, the `apple-mobile-web-app-*` meta tags, a viewport
with `viewport-fit=cover`, and a service worker that caches the
shell so the page opens offline.

That last part needs care rather than copying. sw-apl's service
worker exists for one reason -- adding the two headers
`SharedArrayBuffer` needs -- and deliberately caches nothing. The
bundle-version step built the page's freshness on exactly that: only
`index.html` is fetched fresh and everything below is stamped from
`version.txt`. A cache-first service worker dropped on top of that
would re-create the bug that step fixed, with a stale shell that no
reload evicts. Caching and the version stamp have to be designed
together, and `just check-pages` is where the answer is proved: its
three cases already fail when the page, the worker and the bundle
drift apart.

Offline is also a claim about the interpreter, not just the shell.
The session is WebAssembly and local storage; there is nothing to
reach for. An installed sw-apl should run with the network off, and
that is worth saying on the page rather than leaving a reader to
discover it.

Order: the layout first, because it is what makes the page usable at
all and it does not depend on anything; then the manifest and icons;
then offline caching, last, because it is the part that can break
what is already working.

## Owner decisions (2026-09-16)

Answers to the questions raised at bootstrap, now policy:

1. Unicode acceptance is strict and documented exactly in
   `language.md` ("Accepted Unicode"): outside quotes and comments
   only the code points in `glyphs.txt` plus printable ASCII and
   space are valid; anything else, including Greek lookalikes and
   control characters, is CHARACTER ERROR naming the code point.
   Invalid UTF-8 in a file or on stdin is reported as CHARACTER
   ERROR with the byte offset, never a crash.
2. (Superseded by 5.) Execute and format were to stay in Phase 5.
3. Workspace libraries: numbered libraries map to directories via
   a config file (APL\360 `)LOAD 1 NAME` form) and plain paths
   also work.
4. Markdown: README.md and other top-level markdown stay ASCII;
   `docs/*.md` may use glyphs; README links to docs. If GitHub
   turns out not to render APL glyphs in `docs/*.md`, switch those
   files to Org. Later tooling (not scheduled yet): `ob-sw-apl`
   for literate Org/PDF/HTML with glyphs, and vhs tapes of the
   CLI to embed as images and animations in the ASCII README.
5. Pure APL\360 (2026-09-16, later the same day): the APLSV quad
   system variables and functions are out. I-beam functions
   provide the system interface; `)ORIGIN`, `)DIGITS`, `)WIDTH`
   are the settings and reply `WAS n`; the comparison fuzz is
   fixed; the random link is workspace state saved with the
   workspace; execute and format are gone. Quad and quote-quad
   input/output stay, as in APL\360.

## Owner decision (2026-09-19): cap and cup are reserved characters

Researched and settled by the owner. `∩` and `∪` were on the IBM
2741 typing element and on the 51xx keyboards, and were carried
forward through APLSV for workspace compatibility, but in neither
APL\360 nor APLSV were they primitive functions. `∩` existed so
that the lamp `⍝` could be struck from it and `○`; `∪` was reserved
and struck into nothing. Minimum and maximum, floor and ceiling,
were `⌊` and `⌈` throughout, as they still are. They became
primitives only in IBM APL2 (1984): dyadic `∩` intersection,
monadic `∪` unique, dyadic `∪` union.

Found 2026-09-20 while reading the keymap out of the 2741 keyboard
picture: it is not two glyphs but seven. `⍺` on A, `⍵` on W, `⊂` on
Z, `⊃` on X and `¨` on shifted 1 are all on the typeball and all
classified `[[later]]` in `data/glyphs.toml`, so all five earn the
same false "not APL\360". None of them is a function in APL\360,
none is a letter a name may use, and none is a part of any overstrike
-- unlike `∩`, which the lamp is struck from. What they can do is be
character data, which `docs/terminal.md` now says. The step below
covers all seven.

So sw-apl's `[[later]]` classification of the two is wrong on its
face -- a glyph a later APL *introduced* is not one the 2741 had --
and it contradicts sw-apl's own overstrike table, which strikes the
lamp from `∩`. They are characters of the APL\360 set with no
function meaning, which is what `_` already is here. Step
`008-cup-and-cap` carries this out; what it still has to decide
from the manuals is which error a legitimate character with no
meaning earns, and how the message should read, since
"(intersection, not APL\360)" states something false.

APL\360 has no set operations. Union, intersection, difference and
unique are written with membership and compression -- `(A∊B)/A`,
`A,(~B∊A)/B`, `(~A∊B)/A`, `((A⍳A)=⍳⍴A)/A` -- which is why `∊`
exists, and is the subject of the sample in step
`010-iota-one-element-vector`.

### Phase 9: literate and recorded docs (saga `doc-tooling`, unscheduled)

1. `vhs-tapes` -- vhs tape scripts under `docs/tapes/` rendering
   CLI sessions with glyph input and output to GIF/PNG for the
   README. First tape (`mvp.tape`) shipped with the core-mvp saga;
   re-record as features land. Known vhs limits: a typed left
   arrow becomes the cursor key and the clipboard is unavailable
   headless, so tapes avoid assignment until a workaround exists.
2. `ob-sw-apl` -- an Org Babel language for sw-apl so literate
   Org documents can execute APL blocks and export to PDF/HTML.
