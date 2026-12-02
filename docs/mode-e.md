# The (E) '95 mode

(E) '95 is IBM's APL2, Version 2, on an IBM 3279 color display under
VM/CMS, as the owner used it in the mid-1990s. The name is the owner's:
the letter E was reserved for the 3279 (2026-11-22), and the year was
moved from '85 to '95 on 2026-11-29 (`plan.md`).

This is a planning document, like `mode-b.md`, `mode-c.md` and
`mode-u.md`. It says what (E) is to be, which IBM manual each part
comes from, and where the choice is ours. Every source is listed in
`citations.md`. Each is paraphrased here, never quoted, and none is
kept in the repository.

## What governs it

- **IBM's documentation, not another APL's behavior.** The owner:
  APL2's features are to "match what IBM documentation says (not what
  gnu-apl does)". Nothing is taken from GNU APL, its code or its
  output. Where IBM's manuals are silent, the gap is named below and
  the choice is labeled **ours**.
- **The 1994 manuals are the source of record.** These are the
  Version 2 Release 2 manuals of February and March 1994:
  - the *Language Reference* (**[LR]**);
  - the *System Services Reference* (**[SSR]**);
  - *Using the Supplied Routines* (**[SR]**);
  - the *Migration Guide* (**[MG]**).

  APL2 Version 2 is what the owner used, and these are the complete
  manuals that are online.
- **The background sources.**
  - The 1985 *Introduction to APL2* (**[Intro]**) teaches the
    language and is used for examples.
  - *APL2 at a Glance* (1988) is also used for examples.
  - The GRAPHPAK guide (**[GP]**) is used for the plotting workspace.
    Its edition is from 2017, but it describes the 3279 Model 3.
  - Anything taken only from a manual later than 1995 is labeled so.
- **A separate implementation** (owner, 2026-11-28). (E) is its own
  interpreter in `components/e95/`, with its own value, lexer,
  parser, evaluator, display and session.
  - Code from the shared core may be copied in and changed there.
  - The shared core and the (A) to (D) and (U) crates are never edited
    for (E).
  - The CLI's mode switch and the timeline link only hand off to it.
  - reg-rs, run without rebasing, shows the other modes unmoved.

## The machine

- **The terminal: a 3279 Model 3** with extended color. It has 32
  rows of 80 characters and seven colors on black: red, blue, green,
  white, yellow, pink and turquoise. It highlights by underscore,
  blink or reverse video. Its character cell is 9 by 12. (The
  *3270 Color and Programmed Symbols* manual, GA33-3056-0.)
- **The setup is GRAPHPAK's.** [GP] made its examples on a 3279
  Model 3:
  - the session manager field is rows 1 to 32 by columns 1 to 79;
  - the graphics field is rows 1 to 32 by columns 1 to 80;
  - the two overlap, and one function switches between them.

  (E)'s page shows that same screen, and so does `sw-apl2 --tui` in
  a terminal: 32 rows of 80, the input line at the bottom, in the
  page's colors. A terminal smaller than that shows the last rows that
  fit. **Ours:** the session manager's own scrolling and its PF keys
  are not modeled; Alt with a key types APL characters, as on the
  page.
- **The system:** VM/CMS, as the owner used it. CMS file names (name,
  type, mode) appear only where a command takes a file, in `)IN` and
  `)OUT`.
- **The keyboard:** APL2 on a 3270 used the APL/Text keyboard. The
  page takes Unicode glyphs from the computer's keyboard and an
  on-screen keyboard, as (A) to (D) do.
  - The overstrikes of [Intro] and the printable backspace of `)PBS`
    are kept only as a reported setting: Unicode input makes them
    unnecessary. **Ours.**
  - ATTENTION is the 3270's PA2 key; on the page it is a button and a
    key. **Ours.**
- **The session manager's colors** are not given in any manual we
  have. Input, output and messages each get one of the 3279's colors:
  on the page, input is turquoise, output green and an error's message
  red, on black. **Ours.**

## The language

The language reference is [LR]. [Intro] chapters 1 and 2 give its
outline and the examples the tests start from.

