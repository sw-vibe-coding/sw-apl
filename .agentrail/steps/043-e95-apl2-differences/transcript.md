# Transcript: step 043-e95-apl2-differences

- session: `837bcc12-de7d-448a-a103-977a7ae14f58`
- log lines: 40991–41079 (89 lines)
- log sha256: `8a3a026e157bc36cc8cc6e1a79e3edfb578ecc0f5fef114cbb4725d9fc275b92` (the log's first 41079 lines)
- commits: a78435365863867f86015a92b4ab5f1da3fd4c1c
- tokens: 22 input, 11199 output, 2915028 cache read, 3205 cache write

Prompts and replies only. Tool calls, tool results, thinking and metadata are
omitted; the full log is kept outside the repository (`agentrail sessions path`).

---

**Assistant** · 2026-12-01T02:10:21.986Z

Step 042 is complete and pushed.

**What was pushed:**
- `bedc85d`: `sw-apl2`, E '95's own interpreter and binary in `components/e95` (eleven crates).
  - It has APL2's array, whose items may be arrays.
  - It binds statements as APL2 does: brackets first, then a dyadic operator's right operand, then strands.
  - It has the display with each column formatted on its own, the flat language through the shared primitives (used unchanged), errors, and `)CLEAR`, `)WSID`, `)VARS`, `)ERASE` and `)OFF`.
  - `sw-apl` and the shared code are untouched.
  - Two E samples went into reg-rs: `99-flat-95`, and `99-life-95`, which records today's SYNTAX ERROR for the one-line Life.
  - The parity table has an E section.
- `587f375`: the saga record. `c1bc8c8`: the CHANGES.md refresh.
- **Checks:** fmt, clippy and tests pass, and so do the gates, with 4 expected warnings: the Binary Freshness ones, one more now for `sw-apl2`.
- **reg-rs:** 126 of 126 pass, the 124 earlier transcripts unrebased.
- **Push:** I pushed twice, the second time for the CHANGES refresh. `pages/` didn't change, so both deploys publish the same site.

**Try it:** `just release`, then `target/release/sw-apl2`.

**Next steps:**
- 043 `e95-nested-values`: nested display as the 1994 reference gives it, plus enclose, disclose, first, depth, match and `(A B)←…`. That's where the first real APL2 idioms start working.
- Then 044 (the live page), 045 (the TUI), 046–047 (AP 126 and GRAPHS), and 048–051 (the rest of the language).

**Blockers:** none.

---

**User** · 2026-12-01T02:10:29.573Z

what is the story with trains, fork, atop, etc.?

---

**Assistant** · 2026-12-01T02:10:45.179Z

**Short version: trains aren't APL2, so E '95 won't have them.** IBM's APL2 manuals, through Version 2, define no meaning for functions written side by side, and E follows IBM's documentation.

**Where trains come from** (from memory; I haven't checked these dates against sources):
- **1989:** Ken Iverson and Eugene McDonnell's paper *Phrasal Forms*, at the APL89 conference, proposed the **fork** `(f g h)` and the **hook** `(g h)`.
  - In a fork, `x (f g h) y` means `(x f y) g (x h y)`. The classic example is the mean, `+/ ÷ #` in J.
  - In a hook, `x (g h) y` means `x g (h y)`.
- **1990:** J built them in from the start, as Iverson and Hui's successor to APL. That's where they became everyday style.
- **2014:** Dyalog APL 14.0 added trains to APL. A 3-train is a fork as in J, but a 2-train is an **atop**, `(g h) y` meaning `g (h y)`, not J's hook. Dyalog later added the operators `⍤` (atop) and `⍥` (over) in version 18.
- **Later APLs:** NARS2000, BQN, Kap, TinyAPL and others have trains in some form; BQN made them central.

**In APL2:**
- No trains, forks, hooks, atop or function composition. The jot `∘` appears only in the outer product `∘.f`.
- `⍤` exists in APL2's character set only as a decorative character, with no function.
- The APL2 way is a defined function, or writing the argument twice. For the mean: `(+/V)÷⍴V`, or `Z←MEAN R` with the body `Z←(+/R)÷⍴R`. APL2 has no tally `≢` either; that's Dyalog's.

**For `sw-apl2`:** something like `(+/÷⍴)V` will give an error, likely SYNTAX ERROR, since IBM documents no meaning for it; I'll check the exact error against the 1994 reference when defined functions are built. I can add a sample that pins whatever that error turns out to be.

If you want trains somewhere in sw-apl, they'd belong to a different mode modeled on Dyalog or J, not E. Say if you'd like that recorded in the plan as a possible future mode.

---

**User** · 2026-12-01T02:12:04.250Z

but what about alpha and omega arguments?  are they in APL2?

---

**Assistant** · 2026-12-01T02:12:14.945Z

**No.** APL2 arguments always have names you choose in the header, as in `Z←L FN R`; `⍺` and `⍵` are not used for arguments.

**What the sources say:**
- **The 1985 *Introduction to APL2*** (page 11, the character set chart) lists alpha `⍺` and omega `⍵` among the characters that are **decorators only**, with no assigned meaning. The book notes outright that they are not used for arguments in APL2.
- **The 1994 *Language Reference*** gives `⍺` and `⍵` no role in Version 2 either. They are in the character set, but not allowed in names and with no meaning as functions.

**Where `⍺` and `⍵` arguments come from** (from memory, not checked against sources):
- **Iverson's direct definition** in the 1970s: in his teaching books he wrote functions as one-line definitions using `⍺` and `⍵` for the left and right arguments. That was notation on paper and in some research systems, not in IBM's APL products.
- **Dyalog's dfns**, from John Scholes in the 1990s, made it everyday APL: `{⍺+⍵}`, with `⍺⍺` and `⍵⍵` for operands and `∇` for recursion. That is where most people meet `⍺` and `⍵` today, alongside trains.

**In `sw-apl2`:** `⍺` and `⍵` already give a SYNTAX ERROR, because they are neither function glyphs nor name characters. That matches APL2. The APL2 equivalents arrive with defined functions in step 049:
```
∇Z←L PLUS R
Z←L+R
∇
```
APL2 also lets that function be called with just a right argument; `L` then has no value, and `⎕NC 'L'` tests for that.

Like trains, dfns would belong to a Dyalog-style mode, not E. Should I record dfns and trains together in the plan as a possible future mode?

---

**User** · 2026-12-01T02:12:30.939Z

list the differences between APL and APL2

---

**Assistant** · 2026-12-01T02:12:55.325Z

Here "APL" means IBM's earlier APLs: APL\360, APLSV and VS APL. The list comes from the 1985 *Introduction to APL2* (its appendix of extensions, additions and changes), the 1994 *Migration Guide* (APL2 compared with VS APL) and the 1994 *Language Reference*, all paraphrased. Items marked *V2* arrived after Release 2 (1985), in Version 2.

## Data

| APL | APL2 |
|---|---|
| Flat arrays only: every item a single number or character | **Nested arrays**: an item may itself be an array, to any depth |
| An array is all numbers or all characters | **Mixed arrays**: `1 2 'X' 3` |
| Real numbers only | **Complex numbers**: `3J4` (and polar forms in the 1985 book); `8*÷2` and odd roots of negatives give complex results |
| Fill for overtake and expand is 0 or blank | **Prototypes**: fill is the first item's type, empty arrays remember theirs, and empty arrays can be nested |

## Syntax

| APL | APL2 |
|---|---|
| Only literal numbers can sit side by side (`1 2 3`) | **Strands**: any arrays side by side make a vector, as in `A B C`, `'AB' 'CD'` and `2 (3 4) 6` |
| `4 5 6[3]` gives 6 | Brackets bind to the array just on their left, so `4 5 6[3]` is a **RANK ERROR** |
| Assign one name | **Vector assignment** `(A B)←1 2` (Release 2) and **selective assignment** `(2↑V)←0` |
| A comment must take the whole line | A comment may **follow code** on the same line, and may follow system commands |
| One statement per line | **Diamond** `⋄` separates statements (*V2*) |
| Names: uppercase letters, digits, `∆` and underscored letters | Names may also use **lowercase**, `_` and `¯` (Release 2) |
| Parentheses only around arrays | Parentheses may also enclose **functions and operators** |
| Operators are fixed syntax | Operators are part of the grammar, so **defined operators** are possible |

## New primitive functions

- **Depth** `≡R` and **match** `L≡R`.
- **Enclose** `⊂` and **disclose** `⊃`, with or without an axis.
- **First** `↑R` and **pick** `L⊃R`.
- **Find** `L⍷R` and **without** `L~R`.
- Ravel, take and drop **with an axis**.
- **Grade with a collating sequence** given as the left argument, which may be a matrix.

Some existing functions also got new meanings:
- Monadic `+` is now conjugate and monadic `×` is direction.
- Circle takes `¯12` to `12`.
- `⌹`, `⍉` and grade accept more ranks.

## Operators

- **Each** `¨`.
- **N-wise reduction**, `2+/V`.
- **Outer product with any function**, not only scalar ones: `2 3∘.⍴3 4 5`.
- **An axis on any dyadic scalar function**, e.g. `A+[1]B`.
- **Defined operators**, with headers like `Z←L (F OP G) R`.
- **Reduce and scan work on nested arrays.** Reducing a vector of vectors gives an enclosed result, and empty reductions use identity functions, so `×/0↑(1 2)(3 4)` is `⊂1 1`.

## Scalar functions

- **Pervasive:** they reach into nested items, so `1 (2 4) 3+4 5 6` is `5 (7 9) 9`.
- **Stricter extension:** only scalars and one-item vectors extend.
- **`⎕CT` applies implicitly** to residue and encode.

## Defined functions

- **Ambivalent:** every function with a left argument may also be called without one. The left name then has no value, and `⎕NC 'L'` tests for it. In APL that was a SYNTAX ERROR at the call.
- **Duplicate labels:** the last one wins.
- **Locking in parts:** `⎕FX`'s left argument sets the four execution properties (nondisplayable, nonsuspendable, ignores weak interrupts, converts errors to DOMAIN ERROR) one by one.
- **`⎕FX` input:** it also takes a vector of vectors, not only a matrix.

## Errors and resuming

- **Two carets:** one shows how far execution got, the other where the error happened.
- **New messages:** AXIS ERROR, VALENCE ERROR, SYSTEM LIMIT, `⎕xx ERROR`, SI WARNING.
- **Resuming:** `→⍳0` resumes a halted statement exactly where it stopped. `⎕L` and `⎕R` hold a failed primitive's arguments and can be fixed first.
- **Event handling:**
  - `⎕EA` (execute alternate);
  - `⎕EC` (execute controlled, Release 2);
  - `⎕ES` (signal an event);
  - `⎕EM` and `⎕ET` (the last error's message and type).
- **After a SYSTEM ERROR** the workspace is saved to your library.

## System functions and variables

- **New functions:** `⎕AF`, `⎕AT`, `⎕EA`, `⎕EC`, `⎕ES`, `⎕NA` and `⎕TF`.
- **New variables:** `⎕EM`, `⎕ET`, `⎕FC`, `⎕L`, `⎕R`, `⎕NLT` (national language), `⎕PR` (prompt replacement), `⎕SVE` and `⎕TZ`.
- **Session variables:** some keep their values across `)LOAD` and `)CLEAR`: `⎕PW`, `⎕TZ`, `⎕NLT` and `⎕HT`.
- **Changed results:**
  - `⎕NC` has classes 4 (operator) and ¯1 (invalid name).
  - `⎕EX`, `⎕NC`, `⎕SVO` and `⎕SVR` give scalars for a single name.
  - `⍞` always returns a vector.
  - `⎕AV` is in a different order (EBCDIC).
- **Removed:** the I-beams and heterogeneous output (the semicolon form). `⎕SVQ` is listed as unsupported in the 1985 book but documented in 1994.

## Display and format

- **Display:**
  - Each column of a matrix is formatted on its own; APL used one width for all columns.
  - Nested items are set off by blanks.
  - `⎕PW` cuts all rows at the same column and continues them below.
  - Some empty arrays display on several lines.
- **Format:**
  - Monadic `⍕` formats columns independently and handles nested and mixed arrays.
  - **Format by example** (picture format) is new, controlled by `⎕FC`.

## System commands

- **New:** `)NMS`, `)OPS`, `)SIS`, `)SINL`, `)RESET n`, `)IN` and `)OUT` (transfer files), `)MCOPY` (copy from VS APL), `)EDITOR`, `)HOST`, `)MORE`, `)PBS`, `)TIME`, and the full-screen editor (`)EDITOR 2`).
- **Gone:** `)GROUP` and its relatives (groups are now ordinary variables named in parentheses), and APL\360's `)ORIGIN`, `)DIGITS` and `)WIDTH`.
- **The line editor changed:** `[⎕3]` now shows line 3 alone, and there are line ranges and a quit command `[→]`.

## Not in APL2, despite what many expect

Trains (forks and atops), dfns with `⍺` and `⍵`, tally `≢`, the rank operator and `⎕IO`-free key operators all came later, in J or Dyalog, not in IBM APL2.

This is a summary. The full detail, with the open questions, is in `docs/mode-e.md`.

---

**User** · 2026-12-01T02:14:37.797Z

capture this in ./docs/apl2-differences.md
