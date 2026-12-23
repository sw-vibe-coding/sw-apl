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
- **The keys** (**ours**): Alt with a key types the 2741 typeball's
  character, and Alt with Shift the ones the typeball overstruck, so
  that every character APL2 reads has a key. `glyph-entry.md` has the
  table. The 3279's own APL keyboard is not copied.
- **The 3279 in 3D.** On the page, **3D** shows the screen in the
  3279 itself: the owner's model of the display, its pedestal and its
  keyboard (console-3D), drawn by three.js. The session's 32 rows of
  80, the input line with its cursor, and the graphics field while
  AP 126 shows a picture, are drawn onto the convex glass, as the 2D
  screen shows them; typing goes on as in 2D. **Screen** faces it,
  **Whole** shows the keyboard too, and a drag turns it. **Ours:** the
  model's proportions are taken from photographs and its keys carry no
  legends.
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
  - Numbers may be complex. [LR] chapter 2 gives three forms of a
    constant: real and imaginary parts joined by `J` (`3J4`), and the
    polar forms, magnitude `D` angle in degrees (`1D90`) and magnitude
    `R` angle in radians. Either part may be scaled: `1.2E5J¯4E¯4`.
    A constant whose imaginary part is 0, or whose angle is a whole
    number of half turns, is real.
  - Monadic `+` is conjugate and monadic `×` is direction.
  - Odd roots of negative numbers are complex.
  - See "Complex numbers" below for the functions on them.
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
  - [LR] appendix A gives the table. It is built in `e95-sysvars`.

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
  - Selective specification: an expression that selects from a name
    may be assigned to, as in `(2↑V)←0` ([LR] chapter 3).
    - The rightmost name, brackets aside, is the one assigned; any
      other mention of it in the expression is its value, so
      `((A←2)↑A)←0` takes two from the old `A`.
    - The functions select positions, not values: take, drop, ravel,
      reverse, rotate, transpose, reshape, replicate, expand and index,
      with or without an axis, and brackets, in any combination.
    - Pick and first at the name replace a whole item, whatever its
      shape; enlist at the name selects every simple scalar inside.
      What is selected inside a picked item is replaced there.
    - The right side is one item for every position, or has the
      selection's shape, ones aside; else RANK or LENGTH ERROR. A fill
      that take or expand adds is not a position and takes nothing.
    - `V[I]←N` and `M[I;J]←N` are the same, a bracket the selection.
    - Each and disclose in a selection are not implemented.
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
  - fill and identity functions;
  - inner product, conforming as [LR] gives.
- **`e95-defined-operators`:** defined operators, split from
  `e95-operators`.
- **`e95-selective`:**
  - selective specification and bracket assignment;
  - enlist `∊` and index `⌷`, with or without an axis.
- **`e95-complex`**, split from `e95-selective`: complex numbers,
  their arithmetic, powers and logarithms, and the circle functions
  `¯12` to `12`.
- **`e95-scalar-rest`**, split from `e95-complex`: floor, ceiling,
  residue, factorial and binomial on complex numbers, and decode and
  encode with them. And and or are Boolean only in APL2.
- **`e95-partition`:** partition `⊂`, with and without an axis.
- **`e95-complex-matrix`:** matrix divide and inverse `⌹` on complex
  numbers.
- **`e95-execute-format`**, split from `e95-system`: execute `⍎` and
  monadic format `⍕`.
- **`e95-format-dyadic`**, split from `e95-system`: dyadic format, by
  specification and by example, with `⎕FC`.
- **`e95-sysvars`** and **`e95-sysfns`**, split from `e95-system`: the
  system variables, and the system functions with the state indicator.

Each step reads its own pages of [LR] chapter 5 and writes the rules
here as it goes.

### Structural functions

- **Enlist** `∊R`: every simple scalar in `R`, at any depth, in
  order, a vector.
- **Index** `L⌷R`: brackets as a function. `L` has an item for each
  axis of `R`, each item that axis's index list: `2 3⌷M` is `M[2;3]`.
  With an axis, `L`'s items index the axes named and the rest are
  taken whole: `(⊂1 3)⌷[1]M` is `M[1 3;]`. It is typed Alt+Shift+K.