### Values

- **The values:**
  - An array's items may themselves be arrays, nested to any depth.
  - Numbers and characters may be mixed in one array.
  - A mixed array whose items are all simple scalars is still simple.
- **Numbers:**
  - Numbers may be complex, written with `J` (`3J4`) and always
    displayed that way.
  - [Intro] also gives two polar forms: magnitude `R` angle in radians
    and magnitude `D` angle in degrees. Whether Version 2 keeps them
    is checked against [LR] in the step that builds numbers.
  - Monadic `+` is conjugate and monadic `×` is direction.
  - Odd roots of negative numbers are complex.
- **Depth** is 0 for a simple scalar and 1 for a simple non-scalar
  array. Each level of nesting adds one: a nested array's depth is one
  more than the greatest depth of its items.
- **Prototypes:**
  - An array's fill item is the type of its first item: every number
    made 0 and every character made blank. Overtake and expand pad
    with it.
  - An empty array keeps a prototype, so empty arrays can be nested.
  - First (`↑`) of an empty array gives its prototype.
- **Empty arguments:**
  - A derived function such as each, given empty arguments, runs a
    fill function on the prototypes to get the result's prototype.
  - A reduction of an empty array runs an identity function, so
    `×/0↑(1 2)(3 4)` is `⊂1 1`.

### Names and characters

- **Names** ([LR] chapter 3):
  - A name begins with a letter `A`-`Z` or `a`-`z`, `∆` or `⍙`.
  - Digits, `¯` and `_` may follow.
  - Upper and lower case are different letters.
  - Names beginning `S∆` or `T∆` are reserved for stop and trace
    control.
  - Distinguished names begin with `⎕`.
  - Release 2 first allowed lowercase in names ([Intro], summary of
    amendments). The underscored letters of [Intro] are not part of
    the Unicode input.
- **Literals and comments** may hold any character on the page.
- **The character set:**
  - `⎕AV` is 256 characters in EBCDIC order.
  - `⎕AF` maps characters to numbers and back, always in origin 0.
  - [LR] appendix A gives the table. It is built in `e95-system`.

### Syntax

- **Strands:** juxtaposed arrays form a vector, with each array an
  item: `2 (3 4) 6`, `A B C`, `'AB' 'CD'`.
  - Strands bind before functions, so `2+2 2+2` is `6 6`.
  - A dyadic operator's right operand is the one array or name to its
    right, not a strand.
- **Parentheses** may enclose a function or an operator expression,
  as well as an array.
- **Assignment:**
  - Vector specification: `(A B)←1 2`.
  - Selective specification: an expression that picks part of a name
    may be assigned to, as in `(2↑V)←0`. [Intro] lists it among
    APL2's extensions; [LR] gives which functions may appear.
- **Comments** may end any statement, and system commands may carry
  them too.
- **The diamond** separates statements on one line. It arrived in
  Version 2 Release 2, so (E) has it ([MG], [LR]).
- **Defined functions:**
  - Every defined function is ambivalent: one called without its left
    argument runs, and the left argument's name has no value.
  - A defined function's header may name operands: `Z←L (F OP G) R`.
- **Brackets bind tightly:** `4 5 6[3]` is a RANK ERROR ([MG]).
- **Duplicate labels:** the last of them is the one that counts
  ([MG]).

### Primitive functions and operators

Grouped by the step that builds them.

- **`e95-nested-values`:**
  - the nested value and strands;
  - depth `≡` and match `≡`;
  - enclose `⊂`, disclose `⊃` and first `↑`;
  - pervasion of the scalar functions into nested items;
  - the default display of nested arrays (below).
- **`e95-structural`:**
  - axis forms: enclose and disclose with axis, ravel with axis, and
    take and drop with axis;
  - pick `⊃`, find `⍷` and without `~`;
  - prototypes for overtake and expand;
  - grade with a character left argument, including a matrix of
    collating sequences.
- **`e95-operators`:**
  - each `¨`;
  - outer product with any function;
  - n-wise reduction;
  - an axis on any dyadic scalar function;
  - defined operators;
  - fill and identity functions;
  - inner product, conforming as [LR] gives.
