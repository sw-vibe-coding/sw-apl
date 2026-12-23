# Conformance samples

Glyph-form APL programs, one feature area per file, each ending
with `)OFF`. They are the executable specification for sw-apl
and the source of the reg-rs transcript baselines (see
`docs/testing.md`).

Origin: adapted from the GNU APL comparison set in
`sw-cor24-apl`, filtered to APL\360 scope. Files that used APL2
features (enclose, pick, each, union, intersection, dyadic tilde)
were left out, as were files that used APLSV features (execute,
format, a quad-named random seed). The index-origin sample uses
`)ORIGIN` rather than a quad variable.

`53-functions.apl` shows the del header forms, locals and dynamic
scoping, and what a function with no result may and may not be used
for. It has no branches, so every body runs from line 1 to the last
line.

`50-horse-race.apl` is a target program written in pure APL\360: a
character matrix for the names, mixed output, and the conditional
branch idiom driving two functions. Its transcript is reproducible
because the random link starts from a fixed value.

`71-overstrikes.apl` forms glyphs the way a 2741 did, by striking
one character over another: log from circle and star, domino from
quad and divide, the lamp from a character that is not an APL\360
glyph at all. The file carries the backspace a 2741 sent; at a
terminal the key is Ctrl-].

`72-birds.apl` loads the BIRDS workspace from library 1 and flies
every combinator APL\360 can write, shows the limit of the table of
primitives the birds reach, and prints what cannot be written and
why. See docs/birds.md.

`83-sw-apl-commands.apl` and `84-sw-apl-commands-75.apl`, one for
each mode, show the commands sw-apl adds, which no historical system
had: )DIALECT, which names the session's mode and does not switch it.

`85-quad-input-replies.apl` and `86-quad-input-replies-75.apl` show
a reply to quad input that is not an answer: a system command runs
and the request is made again, an error is reported and the request
is made again, and )CLEAR gives the request up.

`89-life-rules.apl` checks that LIFE keeps Conway's rules, B3/S23 on
a torus: a lone cell and an overcrowded one die, three neighbors give
birth, the block stands still, the blinker blinks (across the edge
too), and the glider moves one square diagonally in four generations
and comes home after twenty-four.

`88-base-conversion.apl` converts between binary, octal, decimal and
hexadecimal with decode and encode, prints hex digits by indexing a
character vector, reads a mixed radix (hours, minutes and seconds;
pounds, shillings and pence), and shows two traps: a radix too short
for the number, and the index origin in the hex step.

`87-learn.apl` loads LEARN, the introduction in library 1, and
walks its DESCRIBE, its first and last lessons, a line one of them
suggests, and a lesson it does not have.

`81-tttml.apl` runs in (B) '75: TTTML, a machine that learns
tic-tac-toe by playing itself, loads trained, beats a random player
without a loss, plays two games read move by move with quad, and
learns again from nothing, reporting as it goes. See
docs/learn-tic-tac-toe-strategy.md.

`80-birds-75.apl` runs in (B) '75, where )LOAD 1 BIRDS takes (B)'s
own BIRDS: every bird in the list flies, reaching any function by
execute, the Mockingbird and the Sage included, and NOTHERE says what
is still missing.

`99-birds-80.apl` runs in (C) '80, where )LOAD 1 BIRDS takes (C)'s
BIRDS: DESCRIBE, NOTHERE and HOWBIRDS each show a screenful of the
TRS-80's 16 lines, then PRESS ENTER TO CONTINUE and wait for a line.

`73-set-operations.apl` builds intersection, difference, union and
unique from membership, compression and the index generator, since
APL\360 has no primitive for any of them -- on numbers and on
characters. Unique is the nub idiom, which needs the index generator
to take the shape of a vector.

`76-execute.apl` runs in (B) '75 -- its first line says so, as a
workspace's does -- and shows execute: a line built as characters
and run, its value used in an expression, an assignment and an empty
line that show nothing, and a name chosen at run time.

`77-system-variables.apl` runs in (B) '75 and shows the system
variables: the settings a clear workspace starts with, setting the
precision, the index origin and the random link by assignment, a
value a setting refuses, the line counter inside two functions, the
atomic vector, and the values kept only for compatibility.

`79-local-names.apl` shows a local name hiding a global function
for the length of a call, and the listings under a suspension
naming the global.

`78-system-functions.apl` runs in (B) '75 and shows the system
functions: a function taken as a character matrix and fixed back
into a function after the matrix is changed, a matrix the editor
could not have made and the line it faults on, a locked function
whose characters are not to be had, the classification of names,
the name list by class and by initial letter, expunging a name, and
the 5110's console control.

`75-character-equality.apl` compares characters: counting and
finding a letter, matching words with an inner product, and an outer
product against a set of letters.