- **Partition** `L⊂R` and `L⊂[X]R`: each line of `R` along its last
  axis, or axis `X`, cut into vectors. A new vector starts wherever an
  item of `L` is greater than the one before it, the first compared
  with 0, and a position where `L` is 0 is left out: `1 1 2⊂'ABC'` is
  `'AB' (,'C')`, and `(' '≠X)⊂X` splits `X` into its words. `L` is a
  simple scalar or vector of nonnegative integers, extended if it has
  one item, else as long as the axis. The result has `R`'s shape but
  along that axis, as long as the number of vectors, and is one level
  deeper. `R` may not be a scalar. Partition is not among the
  functions of selective specification.

From [LR] chapter 5. (E) does these itself on every array, simple
ones too, so each has one meaning, APL2's: take, drop, reverse,
rotate, transpose, replicate, expand, catenate and laminate, ravel,
enclose and disclose with an axis, pick, index of, membership,
without, find, and grade with a collating sequence.

- **Prototypes:**
  - An array's prototype is its first item's fill: numbers 0,
    characters blank, the structure kept. An empty array keeps its
    own, so `''≡⍳0` is 0 and `3↑0⍴'AB'` is three blanks.
  - `''` is an empty vector of characters; a reshape, take, drop or
    compress to nothing keeps the prototype of its argument.
  - Overtake, expand and replicate's negative counts fill with the
    prototype. So `4↑'AB' 3` ends in two vectors of two blanks, and
    `¯6↑1 'A' 2 'B'` begins `0 0`.
  - First of an empty array is its prototype.
  - A saved workspace writes an empty array as `''`, `⍳0` or
    `0⍴⊂` its prototype, so it loads back the same.
- **An axis:**
  - It may follow take, drop, reverse, rotate, replicate, expand,
    catenate, ravel, enclose and disclose.
  - Take and drop take a count for each axis named, or with no axis
    one for each axis; a scalar is first made an array of ones.
  - A fraction laminates (`1 2,[0.5]3 4` is a two-row matrix) or, for
    ravel, puts in an axis of length 1.
  - Ravel with no axes (`,[⍳0]`) adds a last axis of length 1; with
    axes, they must be contiguous and in order, and are made one.
  - Enclose with an axis encloses the axes named, in the order named.
  - Disclose with an axis puts the items' axes where named and the
    argument's own axes in the others.
  - **Ours, for now:** an axis out of range, or named twice, is an
    INDEX ERROR, as in the shared primitives, where APL2 has AXIS
    ERROR.
- **Disclose** wants items of one rank; scalars go with any.
  `⊃(1 2)(2 2⍴⍳4)` is a RANK ERROR.
- **Replicate** takes negative counts, each putting in that many
  fill items. Expand takes only zeros and ones.
- **Pick:**
  - Each item of the left argument picks one level deeper: a scalar
    from a vector, a vector with an index for each axis from any
    other array.
  - So `3 2 4⊃'S' 'SI' ('SIR' 'SIRE')` is `E`, and
    `(⊂2 1)⊃` picks row 2, column 1 of a matrix.
  - An empty left argument picks the whole array.
- **Search by match:**
  - Index of, membership and without compare whole items by match,
    so nested items are found as wholes.
  - Find marks where the pattern begins. A pattern of lower rank has
    leading axes of length 1; one of higher rank is found nowhere.
- **Grade with a collating sequence:**
  - Each character's place is where it is first found in the
    sequence, one coordinate for each of the sequence's axes.
  - The last axis is the most significant, so with a 2-row sequence
    of lowercase over uppercase, spelling counts before case.
  - A character not in the sequence comes after all that are.
  - Equal rows keep their order, down as well as up.

### Complex numbers

From [LR] chapters 2 and 5.

- **Held:** a number is complex when its imaginary part is not 0; a
  result whose imaginary part is 0 is real again.
