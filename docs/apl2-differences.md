# APL and APL2: the differences

How IBM's APL2 differs from IBM's earlier APLs (APL\360, APLSV and VS
APL), which sw-apl's (A) and (B) modes and `sw-apl2`'s (E) mode
follow. The sources are IBM's own:

- *An Introduction to APL2* (1985), its appendix of extensions,
  additions and changes;
- the *APL2 Migration Guide* (1994), which compares APL2 with VS APL;
- the *APL2 Programming: Language Reference* (1994).

All of them are paraphrased here and listed in `citations.md`. Items
marked *V2* came after Release 2 (1985), in Version 2.
`mode-e.md` says what (E) does with each, and which choices are
sw-apl's own.

## Data

| APL | APL2 |
| --- | --- |
| Flat arrays only: every item a single number or character | Nested arrays: an item may itself be an array, to any depth |
| An array is all numbers or all characters | Mixed arrays: `1 2 'X' 3` |
| Real numbers only | Complex numbers: `3J4`, with polar forms in the 1985 book; `8*÷2` and odd roots of negative numbers give complex results |
| Fill for overtake and expand is 0 or blank | Prototypes: the fill is the type of the first item, an empty array keeps its prototype, and empty arrays can be nested |

## Syntax

| APL | APL2 |
| --- | --- |
| Only numeric constants can stand side by side (`1 2 3`) | Strands: any arrays side by side make a vector, as in `A B C`, `'AB' 'CD'` and `2 (3 4) 6` |
| `4 5 6[3]` is 6 | A bracket binds to the array just on its left, so `4 5 6[3]` is a RANK ERROR; `(4 5 6)[3]` is 6 |
| One name assigned at a time | Vector assignment, `(A B)←1 2` (Release 2), and selective assignment, `(2↑V)←0` |
| A comment takes the whole line | A comment may follow code on the same line, and may follow a system command |
| One statement to a line | The diamond, `⋄`, separates statements on a line (*V2*) |
| Names of upper-case letters, digits, `∆` and underscored letters | Names may also hold lower-case letters (Release 2), `_` and `¯` |
| Parentheses around arrays only | Parentheses may also enclose functions and operators |
| The operators are fixed syntax | Operators are part of the grammar, so defined operators are possible |

## Primitive functions

Functions APL2 adds:

- Depth, `≡R`, and match, `L≡R`.
- Enclose, `⊂`, and disclose, `⊃`, each with or without an axis.
- First, `↑R`, and pick, `L⊃R`.
- Find, `L⍷R`, and without, `L~R`.
- Ravel, take and drop with an axis.
- Grade with a collating sequence as its left argument, which may be
  a matrix for a sort on several keys.

Functions APL2 changes:

- Monadic `+` is conjugate and monadic `×` is direction, because of
  complex numbers.
- The circle function takes left arguments from `¯12` to `12`.
- Domino, transpose and grade take arguments of more ranks.

## Operators

- Each, `¨`.
- N-wise reduction, as in `2+/V`.
- The outer product with any function, not only a scalar one:
  `2 3∘.⍴3 4 5`.
- An axis on any dyadic scalar function: `A+[1]B`.
- Defined operators, with headers such as `Z←L (F OP G) R`.
- Reduction and scan on nested arrays. Reducing a vector of vectors
  gives an enclosed result, and an empty reduction uses an identity
  function, so `×/0↑(1 2)(3 4)` is `⊂1 1`.

## Scalar functions

- They are pervasive: they reach into nested items, so
  `1 (2 4) 3+4 5 6` is `5 (7 9) 9`.
- Only a scalar or a one-item vector is extended to the other
  argument's shape.
- The comparison tolerance applies to residue and encode.

## Defined functions

- Every function with a left argument may also be called without one.
  The left argument's name then has no value, and `⎕NC` tests for it.
  In APL such a call was a SYNTAX ERROR.
- Of duplicate labels, the last is the one that counts.
- The four execution properties are set one by one with `⎕FX`'s left
  argument: nondisplayable, nonsuspendable, ignoring a weak
  interrupt, and turning errors into DOMAIN ERROR.
- `⎕FX` takes a vector of vectors as well as a matrix.

## Errors and resuming

- **The report:** an error shows two carets. One marks how far
  execution got; the other marks where the error happened.
- **The messages** added: AXIS ERROR, VALENCE ERROR, SYSTEM LIMIT,
  `⎕xx ERROR` and SI WARNING.
- **Resuming:**
  - `→⍳0` resumes a halted statement where it stopped.
  - `⎕L` and `⎕R` hold a failed primitive's arguments, which may be
    changed before resuming.
- **Event handling:**
  - `⎕EA`, execute alternate;
  - `⎕EC`, execute controlled (Release 2);
  - `⎕ES`, to signal an event;
  - `⎕EM` and `⎕ET`, the last error's message and type.
- **After a SYSTEM ERROR,** the workspace is saved in the user's
  library.

## System functions and variables

- **Functions added:** `⎕AF`, `⎕AT`, `⎕EA`, `⎕EC`, `⎕ES`, `⎕NA` and
  `⎕TF`.
- **Variables added:** `⎕EM`, `⎕ET`, `⎕FC`, `⎕L`, `⎕R`, `⎕NLT` (the
  national language), `⎕PR` (prompt replacement), `⎕SVE` and `⎕TZ`.
- **Session variables:** `⎕PW`, `⎕TZ`, `⎕NLT` and `⎕HT` keep their
  values across `)LOAD` and `)CLEAR`.
- **Results that changed:**
  - `⎕NC` has classes 4, an operator, and ¯1, an invalid name.
  - `⎕EX`, `⎕NC`, `⎕SVO` and `⎕SVR` give a scalar for a single name.
  - `⍞` always returns a vector.
  - `⎕AV` is in EBCDIC order.
- **Gone:**
  - The I-beams.
  - Heterogeneous output, written with semicolons.
- **`⎕SVQ`** is listed as unsupported in the 1985 book; the 1994
  reference documents it.

## Display and format

- **Display:**
  - Each column of a matrix is formatted on its own; APL gave every
    column one width.
  - Nested items are set off by blanks.
  - `⎕PW` cuts every row at the same column and continues them below.
  - Some empty arrays display on several lines.
- **Format:**
  - Monadic `⍕` formats columns on their own and takes nested and
    mixed arrays.
  - Format by example, a picture as the left argument, is added, with
    `⎕FC` choosing its decimal point, comma, fill and other
    characters.

## System commands

- **Added:**
  - `)NMS`, `)OPS`, `)SIS`, `)SINL` and `)RESET n`;
  - `)IN` and `)OUT`, for transfer files;
  - `)MCOPY`, to copy from a VS APL workspace;
  - `)EDITOR`, which offers a full-screen editor as well as the line
    editor;
  - `)HOST`, `)MORE`, `)PBS` and `)TIME`.
- **Gone:**
  - `)GROUP` and its relatives: a group is an ordinary variable,
    named in parentheses in `)COPY`, `)PCOPY` and `)ERASE`.
  - APL\360's `)ORIGIN`, `)DIGITS` and `)WIDTH`.
- **The line editor changed:** `[⎕3]` shows line 3 alone; line ranges
  are written `f-l`; `[→]` quits without fixing.

## Not in APL2

These are often taken for APL2 but came later, in J or Dyalog APL:

- trains (forks and atops);
- direct functions with `⍺` and `⍵` as their arguments: in APL2,
  `⍺` and `⍵` are characters with no meaning;
- tally, `≢`;
- the rank operator.
