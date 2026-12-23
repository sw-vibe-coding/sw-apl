# Parity checklist

This is the definition of done for the sw-apl CLI: one row per
feature, with its status in each mode and what pins it. sw-apl has
five modes: (A) '70, modeled on APL\360; (B) '75, modeled on the
APL of the IBM 5100 family (`mode-b.md`); (C) '80, modeled on APL80
for the TRS-80 (`mode-c.md`); (D) '83, modeled on IBM PC APL
(`ibm-pc-apl-plan.md`); and (U) '74, University of Maryland APL on
punched cards (`mode-u.md`). Each table has a column for (A) and
(B); (C), (D) and (U) have tables of their own. "done" means implemented and locked by a unit test or a reg-rs
transcript (`tests/reg-rs`, seeded from `samples/`); `--` means the
mode does not have the feature at all, and the other mode's column
says what it has instead where there is something. Update this file
in the same step that changes a row. Where the machine rather than
the language decided an answer -- the clock, the terminals, the
workspace size -- `emulation-policy.md` says what sw-apl does and
why.

Status: `done`, `part` (partly there; the note says what is
missing), `todo`. A row that is none of these -- something sw-apl
does not do and will not -- is not a row at all: it is under
**Restrictions** at the foot of this file, with the decision it
follows from.

There are **no** `todo` cells, in either column: everything is
`done` or `part`, and everything sw-apl will not do is a restriction
with a reason. The check, matching table cells and not this
sentence: `grep -c '^|.*| todo |' docs/parity.md` prints 0.

## How we will know we have parity

For (A) '70: we have no running APL\360 to compare against, so the
oracle is the IBM APL\360 User's Manual (1968, and its 1970 edition), with the
APL\360-OS/DOS manual of December 1970 for domino,
and the criterion is:

1. Every row below is `done` in the (A) column.
2. The worked examples in the manual, transcribed into
   `samples/manual-*.apl`, reproduce the printed output character
   for character (indent, spacing, high minus, error lines).
3. Every sample in `samples/` runs without an unimplemented reply; the error kind no longer exists.
4. Everything outside the APL\360 character set is CHARACTER
   ERROR, and the quad-named system variables of later APLs are
   SYNTAX ERROR (they are not in the language).
5. GNU APL, where the two languages agree, gives the same values
   for the shared subset (secondary oracle, not installed here yet).

Deliberately out of scope and never counted against parity: the
multi-user features (`)MSG`, `)OPR`, `)PORTS`, sign-on numbers,
`)CONTINUE HOLD`). They answer INCORRECT COMMAND, like any other
name the session does not know; `commands-reference.md` lists them
and says why each is absent.

For (B) '75 the oracle is the IBM 5110 APL Reference Manual, with
the 5100's and the APLSV manuals where it defers to them
(`mode-b.md` lists them, and what (B) adds, drops and changes). The
criterion is the same shape: every row `done` in the (B) column, and
its samples (76, 77, 78) reproducing the manual's behavior.

## Syntax and the session