- **Shown** in `J` notation, each part as a real number is shown at
  `⎕PP`, however it was written. A part smaller than the other by
  more than `⎕PP` orders of magnitude is not shown: `2J3E45` shows as
  `0J3E45`, and `3E45J2` as `3E45`. In a matrix the `J`s align in a
  column, the parts aligned on either side as real numbers are.
- **The arithmetic:** add, subtract, multiply and divide; conjugate
  `+`, negative `-`, direction `×` (`Z÷|Z`, 0 for 0), reciprocal `÷`
  and magnitude `|`.
- **Powers and logarithms:** `*` and `⍟`, monadic and dyadic. `L*R`
  is `*R×⍟L` but for a whole `R`, which is repeated multiplication.
  Where there are many roots the result is the one with the smallest
  nonnegative angle, so `¯8*÷3` is `1J1.732050808`, not `¯2`, and
  `¯16*÷2` is `0J4`. The logarithm of a negative number is complex:
  `⍟¯1` is `0J3.141592654`. 0 to a power must have a nonnegative
  real power.
- **Circle functions** `L○R` for `L` from `¯12` to `12` ([LR] Figures
  17 and 18): the circular, hyperbolic and Pythagorean functions and
  their inverses, on complex `R` by the figure's formulas; `9○R` the
  real part, `10○R` the magnitude, `11○R` the imaginary part, `12○R`
  the phase; `¯9○R` is `R`, `¯10○R` the conjugate, `¯11○R` is
  `0J1×R` and `¯12○R` is `*0J1×R`. `8○R` is `(¯1-R*2)*.5`, its sign
  chosen for the first quadrant and adjusted elsewhere so the cuts
  fall where [LR] places them; `¯8○R` is `-8○R`. A real argument a
  real function cannot take -- `¯1○2`, `¯4○.5` -- gives the complex
  result.
- **Equal and not equal** compare both parts, within `⎕CT` of the
  larger magnitude; so does match.
- **Order** -- less, greater, the grades, maximum, minimum -- is for
  real numbers alone: a nonreal argument is a DOMAIN ERROR.
- **Floor** of `A+0J1×B` is a lattice point found from the floors `a`
  and `b` of the parts and the fractions `x` and `y` left over:
  `a+0J1×b` when `x+y` is less than 1, else one more in the real part
  when `x` is at least `y`, or one more in the imaginary part when it
  is not ([LR] Figure 21). So `⌊1.5J2.5` is `2J2`.
- **Ceiling** is `-⌊-R` ([LR] Figure 16): `⌈1.5J2.5` is `1J3`.
- **Residue** `L|R` is `R-L×⌊R÷L`, the floor with no tolerance, and `R`
  when `L` is 0. With a nonreal argument the result need not have the
  sign of `L`: `2|3J1` is `¯1J1`.
- **Factorial** `!R` is the gamma function of `R+1`, for any number
  but a negative integer: `!3J2` is `¯3.01154037J1.770168194`.
  **Binomial** `L!R` is `(!R)÷(!L)×!R-L`, 0 when a factorial below
  the line is of a negative integer.
- **Decode and encode** take complex numbers: `1J1⊥1 2 3 4` is `5J9`,
  and encode is by residue as [LR] defines it, so `0 3J4⊤7J10` is
  `2 1J2`.
- **And and or** are Boolean functions in APL2: there is no greatest
  common divisor or least common multiple, real or complex.
- **Matrix divide and inverse** take complex numbers: `L⌹R` is the
  least squares solution of `R+.×Z ←→ L`, a vector taken as one
  column and a scalar as 1 by 1, so with `R←2 2⍴0J1 0 0 2`, `1 4⌹R`
  is `0J¯1 2`. `⌹R` is the identity divided by `R`, a left inverse
  when `R` has more rows than columns; a vector inverts in the unit
  circle, `⌹0J1 1` being `0J¯0.5 0.5`. A singular `R`, or one with
  more columns than rows, is a DOMAIN ERROR.

### Operators