- **`e95-selective`:**
  - selective specification;
  - complex numbers and the circle functions `¯12` to `12`;
  - the rest of [LR] chapter 5 not covered by the steps above.

Each step reads its own pages of [LR] chapter 5 and writes the rules
here as it goes.

### Display

[LR] chapter 2, "Display of Arrays", replaces what was measured from
[Intro]'s pages, which were inconsistent.

- **Simple vectors:**
  - Numbers are separated by one blank.
  - Characters are not separated from each other.
  - A line wider than `⎕PW` continues on the next line, indented six.
- **Simple arrays:**
  - Simple matrices and higher-rank simple arrays are not indented.
  - Each column has its own format and width. Decimal points, `E` and
    `J` align within a column.
  - A column holding a number is set off by at least one blank.
  - Planes of a rank-3 array are separated by one blank line, and one
    more line is added for each axis above that.
- **Nested arrays** are indented one space and have one trailing
  blank, and so does every nested item.
  - Character scalars and vectors in a column with numbers are
    right-justified.
  - In a column without numbers, they are left-justified.
  - The blanks between items follow the items' structure, one fewer
    for character items than for others.
- **Monadic `⍕`** gives a simple character array that looks like the
  display, apart from wrapping at `⎕PW`.

[LR]'s text layer garbles glyphs, so these rules were read from the
rendered pages, and its three examples are (E)'s tests. One of them
has a row a blank wider than the others, which is taken as a slip of
the typesetting.

How many blanks set two columns of a nested array apart is not
stated as a number in [LR]; it says only that they follow the items'
structure, one fewer for character items. **Ours**, fitted to every
example in [LR] and to [Intro]'s: each item has a weight -- none for
a character scalar, one for a number or a character vector, two for
any other vector or an enclosed item, three for a matrix (one less
for a simple character array, one more per further axis) -- and two
columns are set apart by the larger of their heaviest items'
weights.

### Errors

- **The report** is three lines:
  - the message;
  - the statement, prefixed with its function name and line number
    when it is inside a function;
  - two carets: the left one marks how far execution got, and the
    right one the function that failed. When the two fall together
    there is one caret.
- **`⎕EM` and `⎕ET`:**
  - `⎕EM` holds the report's lines.
  - `⎕ET` holds the event type, a category and a detail, from a table
    of about thirty ([Intro] chapter 4, [LR]).
- **The messages:**
  - New since APL\360: AXIS ERROR, VALENCE ERROR, SYSTEM LIMIT,
    `⎕xx ERROR` and SI WARNING.
  - Not in APL2: I-beams, and heterogeneous output with semicolons.
- **Resuming:**
  - `→⍳0` resumes a halted statement where it stopped.
  - `⎕L` and `⎕R` hold a failed primitive's arguments and may be
    reassigned before resuming.
  - `)RESET n` cuts the state indicator back by `n` entries.

## System functions and variables

[LR] chapter 6. Built in `e95-system`, apart from the ones the
earlier steps need.

- **Functions:**
  - `⎕AF`, `⎕AT`, `⎕CR`, `⎕DL`, `⎕EA`, `⎕EC`, `⎕ES`, `⎕EX`;
  - `⎕FX`, monadic and dyadic; it takes a matrix or a vector of
    vectors, and the left argument sets the four execution
    properties;
  - `⎕NA`: its associated processors are not provided, so it reports
    that the name is not associated;
  - `⎕NC`: classes `¯1` to `4`, with 4 for an operator;
  - `⎕NL`;
  - `⎕SVC`, `⎕SVO`, `⎕SVQ`, `⎕SVR`, `⎕SVS`;
  - `⎕TF`, forms 1 and 2.