`74-single-element-extension.apl` shows which arguments extend: a
scalar or a one-element array of any rank, with a scalar function;
a one-element left argument to compression, but not a scalar right
one; either argument of decode; and an axis in brackets.

`70-open-definition.apl` types eight system commands into an open
function definition: none becomes a body line, most run at once, and
the four that would store or copy a half-changed workspace are
refused. A comment, being an APL statement, does go in.

`69-no-such-function.apl` shows what a glyph used where it has no
such form answers, and what separates that from a bad argument: a
function APL\360 has not got is a SYNTAX ERROR, while a function it
has, given something outside its domain, is a DOMAIN ERROR.

`68-command-names.apl` shows how much of a command name has to be
typed: four characters for a long one, and anything after the fourth
ignored rather than forgiven, while a short name must be exact.

`67-numeric-edges.apl` walks the boundaries: the fuzz and what it
does to comparison, floor and counting; where a number stops being
exact; what `)DIGITS` bounds and what it does not; exponential form
in and out; and the point where a value is too large to keep.
`docs/parity.md` records which of these are the manual's and which
are ours.

`66-domino.apl` inverts a matrix, checks the inverse by matrix
product, solves a system, and fits a line to four points by least
squares. Its examples are chosen so that every answer is exact in
binary floating point, since a transcript prints what it is given.

`65-trouble-reports.apl` walks what a system command says when it
cannot do what was asked, and what separates the replies: INCORRECT
COMMAND is about the command, while WS NOT FOUND, OBJECT NOT FOUND
and IMPROPER LIBRARY REFERENCE are about what was asked for.

`64-library.apl` lists the shipped library with `)LIB 1`, loads a
workspace from it with `)LOAD 1 EDIT`, and fixes the off-by-one that
workspace carries on purpose -- one line found with a bracketed quad
and one line written back.

`63-names-and-groups.apl` lists what a workspace holds with `)FNS`
and `)VARS`, shows that `)VARS` reports globals even while a call's
locals are in scope, gathers names into a group and erases them
through it, and shows the one thing `)ERASE` will not take: a
function the state indicator is still holding.

`62-workspace-space.apl` shows how much room a workspace has: what a
name, a value, a character and a defined function each cost, what is
given back when a name is reassigned or the workspace cleared, and
what WS FULL looks like. What a workspace holds is bounded; what an
expression builds on the way to a result is not.

`61-save-load.apl` saves a workspace, clears, loads it back, and then
copies from it -- showing that copying takes the names but leaves the
index origin alone, which is the difference that matters.

`60-workspace.apl` names a workspace with `)WSID` and clears it with
`)CLEAR`, showing what belongs to the workspace -- names, settings,
and a suspended function -- and what a clear one starts with.

`59-sign-off.apl` is the sign-off `)OFF` prints. Its three values
come from the clock, so the reg-rs filter keeps their shape and masks
what they say.

`58-ibeams.apl` shows the I-beam system functions and what they
refuse -- a left argument, an argument out of range or not whole, an
axis bracket -- which pins the claims `docs/i-beam-reference.md`
makes. It includes the four
that read the clock: it prints their values behind a `(VARIES)` label
that the reg-rs preprocess filter masks, so the transcript shows what
an I-beam returns without pinning a number that cannot come back. See
`docs/testing.md`. It ends with the STIR idiom, which advances the
random link from the clock.

`57-quad-input.apl` reads from its own script: quad evaluating a
typed reply, quote-quad taking characters, and a prompt written with
quote-quad that shares a line with its answer.

`56-suspension.apl` shows what a failure inside a function leaves
behind: the error naming the function and line, the locals still
readable, `)SI` and `)SIV`, taking the function up again, and
clearing the state indicator.

`55-del-editor.apl` is an edit session: reopening a function,
inserting at a fractional line number, replacing and deleting lines,
displaying with the bracketed quad, editing and renaming through the
header, and locking with del-tilde.

`54-life-function.apl` is Conway's Life rewritten as functions --
GEN for one generation, RUN for a labeled loop over several --
beside the straight-line form in `51-life.apl`.

Run the corpus against the release binary:

```bash
scripts/run-samples.sh          # all samples, transcript to stdout
scripts/run-samples.sh 06       # only matching names
```

The `.deck` files are (U) '74's: punched cards, one a line, run as a
batch job with `sw-apl --mode 74 -f NAME.deck`. `99-domino-74.deck`
is the first deck of docs/mode-u.md, `99-program-74.deck` a program
with sequence numbers in columns 73-80 and data cards, and
`99-errors-74.deck` the typos a deck can hold and what the listing
says of each. Five more show what a deck can do, in the spirit of
the APL demonstrations of the day (ours; no UMD APL manual is
online): `99-life-74.deck`, Conway's life, a glider on a board that
wraps around; `99-plot-74.deck`, a sine wave plotted on the line
printer; `99-primes-74.deck`, the primes to 100, their gaps and the
twin primes; `99-stats-74.deck`, a class's scores, mean, median,
standard deviation and a bar chart; and `99-sort-74.deck`, numbers
sorted up and down and names put in alphabetical order.