From [LR] chapter 5. An operator's operand may be any function:
primitive, defined, or derived by another operator (`⌈/¨`). A
scalar primitive reduced, scanned or in a product on a simple array
goes to the shared primitives; everything else is (E)'s own, the
operand applied item by item.

- **Each** (`f¨`) applies the function to every item, or to every pair
  of items; a scalar or one-item vector pairs with every item of the
  other. An empty each's prototype is the function applied to the
  prototypes, filled; 0 if the function will not take them.
- **Reduction** goes from the right, each step's result the next
  step's right argument, and the result is enclosed: `+/(1 2)(3 4)` is
  `⊂4 6`, and `,/'AB' 'CD'` is `⊂'ABCD'`. A line of one item is that
  item.
- **An empty reduction** gives the function's identity in the
  structure of the argument's prototype: `×/0↑(1 2)(3 4)` is `⊂1 1`.
  The scalar functions' identities are [LR]'s: 0 for `+ - | ∨ < > ≠`,
  1 for `× ÷ * ! ∧ ≤ = ≥`, the largest number for `⌊` and its negative
  for `⌈`. Any other function on an empty array is a DOMAIN ERROR.
- **Scan:** each item is the reduction of the items up to it.
- **N-wise reduction** (`n f/`) reduces each window of `n` items in a
  row; a negative `n` reverses each window first, and 0 gives one
  more identity than there are items. A window longer than the items
  by more than one is a LENGTH ERROR.
- **Outer product** (`∘.f`) applies the function to every item of the
  left with every item of the right.
- **Inner product** (`f.g`): `Z[I;J]` is `f/L[I;] g R[;J]`, the
  function `g` applied to the whole row and column. So for vectors it
  is `f/L g R`: `(1 2)(3 4)+.×(5 6)(7 8)` is `⊂26 44`.
- **Defined operators** ([LR] chapter 7):
  - The header names one operand or two; an operator always takes a
    right argument, and may be ambivalent like any defined function.
  - Its name binds as an operator: to the function or array on its
    left and, for two operands, the one on its right. A right operand
    binds before a strand, so `F OP 2 2` takes `2` as its operand;
    `F OP (2 2)` takes the vector.
  - While it runs, its operand names are local: a function operand is
    a function by that name, an array operand a variable. A function
    it calls sees them too, as it sees any local.
  - Its derived function goes anywhere a function does, to other
    operators as well (`INC TWICE¨`).
  - `⎕NC` gives 4 for an operator. Called without its operands it is
    a SYNTAX ERROR.
- **An axis on a dyadic scalar function** lays the lower-rank
  argument's axes along the axes named: `1 2+[1]2 3⍴⍳6` adds 1 to the
  first row and 2 to the second.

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

### Defined functions

[LR] chapter 7, with chapter 9 for the line editor.

- **The header** gives the name and, each optional, the result name,
  the left and right argument names, and the local names after
  semicolons (`Z←Y ROUND X;⎕IO;I`). Blanks may separate the locals
  after the first semicolon; the header is shown with semicolons.
  An operator's header names its operands in parentheses with it:
  `Z←(F OP)R` or `Z←L (F OP G) R`, shown with a blank on each side
  of the parentheses.
- **Every dyadic function is ambivalent.** Called monadically, its
  left argument name has no value: `⎕NC 'Y'` is 0, and using it is a
  VALUE ERROR. A left argument given to a function whose header has
  none is a SYNTAX ERROR (**ours**: APL2 has VALENCE ERROR, which
  `e95-sysfns` brings).
- **Local names**, the arguments and the labels included, put aside
  what they meant for the call -- a variable or a function -- and give
  it back after, so a function it calls sees them (dynamic scope). A
  localized system variable keeps its value until it is assigned.
- **Labels** are `NAME:` at the start of a line; their value is the
  line number, and of two with one name the last counts. They are
  constants: assigning one is a SYNTAX ERROR, and `⎕NC` gives 1.
- **Branching:** `→N` goes to line N of the function; a number that
  is not a line, 0 among them, ends it; an empty vector goes on to the
  next statement, on the same line after a `⋄`; a vector goes to its
  first item. A bare `→` ends the function (**ours**, until there is a
  state indicator to clear). In immediate execution a branch ends the
  line.