- **Variables:**
  - `⎕AI`, `⎕AV`, `⎕CT`, `⎕EM`, `⎕ET`, `⎕FC`, `⎕IO`, `⎕L`, `⎕LC`,
    `⎕LX`, `⎕NLT`, `⎕PP`, `⎕PR`, `⎕PW`, `⎕R`, `⎕RL`, `⎕SVE`, `⎕TC`,
    `⎕TS`, `⎕TZ`, `⎕UL`, `⎕WA`.
  - `⎕NLT` accepts only `''`, English: any other value is reset to
    `''`, as IBM documents for an unknown language.
- **Clear workspace** ([Intro] chapters 3 and 4):

  | Variable | Value |
  |---|---|
  | `⎕CT` | `1E¯13` |
  | `⎕EM` | `3 0⍴' '` |
  | `⎕ET` | `0 0` |
  | `⎕FC` | `'.,*0_¯'` |
  | `⎕IO` | 1 |
  | `⎕LC` | `⍳0` |
  | `⎕LX` | `''` |
  | `⎕PP` | 10 |
  | `⎕PR` | `' '` |
  | `⎕RL` | 16807 |
  | `⎕SVE` | 0 |
  | `⎕L`, `⎕R` | no value |

- **Session variables** keep their values across `)CLEAR` and
  `)LOAD`:
  - `⎕PW` is 80, the 3279's width (**ours**: [Intro] says it depends
    on the terminal).
  - `⎕TZ` is the browser's offset from GMT. **Ours.**
  - `⎕NLT` is `''`.
- **Input and output:**
  - `⍞` always gives a vector.
  - `⎕PR` decides what replaces the prompt in `⍞` input.
- **Format:**
  - Monadic `⍕` handles nested and mixed arrays.
  - Dyadic `⍕` takes a width and precision, or a picture (format by
    example).
  - `⎕FC` controls the decimal point, comma, fill, overflow,
    print-as-blank and minus characters.

## System commands

[LR] chapter 10, with [Intro] chapter 3 for the messages.

- **The command set:** `)CLEAR`, `)CONTINUE`, `)COPY`, `)DROP`,
  `)EDITOR`, `)ERASE`, `)FNS`, `)IN`, `)LIB`, `)LOAD`, `)MORE`,
  `)NMS`, `)OFF`, `)OPS`, `)OUT`, `)PBS`, `)PCOPY`, `)RESET`, `)SAVE`,
  `)SI`, `)SINL`, `)SIS`, `)SYMBOLS`, `)TIME`, `)VARS`, `)WSID`.
- **Not in APL2:** `)GROUP`, `)ORIGIN`, `)DIGITS` and `)WIDTH`.
  `)SINL` replaces APLSV's `)SIV`.
- **Groups:** a parenthesized name in `)COPY`, `)PCOPY` or `)ERASE`
  stands for the names listed in that variable.
- **Time stamps:**
  - [Intro] prints them as month/day/year, the time with dots, and the
    GMT offset in parentheses.
  - `)SAVE` prints the time stamp alone, without the word SAVED.
  - `)LOAD` and `)COPY` print `SAVED` and the source workspace's time
    stamp.
- **Commands answered in kind** (all **ours**):
  - `)HOST` reports the host as CMS and runs nothing.
  - `)MSG` and `)OPR` answer `NOT SENT`.
  - `)OFF` prints a short sign-off line.
- **Libraries:**
  - Library 1 is the user's own.
  - Library 2 holds the supplied workspaces, GRAPHS among them.
  - A workspace is listed and loaded only in (E), as for the other
    modes.
- **`)MCOPY`** (copying a VS APL workspace) is left out. VS APL is
  not one of sw-apl's modes.

## Editors

- **`)EDITOR 1`**, the line editor, is the default ([Intro] chapter 3,
  [LR] chapter 9).
  - `[⎕ v]` displays the lines in `v` only; `[⎕3]` is line 3 alone.
  - Ranges are written `f-l`, `-l` and `f-`.
  - `[∆ ...]` deletes lines, and `[→]` quits without fixing.
  - Fractional line numbers are allowed.
  - `[n⎕m]` edits within a line.
  - The closing `∇` line shows the fix time.
- **`)EDITOR 2`**, the full-screen editor, fits the 3279 page. It
  follows `e95-system` if the owner wants it.