`99-flat-95.apl` is (E) '95's: IBM APL2, Version 2, run by its own
binary with `sw-apl2 -f samples/99-flat-95.apl` (docs/mode-e.md). It
shows the flat language read the way APL2 reads it: each column of a
matrix formatted on its own, brackets binding before a strand, so
`4 5 6[3]` is a RANK ERROR, and statements sharing a line between
diamonds.

`99-life-95.apl` is Conway's life in (E) '95, a glider on a board that
wraps: the flat form APL\360 could write, with two temporaries, and
the one-expression APL2 form over the nine shifted boards at once.

`99-nested-95.apl` shows (E) '95's nested arrays: the Language
Reference's own display examples, enclose, disclose, first, depth,
match, the scalar functions reaching into nested items, and vector
assignment.

`99-ap126-95.apl` shows (E) '95's shared variables and auxiliary
processor 126: a control and a data variable shared and coupled,
requests and the return code vectors of the System Services
Reference's examples, characters through the data variable, the
reasons a request is refused, the list of calls, and retraction.

`99-defined-95.apl` shows (E) '95's defined functions: definitions
opened with the del in the line editor and closed with it, a header's
result, arguments and locals, a monadic call of a dyadic function, a
label and a loop by branching, lines displayed and inserted in the
editor, quad FX, quad CR and quad NC, and an error reported with the
function's name and line.

`99-workspaces-95.apl` shows (E) '95's workspaces and libraries: a
workspace saved in library 1 under a name, loaded back, copied from
in part and dropped; LIFE loaded from library 2 and run; the messages
for a clear workspace's save and a missing workspace; and sw-apl's
own DIALECT, LIBS and HELP commands.

`99-structural-95.apl` shows (E) '95's structural functions on
nested and mixed arrays, from the APL2 Language Reference's examples:
take, drop, rotate, replicate and expand with an axis and with the
prototype filling an overtake; catenate, laminate and ravel with an
axis; enclose and disclose with an axis; pick at any depth; find,
without, index of and membership by match; and grade with a
collating sequence of two rows, where spelling counts before case.

`99-operators-95.apl` shows (E) '95's operators on any function and
on nested arrays: each with primitive, defined and derived functions;
reduction and scan from the right, their results enclosed; an empty
reduction's identity; n-wise reduction; outer and inner products with
any functions; an axis on a dyadic scalar function; and Life in one
expression.

`99-selective-95.apl` shows (E) '95's selective specification: brackets
and structural functions on the left of the arrow, a whole item
replaced by pick, a selection inside a picked item, enlist selecting
every simple scalar; and enlist and index as functions.

`99-partition-95.apl` shows (E) '95's partition: a new vector where
the left argument rises, positions marked 0 left out, words split at
blanks, a level of nesting added, a matrix along its last axis or the
axis named, and the lengths that must agree.

`99-cmatrix-95.apl` shows (E) '95's matrix divide and inverse on
complex numbers: a system of equations solved, the inverse and its
identity, a least squares fit, a vector and a scalar inverted, and the
DOMAIN ERRORs for a singular matrix and for more columns than rows.

`99-execute-95.apl` shows (E) '95's execute and monadic format:
statements executed, an assignment that shows nothing, conditional
execution with no value, an error shown inside the executed statement
and at the execute, a branch from an execute in a function and one
that is a SYNTAX ERROR, and the display as a character array.

`99-format-95.apl` shows (E) '95's dyadic format: columns given a
width and a precision, decimal and scaled, with character columns
beside them; numbers laid out in pictures with fixed and floating
decorations, zero padding, a field mark and scaled form; and the
format control, its overflow fill, fill character and the decimal
point and minus sign it names.

`99-complex-95.apl` shows (E) '95's complex numbers: constants in J,
D and R notation shown in J; conjugate, magnitude, direction and the
four arithmetic functions; roots and logarithms of negative numbers;
the complex number circle functions and their inverses; equal on
both parts and order refused; a matrix with its Js aligned; floor,
ceiling and residue by LR's rectangles; factorial and binomial by the
gamma function; and decode and encode with complex radices.

`99-defined-operators-95.apl` shows (E) '95's defined operators: a
monadic one taking a defined, a primitive and a derived function; an
ambivalent dyadic one; one with an array operand; their derived
functions with each; and an operator's name class and canonical form.

`99-graphs-95.apl` shows GRAPHS, (E) '95's plotting workspace in
library 2: what it does, the data VS and AND build, a line graph, a
chart and a pie drawn through AP 126 with their return codes, a
window of one's own and a title. The page draws the pictures; the
terminal shows that each was taken.