- **The result** is the last value given to the result name. A
  function that gave it none may still be called alone on a line; where
  its value is used it is a VALUE ERROR.
- **A value not assigned** on a function's line is displayed, as in
  immediate execution.
- **A niladic function** is called where its name stands.
- **An error in a function** is reported with the function's name and
  line, `AVERAGE[1] Z←(+/X)÷⍴X`, the caret counted from that line. With
  no state indicator yet (**ours**, until `e95-sysfns`), the function
  does not stay suspended: its local names are given back and the
  session returns to immediate execution.
- **Recursion** is limited to 100 calls deep; beyond that is WS FULL
  (**ours**).
- **Names in use:** defining a function whose name is a variable's is
  a DEFN ERROR, and assigning a function's name is a SYNTAX ERROR.
- **`⎕FX`** fixes a function from a character matrix or a vector of
  character vectors, and gives its name; or, when it cannot, the row
  at fault in the index origin -- the header's row, if the header is
  not one or names a variable. **`⎕CR`** gives a function's lines as a
  matrix, empty for a name that is not a function's. **`⎕NC`** gives
  `¯1` to 3, and **`⎕EX`** expunges a variable or a function, giving 1
  when the name is free afterward.
- **`)FNS`** lists the functions; **`)ERASE`** erases functions as well
  as variables.

## System functions and variables

[LR] chapter 6. Built in `e95-sysvars` and `e95-sysfns`, apart from
the ones the earlier steps need.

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
- **Execute** `⍎R` ([LR] chapter 5):
  - R is a simple character scalar or vector, else RANK ERROR above
    rank 1 or DOMAIN ERROR; an empty R is the empty statement.
  - Its expressions run left to right, as on a line with diamonds; a
    value not the last and not assigned is shown (**ours**: [LR] does
    not say), and the last one's is the result.
  - An empty statement, or a function that gives no result, has no
    value: `⍎''` shows nothing, and `S←⍎''` is a VALUE ERROR.
  - An assignment executed leftmost on a line shows nothing:
    `⍎'M←3 3⍴⍳9'`.
  - An error inside R is reported with R at the input indent and its
    caret, then the line with the caret under the `⍎`.
  - A branch is executed only by an execute leftmost in its statement
    and not applied by an operator: `⍎'→L1'` on a function's line
    branches, `2+⍎'→L1'` is a SYNTAX ERROR and `⍎¨'2+2' '→L1'` a
    DOMAIN ERROR.