- **Named editors** (`)EDITOR name`, a host editor) are left out.

## Shared variables and auxiliary processor 126

[SSR] chapter 21.

- **The shared variables:** AP 126 passes requests to GDDM, IBM's
  graphics manager.
  - A program shares a control variable, `CTL` plus a suffix, and a
    data variable, `DAT` plus the same suffix: up to seven pairs,
    names up to 11 characters.
  - The control variable takes a request code and its numeric
    parameters. The data variable takes any character parameters and
    is set first.
  - Several requests may be joined in one assignment.
- **The answer:** reading the control variable gives `hrc rc rs nnp
  lcd np`:
  - `hrc`, the highest return code;
  - `rc` and `rs`, the request's return and reason codes;
  - `nnp`, the number of numeric results;
  - `lcd`, the length of character data returned;
  - `np`, the numeric results.
- **The codes:**
  - Request codes above 0 are GDDM calls, codes below 0 are AP 126's
    own commands, and 0 does nothing.
  - IBM's manuals give three GDDM codes: ASREAD 101, ASCPUT 424 and
    GSCOL 514.
  - The rest are in GDDM's own reference, which is not online, so
    (E)'s other codes are **ours**, listed here when `e95-ap126`
    assigns them.
  - AP 126 command 1, which looks up a call's code by its name, is
    how programs (and GRAPHS) find them.
- **What it draws on:** the page's graphics field, the 3279's eight
  colors (black among them, as the background), seven line styles
  and two widths ([GP]).

## GRAPHS

GRAPHS is (E)'s plotting workspace, `)LOAD 2 GRAPHS` (owner,
2026-11-29). It is our own equivalent of a demonstrable subset of
IBM's GRAPHPAK, written as APL2 defined functions over AP 126.

- **Modeled, not copied.** The functions do what [GP] says GRAPHPAK's
  functions of the same name do, so a reader of that manual can use
  them. None of IBM's code is copied.
- **The first subset:**
  - Line graphs: `PLOT`, `VS` and `AND`.
  - Labels: `TITLE`, `LBLX` and `LBLY`.
  - Charts: `CHART` (bars and columns) and `PIECHART`.
  - Colors: `USE`.
  - Housekeeping: `VIEW`, `RESTORE` and `ERASE`.
  - Layout: the viewport `svp` and the window `w`.
- **Later, if wanted:** `WRITE`, `DRAW`, `FILL`, `STEP`, `FREQ` and
  `FIT`, then surfaces, contours and 3-D projections.
- **The coordinates:**
  - GRAPHPAK draws in a virtual space of 100 by 100 units.
  - The default scaling viewport `svp` is `10 7 96 69`.
  - The 3279 Model 3's screen ends at `100 71.2`.
  - `w` is the window in the data's own coordinates. When `w` is not
    set, PLOT derives it from the data.
- **The data PLOT takes** need not be nested ([GP]):
  - a vector of Y-values;
  - a matrix of an X column and Y columns;
  - or the encoded array that `VS` and `AND` build: the number of
    graphs, each graph's number of points, then the points.

  So GRAPHS can run on flat APL2.

## Left out

- `⎕NA`'s associated processors (REXX, compiled programs, files as
  arrays).
- The other auxiliary processors.
- Other national languages in `⎕NLT`.
- Named editors.
- `)MCOPY`.
- Real messages to other users.
- Real host commands.
- GDDM beyond what AP 126 and GRAPHS need.
- Batch use.

## Open questions

Each is settled in the step that needs it, from [LR] or [SSR] first.

- The exact caret columns in error reports, from the rendered pages of
  [LR].
- `⎕EC`'s third item for the no-result and branch-escape codes.
- `⎕ES` with an event code not in the table: what `⎕EM`'s first line
  holds.
- The collating order of `)NMS`, `)FNS` and `⎕NL`: [Intro] shows
  letters before digits, and [LR] says `⎕AV` order.
- Whether Version 2 keeps [Intro]'s polar number forms.
- The session manager's own screen behavior on a 3279, from [SSR]
  chapter 3.