| Feature | (A) '70 | (B) '75 | Pinned by |
| --- | --- | --- | --- |
| Numeric literals, high minus, E notation | done | done | lex tests, samples 01, 03 |
| Strands, names, lamp comments, parentheses | done | done | lex/parse tests, sample 21 |
| Right-to-left evaluation, long right scope | done | done | parse/eval tests, sample 01 |
| Assignment, variables | done | done | sample 02 |
| Quad output `⎕←` | done | done | session tests, sample 20 |
| Quad input `⎕`: prompts `⎕:`, evaluates the reply in the current environment, prompts again for a reply with no value | done | done | eval/cli tests, sample 57 |
| A reply to `⎕` that is not an answer: a system command runs and the request is made again (`)LOAD`, `)CLEAR`, `)OFF` and `)CONTINUE` give the request up); an error is reported and the request is made again, nothing left suspended; `⍞` takes either as characters | done | done | `quad_input_tests`, samples 85, 86 |
| Quote-quad `⍞`: reads characters without evaluating, and on the left writes with no line ending so a prompt and its answer share a line | done | done | eval/cli tests, sample 57 |
| A line `⍞←` left open carries across a statement boundary | done | done | `Reply` says its last line is unfinished and both shells honor it: the batch runner writes it without a newline and the reader prompts with it, as a terminal's carriage would sit there. Open-line tests, `tests/scripts/open-line.apl` |
| Character literals `'...'`, doubled quote, any Unicode inside | done | done | lex tests, samples 19, 20 |
| Bracket indexing `A[I;J]`, elided axes, index arrays of any rank | done | done | index tests, sample 48 |
| Indexed assignment with scalar extension | done | done | index tests, sample 48 |
| Branch `→`, labels as local constants, `→0`, branch off the end, empty branch, the `→LABEL×⍳COND` idiom | done | done | scan/eval/session tests, samples 50, 54 |
| Defined functions: del headers (`NAME`, `NAME B`, `A NAME B`, each with or without `R←`), locals, calls, the result at exit | done | done | eval/session tests, sample 53 |
| Definition mode: an opening `∇` collects body lines behind the `[n]` prompt until a closing `∇` | done | done | session/cli tests, sample 53 |
| Del editor: `[n]`, `[⎕]`, `[⎕n]` from line n on, `[n⎕]` line n alone (each then offering the last line shown, as the APL\360 and 5110 manuals say), `[∆n]`, fractional insert and renumber on close, header edit and rename `[0]`, reopen `∇NAME`, lock `⍫` to open or to close, either being enough, and `⍫NAME` reopening an unlocked function to lock it | done | done | session tests, locked tests, sample 55 |
| Line editing `[n⎕m]`, APL\360's slash line: the line displayed, marks from position m (`/` deletes, a digit K opens K blanks, a letter 5×R), the line displayed again and filled by position, the result taken as typed so a changed number moves it; `[0⎕m]` the header; DEFN ERROR for a line not there | done | in place instead: `[n⎕]` and `[n⎕m]` put the line in the input to edit, the 5110's way, in the CLI, aplterm, the demo and the service (a frame's `offer`) | apl-patch tests, editor and session line edit tests, link and terminal tests, check-pages 9g, sample 90 |
| Dynamic scoping, recursion | done | done | eval tests, samples 53, 54. A recursion with no branch to stop it reaches DEPTH ERROR |
| A local name hides a global function as well as a global variable, and gives it back on return; under a suspension `)FNS` and `)VARS` list the globals and `)SAVE` writes them | done | done | workspace and local names session tests, sample 79 |
| State indicator: suspension, pendent callers, resumption with `→`n, clearing with a bare `→` | done | done | call/session tests, sample 56 |
| Six-space prompt, batch echo | done | done | cli tests |
| `aplterm`, a 2741 terminal: key translation, overstrikes formed at the keyboard, circled display of underscored letters, composed Unicode lines on the wire | done | done | `components/term`: keyboard tests, display tests, and a PTY test that drives the real binary and checks what it shows and what it sends |
| The 2741 keyboard in a browser: the same keymap, the same overstrikes, the same cells, from the same crate compiled to WebAssembly | done | done | `components/web/crates/apl-board`: what a keystroke means is tested natively; the page itself is checked by driving a browser, where `"wsid` types `)WSID` and `○` Ctrl-`]` `*` composes `⍟` |
| The board per mode: (B) shares the 2741 layout, which the 5100 family kept, and adds a CMD mode of the 5110's key-front legends; each mode's Commands list holds only its commands | done | done | board tests, check-pages |
| A session with no service at all: the interpreter compiled to WebAssembly, running on a Web Worker, with `⎕`, `⍞` and the del editor reading through a shared channel | done | done | `components/web/crates/apl-wasm`: the channel layout is tested natively; the session itself is checked by driving the built page in a browser, since a worker and a `SharedArrayBuffer` have no native equivalent. `)SAVE` and `)LOAD` have no filesystem under them and report so |
| A local service: one session per connection, each with its own workspace, over a socket for `aplterm` and over a WebSocket for a browser. `⎕`, `⍞` and the del editor read from the terminal mid-statement | done | done | `components/web`: link, socket and browser tests, the last driving the real binary over HTTP and a WebSocket. ATTN from `aplterm` or the browser stops the running statement of that session and no other (socket and browser ATTN tests) |
| Executable `.apl` file: a leading `#!` line is the shell's and is not read as APL | done | done | reg-rs CLI tests, `tests/scripts/` |
| `)OFF` sign-off: time and date, connect time, processor time | done | done | session tests, sample 59 |
| Line editing with history (up arrow), Ctrl-C cancels a line, Ctrl-D signs off | done | done | manual (rustyline); tape |
| Interrupt a running statement: INTERRUPT, suspended, state indicator kept | done | done | call and attention tests: a loop of lines stops between two of them, and one long statement inside it, since the primitives poll for it (`attention_stops_one_long_statement`) |
| Error display: name, statement, caret | done | done | session tests |
| Error display inside functions: `FN[n]` heading the statement, caret aligned under it | done | done | session tests, sample 56 |
| `)WIDTH` wrapping with six-space continuation | done | -- (`⎕PW`) | display tests, sample 45 |
| `)DIGITS` precision, `)ORIGIN`, `WAS n` reply | done | -- (`⎕PP`, `⎕IO`) | session tests, sample 22 |
| Strict Unicode acceptance, CHARACTER ERROR with lookalike hint | done | done | lex, value, session tests |
| The 2741's characters with no meaning -- ∩ ∪ ⍺ ⍵ ⊂ ⊃ ¨ -- are character data in quotes and a SYNTAX ERROR elsewhere, not a CHARACTER ERROR | done | done | APL\360's Table 3.1 keeps CHARACTER ERROR for an illegitimate overstrike; the 5110 manual gives SYNTAX ERROR for a symbol that is no valid function. `[[reserved]]` in `data/glyphs.toml`; lex tests, sample 71 |
| Lexer: brackets, semicolon, colon, branch arrow, del, del-tilde, quote-quad, system command lines, strands, bracket balance | done | done | lex tests |
| Parser: axis brackets `f[k]`, compress vs reduce by context, SYNTAX ERROR carets, multiple assignments | done | done | parse tests |
| Axis brackets accepted only where APL\360 allows them (the seven forms); anywhere else a SYNTAX ERROR | done | done | session audit test; the set is generated from `data/glyphs.toml` |
| The axis in brackets may be a one-element array: the notes to the manual's Table 3.8 let one replace any scalar | done | done | join tests, sample 74 |
| Structural functions on scalars and empty arrays | done | done | session audit test |
| Mixed output `'TEXT';X;'MORE'` (semicolon list) | done | done | session tests, sample 46 |
| Invalid UTF-8 reported with byte offset, run continues | done | done | cli tests |

## Scalar functions

| Glyph | (A) '70 | (B) '75 | Notes |
| --- | --- | --- | --- |
| `+` | monadic, dyadic | monadic, dyadic |  |
| `-` | monadic, dyadic | monadic, dyadic |  |
| `×` | monadic, dyadic | monadic, dyadic |  |
| `÷` | monadic, dyadic | monadic, dyadic | 0÷0 is 1 |
| `⌈` | monadic, dyadic | monadic, dyadic | tolerant |
| `⌊` | monadic, dyadic | monadic, dyadic | tolerant |
| `\|` | monadic, dyadic | monadic, dyadic | tolerant residue |
| `*` | monadic, dyadic | monadic, dyadic |  |
| `⍟` | monadic, dyadic | monadic, dyadic | sample 47 |
| `○` | monadic, dyadic | monadic, dyadic | pi times; k from ¯7 to 7 |
| `!` | monadic, dyadic | monadic, dyadic | exact to 20, gamma beyond |
| `~` | monadic | monadic | 0 and 1 only |
| `∧ ∨ ⍲ ⍱` | dyadic | dyadic | 0 and 1 only |
| `< ≤ = ≥ > ≠` | dyadic | dyadic | with fuzz; `=` and `≠` compare characters too (APL\360 User's Manual p. 3.8), element by element, in reduction and in inner and outer products; a character never equals a number; the other four take numbers only; a scan of characters is DOMAIN ERROR, since its result would mix characters and numbers; samples 15, 47, 75 |
| `?` | monadic, dyadic | monadic, dyadic | roll and deal via the random link (starts at 16807); deal takes a scalar or a one-element vector for each argument, so `A[(⍴A)?⍴A]` shuffles; samples 41, 47 |
| Scalar extension, RANK and LENGTH agreement | done | done | a scalar or a one-element array of any rank extends (APL\360 User's Manual, 1968 and 1970, p. 3.33); two one-element arrays of different shapes take the higher rank's shape, which the manual does not settle. Prims tests, sample 74 |
| Exact integers, float promotion, fuzz | done | done | value tests |

| Feature | (A) '70 | (B) '75 | Notes |
| --- | --- | --- | --- |
| Overstrikes: a glyph struck from two characters, as on a 2741 | done | done, and `⍎` and `⍕` from the IBM 5100's pairs | every struck glyph is there: the table is in `data/glyphs.toml` with its provenance per pair, and the underscored alphabet A̲ to Z̲ beside it as a rule -- any letter struck with `_` is a further character of the set, a letter in its own right and distinct from the plain one. `Ctrl-]` takes the carriage back, a file may use `0x08`, either order forms the glyph, and a pair that forms none is CHARACTER ERROR -- which is the manual's own answer, "Illegitimate overstrike" being a cause of one. An underscored letter is written as its letter and U+0332 and counted as one column; as character data it is two elements, where APL\360 had one of its 256. Strike, lexer, session and display tests, sample 71. |

## Numeric boundaries

Where the manual is specific, it is followed and quoted; where it is
not, the choice is ours and is marked so. Pinned by the value tests,
the session numeric tests, and sample 67.

| Boundary | Whose | |
|---|---|---|
| The fuzz is about 1E¯13 | manual | "For operations such as floor and ceiling, and in comparisons, a 'fuzz' of about 1E¯13 is applied in order to avoid anomalous results that might otherwise be engendered by doing decimal arithmetic on a binary machine." |
| The fuzz is relative, not absolute | ours | The manual says "about 1E¯13" and not against what. Relative, so the same significant digits agree at any magnitude |
| Zero has no slack | ours | The tolerance is a fraction of the larger magnitude, so nothing but zero equals zero. Otherwise every small number would be zero |
| Two integers compare exactly | ours | They hold their value exactly, so a tolerance could only make two different ones equal |
| The fuzz applies to a count as well: `⍳(0.1+0.2)×10` is `1 2 3` | ours | The manual's list is "operations such as", and counting to a length that prints as 3, floors to 3 and compares equal to 3 is exactly the anomaly the sentence is about |
| A number is exact up to 2*53 | manual | `)DIGITS` "has no effect on the precision of internal calculations, which is approximately 16 decimal digits". Everything is a double, so the last exact integer is 2*53, not the width of a machine integer |
| Arithmetic past the end of i64 falls to the floating path rather than wrapping | ours | An implementation detail below what the manual describes; it must not produce a negative from two positives |
| `)DIGITS` caps integers too, so a wider one prints in exponential form | manual | "Subsequent output of numbers will show no greater number of significant digits than indicated." Later APLs print integers in full regardless; this follows the sentence |
| Exponential form only where it is needed | ours | The manual defines the form without saying when it is chosen |
| `⍳` of something too large to keep is WS FULL only on assignment | ours | The workspace bounds what it holds, not what an expression builds; see `workspaces.md` |

## Mixed functions

| Glyph | (A) '70 | (B) '75 | Notes |
| --- | --- | --- | --- |
| `⍳` | monadic, dyadic | monadic, dyadic | index of, one past the end when absent; the index generator takes a scalar or a one-element vector, so `⍳⍴V` works; samples 30, 73 |
| `⍴` | monadic, dyadic | monadic, dyadic |  |
| `,` | monadic, dyadic | monadic, dyadic | any rank, axis bracket, laminate, scalar and rank-1 conformance; sample 49. Monadic ravel with an axis is APL2, not implemented |
| `⌽ ⊖` | monadic, dyadic | monadic, dyadic | axis bracket; vector shifts; a one-element left argument rotates as a scalar does; samples 08, 34 |
| `⍉` | monadic, dyadic | monadic, dyadic | dyadic permutes and takes diagonals; sample 35 |
| `↑ ↓` | dyadic | dyadic | per axis, negatives, overtake fill; samples 07, 10, 44 |
| `/ ⌿` compress | dyadic | dyadic | boolean left, either axis, axis bracket; a scalar or one-element left argument extends, a scalar right argument does not (manual p. 3.41), so `1 0 1/7` is LENGTH ERROR; samples 17, 74 |
| `\ ⍀` expand | dyadic | dyadic | boolean left, either axis, axis bracket |
| `⊥ ⊤` | dyadic | dyadic | mixed radix, scalar extension, matrix columns; either argument of decode may be a one-element vector (manual p. 3.42); samples 36, 74, 88 (base conversion) |
| `∊` | dyadic | dyadic | with the fuzz; sample 30 |
| `⍋ ⍒` | monadic | monadic | vectors, stable, origin-aware; sample 32 |
| `⌹` | monadic, dyadic | monadic, dyadic | inverse, left inverse, least-squares divide by Householder QR; vectors are one column and scalars one by one; singular, wider than tall, and characters are DOMAIN ERROR; rank 3 is RANK ERROR; sample 66. Not in the Aug 1968 manual: domino was added to APL\360 in 1970, and the rules followed are the APLX Language Manual's for the same lineage |
| `⌶` I-beams 20 to 27 | monadic | NONCE ERROR | time, processor time (32- and 64-bit Unix), space still free, terminals, sign-on, date, the line now executing, the state indicator; a left argument is DOMAIN ERROR; samples 58 and 62; `i-beam-reference.md` |

## Operators

| Form | (A) '70 | (B) '75 | Notes |
| --- | --- | --- | --- |
| Reduce `f/` last axis | done | done | scalar dyadic f; identity table for empties |
| Reduce first axis `f⌿`, axis `f/[k]` | done | done | ops tests, sample 52 |
| Scan `f\`, `f⍀` | -- | done | prefix reductions on either axis, sample 92. Neither APL\360 manual has scan, in its text or its index, so in (A) a function before a slope is an expansion with no array on its left: SYNTAX ERROR when the line runs, sample 33. A saved workspace that scans is (B) only |
| Inner product `f.g` | done | done | any ranks, scalar extension; sample 39 |
| Outer product `∘.f` | done | done | result shape is both shapes catenated; sample 38 |

## Display

| Feature | (A) '70 | (B) '75 | Notes |
| --- | --- | --- | --- |
| Integers, high minus, single-space vectors | done | done |  |
| Numbers to `)DIGITS` significant digits, E form (integers too) | done | done, to `⎕PP`; a whole number of up to ten digits in full |  |
| Matrix columns right-aligned | done | done |  |
| Empty vector prints a blank line | done | done |  |
| Rank 3 and higher (blank lines between planes) | done | done |  |
| Character arrays without quotes | done | done | display tests, samples 19 and 50 |
| `)WIDTH` wrapping (vectors between elements, matrices in column blocks) | done | done, at `⎕PW` |  |
| Mixed integer and float columns (each element formatted, right-aligned) | done | done |  |

## Workspaces

| Feature | (A) '70 | (B) '75 | Pinned by |
| --- | --- | --- | --- |
| The workspace as a value: what `)SAVE` writes is separate from the terminal it runs on | done | done | workspace tests |
| `)CLEAR` clears the state indicator with everything else | done | done | session tests, sample 60 |
| Workspace file: re-executable UTF-8, stable byte-for-byte, round trips through the interpreter | done | done | wsfile tests, `tests/scripts/saved-workspace.apl.ws` |
| Workspace file names the modes it runs in (`⍝!MODES`) and carries its settings and random link as directives both modes read | done | done | wsfile modes tests, session modes tests |
| Libraries by mode: `)LIB`, `)LOAD`, `)SAVE`, `)DROP`, `)COPY` see only the workspaces that run in the mode (`--mode 70` or `75`); a file is named for its modes by letter, `NAME.ab.apl.ws`, `NAME.a.apl.ws` or `NAME.b.apl.ws` (older names still read), and a workspace that differs by mode, as BIRDS does, has one of each | done | done | shelves tests, session modes and library tests, check-provenance |
| '70-only parts in their own crates (`components/a70/`), reached only in (A): the I-beams, `)ORIGIN` `)DIGITS` `)WIDTH`, `)GROUP` `)GRP` `)GRPS`. In (B) an I-beam is NONCE ERROR and those commands INCORRECT COMMAND | done | done | a70 crate tests, session modes tests |
| (B) '75: the lexer takes execute and format as primitives in (B) only, from `mode = "B"` in `data/glyphs.toml`; in (A) they are the same CHARACTER ERROR as ever | -- | done | execute session tests |
| (B) '75: execute `⍎`, in `components/b75/`: a character scalar or vector run as a line; as a whole statement it shows what the line shows (nothing for an assignment or an empty line), inside an expression it must give a value (VALUE ERROR otherwise); an error in the line is the statement's, caret on the execute | -- | done | execute session tests, sample 76 |
| (B) '75: execute and format struck from `⊥`/`⊤` and `∘`, the IBM 5100's pairs (`OVERSTRIKE_B`); in (A) each pair stays an illegitimate overstrike. The CLI composes for its `--mode`; `aplterm` for the mode each frame names; the browser board for the mode it is built with | -- | done | strike, keyboard and link tests; sample 76 |
| (B) '75: format `⍕`, in `components/b75/`: monadic, the display as characters; dyadic, each number in a field of a given width, in decimal form to a number of places or scaled form to a number of digits, a pair for every column or one for each, width 0 the narrowest that leaves a space; a number too wide for its field is DOMAIN ERROR | -- | done | format session tests (the manual's examples), sample 82 |
| (B) '75: system names -- in (B) a quad directly before a letter is one name, `⎕IO`, from `[system_names]` in `data/glyphs.toml`; in (A) `⎕IO` is still quad beside a name, the same SYNTAX ERROR as ever | -- | done | lexer tests, system variables session tests |
| (B) '75: system variables, in `components/b75/`: `⎕IO`, `⎕PP`, `⎕PW`, `⎕RL` read and set the workspace's own origin, precision, width and link, through the bounds the '70 commands and the directives use (DOMAIN ERROR outside them); `⎕CT` sets the tolerance the relations, floor, ceiling, residue, membership and index-of use, and is saved; `⎕LC`, `⎕WA`, `⎕AV` report and ignore an assignment; `⎕LX` is kept with the workspace and run when it is loaded; `⎕AI`, `⎕TS`, `⎕TT`, `⎕UL` hold the 5110's fixed values; any other quad name is SYNTAX ERROR | -- | done | system variables session tests, atomic vector tests, sample 77 |
| (B) '75: a clear workspace prints five digits in a line of 64, and a whole number of up to ten digits in full | -- | done | settings tests, display tests, system variables session tests |
| (B) '75: system functions, in `components/b75/`: `⎕CR` the function as a character matrix, flush left and without line numbers (anything else, a locked function included, gives a 0 by 0 matrix); `⎕FX` the function that a matrix spells, giving its name, or the number of the first line the editor could not have taken, changing nothing; `⎕EX` erases the active referent and says whether the name is free; `⎕NL` lists names by class and initial letter; `⎕NC` classifies names (0 free, 1 label, 2 variable, 3 function, 4 not a name); `⎕CC` checks what the 5110's console control is asked and answers, with no screen, alarm or printer to act on; `⎕DL` is the 5110's fixed value, not APLSV's delay | -- | done | system functions session tests, console control tests, sample 78 |
| (B) '75: a function fixed under a name that is running, waiting, locked or a variable is refused, the header being the line at fault; one fixed under a name a running function has made local is local to that call, and `⎕EX` erases the local only | -- | done | system functions and local names session tests, sample 78 |
| (B) '75: a setting (`⎕CT` `⎕IO` `⎕PP` `⎕PW` `⎕RL`) made local in a function header, keeping its value until assigned and given it back on return; indexed assignment into a system variable, checked as a plain one is. `⎕PW` 128 while a definition is open is not needed: the editor never wraps a displayed line | -- | done | system variables session tests, sample 77 |
| `)SAVE` and `)LOAD` round trip a workspace through a file | done | done | command tests, sample 61 |
| `)COPY` takes the definitions and leaves the settings | done | done | command tests, sample 61; see `index-origin-considerations.md` |
| `)COPY` replaces a variable or function already here, of either kind, whatever its header; `)PCOPY` keeps it | done | done | the name is erased as part of the copy, so a copy that fails gives it back. Command tests |

## System commands

| Command | (A) '70 | (B) '75 | Notes |
| --- | --- | --- | --- |
| Only the first four characters of a command name are significant | done | done | `)CLEA`, `)CLEAR` and `)CLEAVER` are one command, and a name of four characters or fewer must be exact. Name tests, sample 68 |
| `)OFF` | done | done |  |
| `)ORIGIN` `)DIGITS` `)WIDTH` | done | INCORRECT COMMAND | `)WIDTH` accepts 30 to 254 where the manual's table says 30 to 130. Deliberate: a 360 printed on a terminal 130 columns wide at most, and a window today is wider. The lower bound and the `WAS n` reply are the manual's |
| `)CLEAR` | done | done |  |
| `)WSID` | done | done | a workspace name must be an APL name, which `)WSID` holds to as `)SAVE` does |
| A workspace name is an APL name | done | done | it becomes a filename, so `)SAVE A/B`, `)LOAD ../X` and the `NAME:LOCK` password form are INCORRECT COMMAND. Lower case is accepted, as it is for every other name here and was not in APL\360. Library name tests, sample 65 |
| `)SAVE` `)LOAD` `)DROP` `)LIB` `)COPY` `)PCOPY` `)CONTINUE` | done | done | `)DROP` replies with the moment alone, as APL\360's did |
| `)FNS` `)VARS` `)ERASE` | done | done |  |
| `)GRPS` `)GRP` `)GROUP` | done | INCORRECT COMMAND | a group is a time-sharing command the 5100 family dropped |
| `)SI` `)SIV` | done | done |  |
| `)SYMBOLS` | reports | reports | the number cannot be set -- see Restrictions |
| `)DIALECT`, an sw-apl command: the session's mode; it does not switch | done | done | extension tests, sample 83 |
| `)HELP`, an sw-apl command: the mode's commands by group, and a page per command and topic from `data/help.txt`, each only in the modes that have it, and a group's commands by name, as `)HELP LIBRARY` | done | done | extension tests, samples 83 and 84, and every page and group in samples 94 and 95 |
| Library form `)LOAD 1 NAME`, DESCRIBE convention | done | done | `--library` sets the directory they are under, library 1 is `ws/lib1/`, and LEARN, LIFE, RACE, EDIT and BIRDS each carry a DESCRIBE, and so does TTTML, (B)'s alone, and LIFE.c, (C)'s own LIFE in APL80's characters; library tests and c80 library tests, samples 64, 72, 80, 81 and 87; sample 89 checks LIFE against Conway's rules. A library is somewhere workspaces are kept, not a directory: the browser keeps library 1 in the bundle and library 0 in its own storage, and the commands do not change. Store tests |
| `)LOAD` prints only the SAVED line, as APL\360 did, and nothing runs on load | done | done | command tests, sample 61 |
| Trouble reports: WS NOT FOUND, OBJECT NOT FOUND, IMPROPER LIBRARY REFERENCE, NOT SAVED THIS WS IS | done | done | INCORRECT COMMAND is kept for a command given an argument it does not take, as the manual's table has it; report tests, sample 65 |
| NOT WITH OPEN DEFINITION | done | done | `)SAVE`, `)COPY`, `)PCOPY` and `)CONTINUE` are refused while a definition is open, and no command is ever taken as a body line. Definition tests, sample 70 |
| `)COPY` and `)PCOPY` print the SAVED line, and `)PCOPY` a NOT COPIED list | done | done | the manual's WC3 and WC4: "SAVED, followed by the time of day and the date that the source workspace was last stored", and "NOT COPIED:, followed by the names of objects not copied". Command tests, samples 61 and 65 |
| `)NUMBER` `)OFF HOLD` `)CONTINUE HOLD` `)MSG` `)MSGN` `)OPR` `)OPRN` `)PORTS`, and the `[LOCK]`/`[KEY]` passwords | not implemented | not implemented | they answer INCORRECT COMMAND. They are the multi-user surface of a shared machine -- accounts at ports, an operator, other users to message, a library someone else can read -- and sw-apl has one user. `commands-reference.md` says so per command |

## Errors

| Error | (A) '70 | (B) '75 | Text pinned |
| --- | --- | --- | --- |
| SYNTAX, VALUE, DOMAIN, RANK, LENGTH | done | done | done |
| CHARACTER (with code point) | done | done | done |
| INDEX, DEFN, DEPTH | done | done | done |
| INTERRUPT when a read finds no more input, and from the keyboard | done | done | eval/cli/call tests |
| WS FULL | done | done | done; the workspace holds a fixed number of bytes (`--ws-size`, default 1048576) and anything that will not fit is refused without changing it; space, workspace and session tests, sample 62 |
| A glyph used where it has no such form (`1~0`, `1⍋2`, `⍳/1 2`, `,[1]M`) | done | done | done; SYNTAX ERROR, because APL\360 has no such function and the sentence does not parse. A glyph that *has* the form and was given a bad argument is still DOMAIN ERROR |
| NOT IMPLEMENTED (temporary, must reach zero) | reached zero | reached zero | the error kind is gone from the vocabulary |
| NONCE ERROR: an I-beam, and what (B) has not implemented | -- | done | a70 crate tests, session modes tests, system variables session tests |

## (C) '80

(C) is modeled on APL80 for the TRS-80 (`mode-c.md`). It has one
table of its own: the core it shares with (A) is pinned in the tables
above, and these rows are what (C) changes.

| Feature | (C) '80 | Pinned by |
| --- | --- | --- |
| `--mode 80`, `?mode=C` in the browser, `)DIALECT` answers `(C) '80` | done | modes tests, extension help tests, sample 93 |
| `)HELP` in (C): its commands by group and every page it has, and the commands it has not | done | extension tests, sample 96, groups too |
| A workspace is listed and loaded in (C) only when its `⍝!MODES` line names (C); a save in (C) is named with its `c` | done | shelves tests |
| A clear workspace prints six digits in a line of 64 | done | c80 session tests, sample 93 |
| Scan, as APL80's disk version has it | done | c80 session tests, sample 93 |
| Not implemented, NONCE ERROR: domino, lamination, the diagonal transpose, the hyperbolic functions, encode and decode above a vector | done | c80 session tests, sample 93 |
| Factorial and binomial take whole numbers, through every operator too | done | c80 session tests, sample 93 |
| One specification a statement, at its left | done | c80 session tests, sample 93 |
| At most 32 functions in a workspace and 255 lines in a function | done | c80 session tests |
| APL80's characters, typed and shown: shifted letters as lower case, the substitutes, the minus signs, the arrows and their codes, round-bracket indexing, the `d` axis, `f` and `s`, names with `.` and `-`; an APL glyph a CHARACTER ERROR; a function's lines kept as typed; workspace files in these characters | done | c80 keys tests (both), samples 93 and 97 |
| The TRS-80's screen in the demo: 64 by 16, in the glass of the owner's render of its monitor, which fills the window, green on black, upper case, shifted letters drawn dotted, the line typed at the cursor; a board of APL80's characters | done | screen tests, board TRS-80 tests, checked by hand in Chrome |
| The demo's (C) screen prints a line at a time, about ten a second, no scroll-back; the space bar held freezes it, Shift-@ pauses it until another key, Escape or the board's BREAK drops the rest; the board has HOLD, Shift-@ and BREAK; BIRDS' DESCRIBE, NOTHERE and HOWBIRDS and CALC's DESCRIBE wait with PRESS ENTER TO CONTINUE after a screenful; C's BIRDS says THIS APL | done | check-video80, check-pages 9g, sample 99-birds-80 |
| The demo's (C) in 3D: the owner's TRS-80 Model I model (console-3D, ambient occlusion baked in) drawn by three.js, loaded only when chosen, its own materials lit; the session's 64 by 16 drawn on the CRT's face as the 2D screen shows it, shifted letters dotted, the cursor where the line is typed; Closeup, Half and Full views and closer and farther, remembered, Closeup facing the screen; opens in 3D; 2D the monitor render alone, the choice remembered | done | check-pages (the model, the presets, the screen drawn again after a line), checked by hand in Chrome |
| The demo's (B) in 3D: the owner's IBM 5100 model (s5100-3D, ambient occlusion baked in) drawn by three.js, loaded only when chosen, its own materials lit; the session's last 16 lines on its screen, each folded at 64, the line being typed last, the cursor where the typing is; Closeup, Half and Full views and closer and farther, remembered, Closeup facing the screen; opens in 3D; 2D the render below, the choice remembered | done | check-pages (the model, the presets, the screen drawn again after a line), checked by hand in Chrome |
| The demo's (B) on the 5100: a switch shows the owner's render with the session typed and shown in its CRT, the glass's reflection a translucent scrim over the text, and it opens zoomed, the CRT and a little bezel filling the room; Whole machine and the 5100 switch go back; the board stays usable; (A) and (C) have no switch | done | check-pages (B) 5100, checked by hand in Chrome |
| The demo's Help in (C) is (C)'s alone: the TRS-80's keyboard, the shifted letters drawn dotted, `)DEF` and `)EDIT`, `)RAM` and `)DOS`; no 2741 picture, no del, no other mode | done | check-pages (C) Help, checked by hand in Chrome |
| The demo's (A) prints as the 2741: a character at a time, about fifteen a second with a little variation, a return taking longer the further it carries; overstrikes struck as their two parts; the keyboard locked until the printing is done; Fast prints at once and ATTN prints the rest; Sound plays the terminal's sounds; both remembered | done | check-carriage, check-printer, check-pages 17, checked by hand in Chrome |
| The demo's (A) on green-bar paper: stripes three lines deep and sprocket holes down both edges that scroll with it, each line on its stripe, the line being typed printed into the paper, the type element a ball under the print position carried along each line and back at the return; Sound plays recorded strikes, the space bar and a thud at the return (citations.md) | done | check-pages 17, checked by hand in Chrome |
| The demo's and the landing page's footers, as the X_eTaL pages': copyright, MIT License linking the LICENSE, GitHub linking the repository, and `build(host sha yyyymmddThhmm)`, UTC, from build-info.json | done | check-pages 7 |
| The demo's (A) in 3D: the owner's 2741 model (console-3D) drawn by three.js, loaded only when chosen; the carrier moving to each column as it strikes and back at the return, the element tilting and turning to each character (illustrative angles, as console-3D's rig); continuous fan-fold green-bar paper rising from the platen, over the top and down behind, sprocket holes in both margins and a perforation every 66 lines, the printed lines on it moving up at each feed; Closeup, Half and Full views and closer and farther (the presets every 3D view has), remembered, Closeup the printing over the type element; four shadings, remembered, Lit AO at first: Flat (unlit colors), Flat AO (with the ambient occlusion baked into the model), Lit (its own materials under a room environment, a key light and filmic tone mapping) and Lit AO; opens in 3D; a card each visit starts it with sound (the default) or silently, Sound and Fast saying on or off; the prompt's indent spaced over, heard and seen | done | check-printer, check-pages 17 (shading buttons included), checked by hand in Chrome |
| Functions defined by `)DEF` and changed by `)EDIT`, with `)?`, `)P n`, `)n`, `)0` and `)E n`; an empty line for BREAK; no del | done | c80 command tests, sample 97 |
| A workspace saved in (C) runs in (C) alone, written with `)DEF` and `)AUTO` | done | c80 command tests |
| LESSON1 to LESSON5 for (C), new text in the order of APL80's Using APL chapter, a page at a time; lesson 5 keeps work in workspaces, since (C) has no files | done | the `lesson1-80` to `lesson5-80` samples in sw-apl-workspaces |
| The workspaces that port, ported: LIFE, RACE and BIRDS in library 1, CALC, POLY, PLOT and DRILL in library 2, each a `.c` file made by `scripts/port-c80.sh` and finished by hand; RUBIK, MATH, EIGENCUBE, LEARN, COURSE and EDIT not | done | apl-c80-port tests, sample 99, the `-80` samples in sw-apl-workspaces |
| `)TRON` and `)TROFF`, `)PS` and `)PD`, `)AUTO` and `)EXEC` | done | c80 command tests, sample 97 |
| The format statement, status (`⌶` for APL80's `s`) and `#` between characters and APL80's codes | done | c80 command tests, sample 97 |
| `)RAM`: peek and poke, the shifted U, and Call, dyadic `#`, on a modeled memory -- the screen, plain RAM above it, no ROM or devices; Call 51 prints a character and 43 reads a key | done | c80 machine tests, screen tests, sample 98 |
| `)DOS`, taking DIR, KILL and RETURN | done | c80 machine tests, sample 98 |
| APL80's other commands: `)RESET`, `)KILL` and the file commands; the commands of (A) that APL80 has not got still answer | part | the shared commands |
| The screen codes `#` sends -- the cursor, clearing, PRINT @, graphics, space compression -- and the codes APL80 obeys (5, 6, 9, 11, 18) | done | screen tests, c80 keys tests |
| Zone printing (3, 7, 15, 255), stopping and starting the clock (16, 17) | part | NONCE ERROR |
| The workspaces that run in (C), and five lessons | part | none yet |

## (U) '74

(U) is modeled on University of Maryland APL, run as a batch job from
punched cards (`mode-u.md`). Its language is (A)'s with scan, which
the tables above pin; these rows are the run around it.

| Feature | (U) '74 | Pinned by |
| --- | --- | --- |
| `--mode 74`: a deck, `-f DECK` or stdin, in; a listing out | done | modes tests, sample 99-domino-74 |
| A card: columns 1-72 the statement, 73-80 a sequence number; only what an IBM 029 punches | done | card tests, sample 99-program-74 |
| The `$` spellings of the APL characters, inside quotes too, `$$` a dollar, `¬` for `~` | done | spell tests, samples 99-program-74, 99-errors-74 |
| `@RUN`, `@APL`, `@FIN`, and a deck without them | done | batch tests |
| Each card listed with its number, the statement echoed in glyphs, then its results | done | batch tests, samples |
| An error with its card and column, and the run going on; an error in a function leaving it | done | batch tests, sample 99-errors-74 |
| `$DL` cards define a function; one already defined is not reopened | done | batch tests, sample 99-errors-74 |
| `⎕` and `⍞` read the next card | done | batch tests, sample 99-program-74 |
| No system commands and no saved workspaces | done | batch tests, sample 99-errors-74 |
| Each card drawn with the holes an 029 punches, from its card code | done | code tests, web tests |
| The page, `demo.html?mode=U`: a demo deck a card at a time, in the 029 in 3D, where it opens, or in 2D, the choice remembered (Closeup, Half and Full, closer and farther, remembered; its baked ambient occlusion kept); submitted, the printout on green-bar paper | done | web tests |
| The keypunch: the 029's keyboard and the computer's punch the card; REL, FEED, DUP, SKIP; cards fed in, taken out, the deck restored and kept; the `$` spellings listed; the printout beside the deck, a card or an error's card and column chosen on it to repunch | done | check-punch, check-pages, web tests |
| The demo decks: domino, a program, typos, life, a sine plot, primes, statistics, sorting, each running to its end | done | web tests, samples 99-*-74 |
| A deck from nothing: New deck with its control cards; buttons for `@RUN`, `@APL,I`, `@FIN`; idioms punched a card at a time; a `$` spelling chosen, punched | done | check-punch, check-pages |

## (E) '95

(E) is modeled on IBM APL2, Version 2, on a 3279 (`mode-e.md`). It is
its own interpreter and its own binary, `sw-apl2`; the shared
primitives serve its simple arrays unchanged.

| Feature | (E) '95 | Pinned by |
| --- | --- | --- |
| `sw-apl2`: a session at the six-space indent, `-f FILE` or stdin in batch, `-V` with the build | done | sample 99-flat-95 |
| Names with lower-case letters, digits, `¯` and `_`; a comment after a statement; `⋄` between statements | done | lex tests, session tests |
| Binding as APL2 binds: a bracket indexes the array just on its left, so `4 5 6[3]` is a RANK ERROR; arrays side by side, names among them, make a vector; a dyadic operator's right operand before a strand | done | session tests, sample 99-flat-95 |
| The scalar functions, `⍴ ⍳ , ↑ ↓ ⌽ ⊖ ⍉ ∊ ⍋ ⍒ ? ⊥ ⊤ ⌹` and indexing on simple arrays, through the shared primitives | done | session tests |
| Reduce, scan, replicate, expand, the outer and inner products, with an axis | done | session tests |
| `⎕IO`, `⎕CT`, `⎕PP`, `⎕PW`, `⎕RL` with a clear workspace's values; `⎕←` | done | state tests, session tests |
| The display: a simple vector's numbers set off by a blank, characters run together; each matrix column formatted on its own, points aligned; planes set apart | done | display tests |
| Errors: the name, the line, a caret under the function | done | session tests |
| `)CLEAR`, `)WSID`, `)VARS`, `)FNS`, `)ERASE`, `)OFF` | done | session tests, defined tests |
| Workspaces: `)SAVE`, `)LOAD`, `)COPY` with names or all, `)DROP`, `)LIB`; library 1 the user's own (the directory `work` at the terminal, the browser's storage on the page), library 2 the supplied workspaces, LIFE among them; their messages and time stamps; a workspace that is (E)'s alone | done | workspace tests, ws tests, library tests, sample 99-workspaces-95, check-pages |
| sw-apl's own `)LIBS`, `)HELP` and `)DIALECT` | done | workspace tests, sample 99-workspaces-95, check-pages |
| GRAPHS in library 2: `PLOT`, `SPLOT`, `VS`, `AND`, `CHART`, `PIECHART`, `TITLE`, `LBLX`, `LBLY`, `USE`, `VIEW`, `ERASE`, `RESTORE`, `svp` and `w`, drawn through AP 126; the page draws the field in the 3279's proportions | done | library tests, sample 99-graphs-95, check-pages |
| Nested and mixed arrays: strands of any arrays; enclose, disclose and first; depth and match; shape, reshape, ravel, catenate and indexing on any array; the scalar functions reaching into nested items | done | nested tests, sample 99-nested-95 |
| The display of nested arrays, as the Language Reference's chapter 2 examples show it | done | nested tests, sample 99-nested-95 |
| Vector assignment, `(A B)←10 20` | done | nested tests, sample 99-nested-95 |
| Structural functions on any array: take, drop, reverse, rotate, replicate, expand, catenate, laminate, ravel, enclose and disclose with an axis; transpose; pick; find; without; index of and membership by match; grade with a collating sequence; prototypes of empty arrays, overtake and expand | done | structural tests, workspace tests, sample 99-structural-95 |
| Complex numbers: constants in J, and in D and R as magnitude and angle; shown in J at the print precision, a far smaller part not shown, the Js aligned in a column; add, subtract, multiply, divide, conjugate, negative, direction, reciprocal, magnitude; power and logarithm, monadic and dyadic, the principal root, a root or logarithm of a negative number complex; the circle functions ¯12 to 12, a real argument outside a real function's domain giving the complex result; equal, not equal and match within the comparison tolerance; order a DOMAIN ERROR; kept in a workspace; floor and ceiling by LR's rectangles, residue by floor, factorial and binomial by the gamma function, decode and encode with complex numbers | done | complex session tests, complex-rest session tests, cround tests, lexer and workspace tests, sample 99-complex-95 |
| Partition: L⊂R and L⊂[X]R, a new vector where L rises, positions where L is 0 left out, a one-item L extended; one level deeper; along the last axis or the one named; LR's identities hold; LENGTH, RANK, DOMAIN and INDEX errors as the LR gives them | done | partition session tests, sample 99-partition-95 |
| Matrix divide and inverse on complex numbers: L⌹R the least squares solution by Householder reflections, a vector as one column, a scalar as 1 by 1, the shape (1↓⍴R),1↓⍴L; ⌹R the identity divided by R, a left inverse for more rows than columns, a vector inverted in the unit circle; DOMAIN for a singular R or more columns than rows, LENGTH for unequal rows, RANK above rank 2 | done | cmatrix session tests, sample 99-cmatrix-95 |
| Execute: ⍎R on a simple character scalar or vector, its expressions left to right; no value for an empty statement or a function with no result; an assignment executed leftmost shows nothing; an error shown inside R and then at the ⍎; a branch only from an execute leftmost in its statement, else SYNTAX, or DOMAIN under an operator; RANK and DOMAIN for other arguments | done | execute session tests, sample 99-execute-95 |
| Format by specification: L⍕R with a width and precision pair per column, one pair, or a precision alone; decimal places, a whole number, or scaled form; numbers aligned on the decimal point; character columns, left-justified when only characters; ⎕FC[1 4 6] for the point, the overflow fill and the minus sign; DOMAIN for a nested item, LENGTH and RANK for a bad L | done | spec session tests, sample 99-format-95 |
| Format by example: L⍕R with a picture L on simple real numbers, the control characters 0 to 9 and the decorators as the LR's Figure 23 gives them; ⎕FC[1 2 3 4 5] for the point, the comma, the fill, the overflow fill and the print-as-blank | done | picture session tests, sample 99-format-95 |
| ⎕FC: a character vector, read in its first six, indexed in an assignment, kept by a workspace | done | spec session tests, ws tests |
| Monadic format: ⍕R as the display of R at ⎕PP; a simple character array itself; a simple array keeps its shape but the last axis; a nested array a vector when every item at every depth is a scalar or vector, else a matrix of its lines | done | format session tests, sample 99-execute-95 |
| Selective specification: brackets on the left of the arrow; take, drop, ravel, reverse, rotate, transpose, reshape, replicate, expand and index, with axes, in combination; pick and first replacing a whole item, enlist every simple scalar; the rightmost name assigned; LR's pairing rules. Enlist `∊` and index `⌷` with axis | done | selective tests, sample 99-selective-95 |
| Defined operators: headers naming one operand or two, in the del editor and workspaces; operands, functions or arrays, local by their names; derived functions to any operator; name class 4 | done | defined operator tests, workspace tests, sample 99-defined-operators-95 |
| Operators on any function and nested arrays: each; reduction, scan and n-wise reduction from the right with enclosed results and identities; outer and inner products with any functions; an axis on a dyadic scalar function | done | operator tests, sample 99-operators-95 |
| `sw-apl2 --tui`: the session full screen, 32 rows of 80, the input line at the bottom in the 3279's colors; Alt with a key for the APL characters; the history on the arrow keys | done | screen tests |
| Keys: Alt, and Alt with Shift, with a key for every character APL2 reads; the same layout at the terminal and on the page, which shows it as a table (`glyph-entry.md`) | done | layout tests, check-pages |
| The live page, `apl2.html`: the 3279's screen, 31 lines and the input line at the six-space indent; Alt with a key or the palette for the APL characters; the history on the arrow keys; Try examples | done | check-pages |
| The 3279 in 3D on the page, where it opens, 2D remembered when chosen: the owner's model, the session and AP 126's graphics drawn on its screen, typing as in 2D; Closeup, Half and Full views, closer and farther, remembered; ambient occlusion baked into the model | done | check-pages |
| Shared variables with auxiliary processor 126: `⎕SVO`, `⎕SVR`, `⎕SVC`; up to seven pairs; requests and the return code vector; the commands ¯1 to ¯10; the GDDM calls of the graphics field, drawn on the page, a key, a click or a Try example returning to the session | done | ap126 tests, gddm tests, shared tests, sample 99-ap126-95, check-pages |
| Defined functions: the header's result, arguments and locals; every function ambivalent; local names with dynamic scope; labels; branching; a niladic function; the result | done | defined tests, call tests, sample 99-defined-95 |
| The line editor: `∇` with a header or a name, the `[n]` prompt, lines replaced and inserted by number, `[⎕]` displays, `[∆]`, `[→]`, the closing `∇` | done | editor tests, defined tests, sample 99-defined-95, check-pages |
| `⎕FX`, `⎕CR`, `⎕NC`, `⎕EX`; `)FNS`; `)ERASE` of functions | done | defined tests, sample 99-defined-95 |
| An error in a function reported with the function's name and line | done | defined tests, sample 99-defined-95 |
| Each, defined operators, the state indicator and suspension, the rest of the APL2 system functions, the rest of the system commands, two carets | not done | |

## Restrictions

What sw-apl does not do, and will not. Each follows from a decision
already made and written down; none is work outstanding, and none
is counted against parity. They are here so that nobody -- reader
or agent -- sets about implementing one.

### A saved workspace does not keep a suspended function

APL\360's workspaces were binary images, and `)SAVE` really did
store a suspension: you could load a workspace and take up a
function in the middle of a call.

sw-apl's workspace file is re-executable APL, which is design.md
D7, and re-executing a file cannot put execution back into the
middle of a call. `)SAVE` leaves the state indicator out and
`)LOAD` gives you a workspace with an empty one. The names and the
settings all survive; only the suspension does not.

It is the price of a file you can read, diff and edit, and D7 pays
it deliberately.

### A call inside a larger expression does not suspend

When a defined function fails, APL\360 left it suspended wherever
it was called from. sw-apl does that too, unless the call was
written inside a larger expression: `2+F 3` unwinds instead of
suspending, because the evaluator is a recursive walk over the
tree and cannot take up a half-evaluated expression.

The error still names the function and the line it failed on, so
what went wrong is as clear; what is missing is being able to
resume from it.

### A locked function is obscured, not hidden

A binary workspace made a locked function genuinely unreadable to
whoever you sent it to. sw-apl's is text, and the writer must put
a locked body into it in full, so a workspace holding one is
written rot-13 instead (design.md D14).

That is obscuring and not encryption, and `workspaces.md` says so
plainly. It stops a locked body being read by accident or by
curiosity, which is all a binary format ever stopped, and it stops
nothing else.

### `)SYMBOLS` reports but cannot be set

APL\360 set a symbol table aside when you signed on, and
`)SYMBOLS n` in a clear workspace resized it. sw-apl sets nothing
aside: names are charged against the workspace like everything
else, so there is no separate table to size. `)SYMBOLS` reports
`IS n, USED m` and `)SYMBOLS n` is INCORRECT COMMAND.

### WS LOCKED and NOT SAVED, WS QUOTA USED UP cannot arise

`WS LOCKED` meant a stored workspace was behind a password. sw-apl
has one user, no accounts and no shared library, so there is
nothing to lock against and no key to be wrong.

`NOT SAVED, WS QUOTA USED UP` meant the account's library
allocation was full. sw-apl saves into a directory; if the disk is
full the operating system says so, and `)SAVE` passes that on as
`NOT SAVED, <reason>`. That is a different sentence about a
different thing.

Both belong to the multi-user surface that is out of scope at the
top of this file.

(D) is modeled on IBM Personal Computer APL (`ibm-pc-apl-plan.md`).
It has (B)'s language, pinned in the (B) columns above; these rows
are what (D) has of its own.

| Feature | (D) '83 | Pinned by |
| --- | --- | --- |
| `--mode 83`, `)DIALECT` answers `(D) '83`, and (B)'s language: the same answers as (B) for execute, format, scan, the quad names and an I-beam | done | modes tests, d83 session tests |
| A clear workspace prints ten digits in a line of 79, IBM PC APL's | done | d83 session tests |
| Lists and loads only the workspaces that name (D), and a save in (D) is (D)'s alone | done | d83 session tests |
| A (D) copy of every workspace that runs in (B): library 1's six, library 2's ten, each answering as its (B) source but for `)DIALECT` | done | samples 99-lib1-83 and 99-birds-83, the `-83` samples in sw-apl-workspaces |
| `)HELP` in (D): its commands by group and every page it has | done | sample 99-help-83 |
| Shared variables: `⎕SVO`, `⎕SVR`, `⎕SVC`, `⎕SVQ`, the degree of coupling, access control, retraction by `⎕EX`, `)ERASE`, `)CLEAR`, `)LOAD` and a local's return, and a processor answering a set; a processor not loaded stays at 1 | done | shared variable session tests, apl-d83-shares tests, sample 99-shared-83 |
| The demo's (D) in 3D: the owner's IBM PC with both monitors (console-3D, ambient occlusion baked in) drawn by three.js, loaded only when chosen, its own materials lit; the session's last 25 lines on the left monitor, each folded at 80, the line being typed last, the cursor where the typing is; AP205's color frame on the right monitor, drawn again at each picture; Closeup, Half and Full views and closer and farther, remembered, Closeup facing the monochrome screen; opens in 3D; 2D the desk render below, its Flat and Render, the choice remembered | done | check-pages (the model, the presets, the screen drawn again after a line, a picture on the color screen), checked by hand in Chrome |
| AP205, the full screen: one control and one data variable, the fields, characters and pixels written, combined and read, the display switched, the return codes; the demo draws the color display on the color monitor, side by side with the monochrome one in the 2D view | done | ap205 session tests, sample 99-shared-83, checked by hand in Chrome |
| AP210, DOS files: up to four pairs of C and D variables; IR, IW, DL and RN; read and write by record number and length, sequential by default; codes A (an APL object, which must fit with its header), B, C and D; return codes 0, 1, 20, 21, 23, 24 and 255; every drive's files kept in library 0 | done | ap210 session tests, records and dosfile tests |
| (D) holds values as IBM PC APL did, a boolean a bit and a short integer two bytes; `⎕WA` and WS FULL count them so | done | apl-space tests |
| `⎕DL`, the delay, in (D): waits the seconds given and gives the time waited; ATTN ends it, and the run stops at the end of the line; GRAPHICS paces TURN and DEMO with it | done | apl-attn tests, apl-d83-delay tests, d83 session tests, checked by hand in Chrome |
| Ambivalent functions: a function defined with a left argument called without one, which then has no value and a name class of 0 | done | d83 extensions session tests, sample 99-extensions-83 |
| `⎕EA`, execute alternate: the right line, or on its error or interrupt the left; the functions it stopped taken off the state indicator | done | d83 extensions session tests, sample 99-extensions-83 |
| The dyadic grades, `L⍋R` and `L⍒R`: characters sorted by a collating sequence, its last axis counting most | done | apl-d83-collate tests, d83 extensions session tests, sample 99-extensions-83 |
| `)RESET` and `)SI CLEAR` clear the state indicator | done | d83 extensions session tests, sample 99-extensions-83 |
| Picture format, `L⍕R` with a character pattern: its fields, one repeated or one for each number, the control digits 0 to 9, fixed and floating decorations, the decimal point and commas, scaled fields, the overflow fill; `⎕FC`, assigned whole or indexed, saved with the workspace | done | apl-d83-picture tests (the manual's examples), d83 extensions session tests, sample 99-picture-83 |
| Library 1's GRAPHICS: the wireframe cube in three colors, turning, a sine wave with axes, Pascal's triangle mod 2, Sierpinski's carpet, the Mandelbrot set, a Lissajous figure, and `DEMO`, which animates them all | done | ap205 session tests, sample 99-graphics-83 |
| The demo, `?mode=D`, on the owner's render of a PC with both displays: the session on the green monochrome glass, a 320 by 200 color frame (dark) on the other, each mapped onto its glass in perspective; Mono, Color, Desk and Alt-F1, F4, F8 choose the view; Help for (D); the timeline's D'83 callout links to it | done | check-pages 9e''', checked by hand in Chrome |
| PC APL's transfer form: `⎕TF` both ways (the manual's examples), `)OUT` and `)IN` with the objects named or all and the settings, `.AIO` files in the libraries beside the workspaces, `)LIB .AIO` and `)DROP name.AIO`, NOT FOUND and NOT WITH UNCLEAR SI | done | apl-d83-transfer and apl-d83-aio tests, store tests, d83 transfer session tests, sample 99-transfer-83 |