- **Format:**
  - Monadic `⍕` handles nested and mixed arrays: a simple character
    array is itself; a simple array keeps its shape but the last axis,
    the width of its lines; a nested array is a vector when every item
    at every depth is a scalar or a vector, and otherwise a matrix of
    its display's lines. It follows `⎕PP`.
  - Format by specification, `L⍕R` with integers `L`: a width and
    precision pair for each column, one pair for every column, or a
    precision alone (width 0). A positive precision gives that many
    decimal places, 0 a whole number, and a negative one scaled form
    with that many digits and a power of ten as short as it can be
    (`4.6899E¯1`). A whole part of 0 is left out when there are places
    (`.47`). Numbers line up on the decimal point and a column is
    right-justified; a column of characters only is left-justified. R
    may hold real numbers, characters and simple character vectors;
    anything else is a DOMAIN ERROR, as `2⍕1(2 3)` is. `⎕FC[1 4 6]`
    give the decimal point, the overflow fill and the minus sign.
  - Width 0 is one more than the widest item in the column, as the
    LR's text says. The LR's printed `0⍕A` shows its first column
    without the leading blank; **ours** follows the text.
  - Format by example, `L⍕R` with a picture `L`, on simple real
    numbers, as Figure 23 gives the control characters 0 to 9 and the
    decorators. 1, 2 and 3 float a decoration by the number's sign.
    Where a field has more than one of them, each applies to its own
    side of the decimal point; where it has one, to both. A 4 shows
    the decorations on its side as entered. An 8 fills the digits'
    places with `⎕FC[3]`, and the decorations stay where they are.
    `⎕FC[1 2 3 4 5]` give the point, the comma, the fill, the
    overflow fill and the print-as-blank character.
  - The code is built from (D) '83's picture format, which reads PC
    APL's rules for 1 to 4 and 8, and it changes those rules to the
    LR's. (D) is unchanged.
  - `⎕FC` is a character vector of any length, of which format reads
    the first six; missing ones are the clear workspace's. It can be
    indexed in an assignment (`⎕FC[4]←'?'`), and a workspace keeps it.
    **Ours:** assigning `⎕FC` anything but characters is a DOMAIN
    ERROR at once, where APL2 waits and reports a `⎕FC` ERROR when
    format uses it.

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
  - (E) prints them as [LR] does: the year, month and day with
    hyphens, the time with dots, and `(GMT)`, as in
    `2026-12-05 9.43.50 (GMT)`. Its clock is Greenwich time
    (**ours**).
  - `)SAVE` prints the time stamp alone, without the word SAVED; with
    no name given, the name follows it.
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
    modes. Its file is `NAME.e.apl.ws`: APL2 that rebuilds it, the
    system variables, each variable's value and each function with
    its fix time (**ours**, as the other modes' files are).
  - At the terminal library 1 is the directory `work`; on the page it
    is the browser's storage. Library 2 is built into `sw-apl2` and
    the page alike, and `)SAVE` and `)DROP` refuse it with
    `IMPROPER LIBRARY REFERENCE` (**ours**: no one writes there).
  - The messages are [LR] chapter 11's: `NOT SAVED, THIS WS IS`,
    `WS NOT FOUND`, `WS INVALID`, `NOT FOUND:` and
    `IMPROPER LIBRARY REFERENCE`.
- **sw-apl's own commands** (**ours**): `)LIBS` lists the libraries
  by number and name, `)HELP` the commands with a line each (or one,
  as `)HELP LIB`), and `)DIALECT` answers `(E) '95`, as (A) to (D)
  answer theirs.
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
  - The closing `∇` line shows the fix time. Ours is Greenwich time,
    `2026-12-05 2.27.27 (GMT)`, where [LR] shows the local time and
    its offset, `(GMT-5)`. In the browser it is left blank.
  - The prompt is the next line's number in brackets, in six columns,
    and the text is typed after it. A line number alone, `[3]`,
    prompts for that line; text after it replaces or inserts it.
  - A del on a line, after its text or alone, closes the definition.
    If the function cannot be fixed, DEFN ERROR is shown and the
    definition stays open (**ours**).
  - `∇F` opens an existing function after its last line; a whole
    header for a function that exists is a DEFN ERROR.
- **`)EDITOR 2`**, the full-screen editor, fits the 3279 page. It
  follows `e95-sysfns` if the owner wants it.
- **Named editors** (`)EDITOR name`, a host editor) are left out.

## Shared variables and auxiliary processor 126

[SSR] chapter 21, and [LR] for `⎕SVO`, `⎕SVR` and `⎕SVC`.

- **The shared variables:** AP 126 passes requests to GDDM, IBM's
  graphics manager.
  - A program shares a control variable, `CTL` plus a suffix, and a
    data variable, `DAT` plus the same suffix: up to seven pairs,
    names up to 11 characters. AP 126 couples each at once, so
    `126 ⎕SVO` gives 2; any other processor, or a name AP 126 does not
    take, is only offered, and gives 1.
  - The control variable takes a request code and its numeric
    parameters. The data variable takes any character parameters and
    is set first.
  - Several requests may be joined in one assignment.
  - A control variable that has a value when it is shared sends it as
    a request.
  - `⎕SVC` gives AP 126's access control: 1 1 1 1 for a control
    variable, 0 0 0 0 for a data variable.
  - Retracting the control variable retracts AP 126's side of the data
    variable, so `⎕SVR` of the pair gives 2 1, as [SSR] Figure 68 shows.
  - `⎕SVO`, `⎕SVR` and `⎕SVC` take one name as a vector or several as
    the rows of a matrix.
- **The answer:** reading the control variable gives `hrc rc rs nnp
  lcd np`:
  - `hrc`, the highest return code, or 20 when AP 126 refused a
    request;
  - then, for each request, `rc` and `rs`, its return and reason
    codes; `nnp`, the number of numeric results; `lcd`, the length of
    character data returned in the data variable; and `np`, the
    numeric results.
  - An AP 126 error stops the requests after it; so does a GDDM error
    at or above the error threshold, 8 unless set.
  - The reason codes are [SSR] Figure 76's: 7 the data variable too
    short, 11 a control variable that is not a vector, 12 a request
    whose numbers run out, 13 a control variable that is not simple
    numbers, 14 a code AP 126 has not got, 21 and 23 a data variable
    that is not a vector or not characters, 41 no data variable, 61 an
    invalid parameter, 62 an invalid count or length, 66 no hard-copy
    destination.
- **The commands,** [SSR] Figure 71, are the codes below 0:
  - ¯1 lists the calls: their codes after the return code vector,
    their names in the data variable, eight characters each.
  - ¯2 to ¯6 set the error threshold, protection key, translation and
    buffer size, one at a time or together; ¯7 queries them. They
    start as [SSR] Figure 69 shows them, 8 0 1 512. Only the threshold
    changes what happens.
  - ¯8 queries fields for changes: none ever changed. **Ours:** (E)
    has no alphanumeric fields.
  - ¯9 queries the hard-copy destination: there is none, 1 66, as
    Figure 69 shows.
  - ¯10, the CHART call, needs GDDM's presentation graphics feature.
    **Ours:** (E) has not got it, and answers 1 14.
- **The GDDM calls** are the codes above 0, and 0 does nothing.
  [SSR] and the Supplied Routines give ASREAD 101 and GSCOL 514. GDDM's
  own reference, which gives the rest, is not online, so (E)'s other
  codes are **ours**:

  | Call | Code | Parameters | Does |
  | --- | --- | --- | --- |
  | ASREAD | 101 | | shows the screen; answers 0 0 0, Enter |
  | GSAREA | 501 | flag | starts an area |
  | GSCHAR | 502 | x y length, the characters | characters, their lower left at x y |
  | GSCLR | 503 | | clears the picture |
  | GSENDA | 504 | | fills the area in the color |
  | GSFLD | 505 | row column depth width | the graphics field |
  | GSLINE | 506 | x y | a line from the pen |
  | GSLT | 507 | style | the line style, 0 to 8 |
  | GSLW | 508 | width | the line width, 1 or 2 |
  | GSMOVE | 509 | x y | moves the pen |
  | GSPLNE | 510 | count, the x's, the y's | lines through the points |
  | GSSCLS | 511 | | closes a segment |
  | GSSEG | 512 | id | opens a segment |
  | GSWIN | 513 | left right bottom top | the window, 0 100 0 100 at first |
  | GSCOL | 514 | color | the color, ¯2 to 8 |
  | FSFRCE | 601 | | shows the screen without waiting |

  [SSR]'s examples also give ASTYPE 111, ASDFMT 402, ASCGET 422,
  ASCPUT 424, ASFCUR 430, FSOPEN 604 and CHFINE 799; (E) has not got
  alphanumeric fields, hard copy or the presentation graphics feature,
  and answers them 1 14. A value a call cannot take is GDDM severity
  8, return code 0. **Ours.**
- **What it draws on:** the page's graphics field, the 3279's eight
  colors (black among them, as the background), seven line styles
  and two widths ([GP]).
  - GDDM's colors are 1 blue, 2 red, 3 pink, 4 green, 5 turquoise,
    6 yellow, 7 neutral and 8 the background. **Ours:** 0, the default,
    is green, and the dash of each line style.
  - ASREAD and FSFRCE show the picture over the session's screen; a
    key or a click brings the session back. **Ours:** ASREAD answers
    Enter at once rather than waiting for it.
  - One GDDM serves every pair. **Ours.**
  - `sw-apl2` and its `--tui` show the return codes but do not draw
    the picture. **Ours.**
- **Not yet:** `⎕SVQ`, `⎕SVS` and the dyadic `⎕SVC`; each (`¨`), with
  which [SSR]'s own examples share a pair, comes with the operators.

## GRAPHS

GRAPHS is (E)'s plotting workspace, `)LOAD 2 GRAPHS` (owner,
2026-11-29). It is our own equivalent of a demonstrable subset of
IBM's GRAPHPAK, written as APL2 defined functions over AP 126.

- **Modeled, not copied.** The functions do what [GP] says GRAPHPAK's
  functions of the same name do, so a reader of that manual can use
  them. None of IBM's code is copied.
- **What it has:**
  - Line graphs: `PLOT`, `SPLOT`, `VS` and `AND`. `SPLOT`'s left
    argument takes [GP]'s `A` (no axes), `L` (labels on the axes) and
    `S` (the window `w` as set). `PLOT` is `SPLOT` with `L`, and with
    `S` when `w` is set (**ours**).
  - Charts: `CHART`, columns or, with `B`, bars; stacked or, with `G`,
    grouped; `F` filled, `f` filled and edged, `A` and `L` as for
    `SPLOT`. Each bar is `bw` of the space between bars, 0.8.
  - `PIECHART`: `F` and `f` as for `CHART`; `P` labels each slice
    with its percentage, `L` or `N` with its value. A pie chart's
    window is `svp` itself, so `TITLE` after it is placed in virtual
    space, as [GP] gets with `w←svp`.
  - Labels: `TITLE`, `LBLX` and `LBLY`. A title is centered at the
    point given, in the graph's own units. A label argument is 0, for
    the numbers in the left argument, or characters: a matrix with a
    label in each row, or a vector with `⌶` before each label after
    the first.
  - Colors: `USE`. **Ours:** `av` holds GDDM colors, not GRAPHPAK's
    attribute codes, and `USE` sets it to a vector of colors, or with
    `''` back to green, red, blue, yellow, turquoise, pink and
    neutral. There is no `COLOR`, `STYLE`, `WIDTH` or `MODE`.
  - Housekeeping: `VIEW` (ASREAD), `ERASE` (GSCLR) and `RESTORE`.
  - Layout: the scaling viewport `svp` and the window `w`.
- **Showing the picture** (**ours**): each function that draws ends
  with FSFRCE, so the picture is up as soon as it is drawn, and `VIEW`
  is needed only to see it again.
- **Not yet:** `ANNX`, `ANNY`, `AXIS`, `WRITE`, `DRAW`, `FILL`,
  `STEP`, `FREQ` and `FIT`; legends and boxes in `TITLE`; a title's
  `¨` for a new line; then surfaces, contours and 3-D projections.
- **The coordinates:**
  - GRAPHPAK draws in a virtual space of 100 by 100 units.
  - The default scaling viewport `svp` is `10 7 96 69`.
  - The 3279 Model 3's screen ends at `100 71.2`; GRAPHS sets GDDM's
    window to that, and the page draws the graphics field in the
    3279's proportions, so a pie is round whatever the page's box.
  - `w` is the window in the data's own coordinates. When `w` is not
    set, PLOT derives it from the data, out to whole steps of 1, 2 or
    5 times a power of ten, as the axes' ticks are.
  - Axes cross at 0 when 0 is in the window, else at its edge.
- **The data PLOT takes** need not be nested ([GP]):
  - a vector of Y-values;
  - a matrix of an X column and Y columns;
  - or the array that `VS` and `AND` build. **Ours:** a rank-3 array,
    so that PLOT can tell it from the others, of the number of graphs,
    each graph's number of points, then each graph's X's and Y's. A
    vector joined by `AND` to a graph of the same length takes that
    graph's X's, so `PLOT Y1 AND Y2 VS X` plots both against `X`.

  So GRAPHS runs on flat APL2, without format or indexed assignment:
  its labels are formatted by a function of its own.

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
