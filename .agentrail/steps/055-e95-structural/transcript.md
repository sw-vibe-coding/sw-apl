# Transcript: step 055-e95-structural

- session: `837bcc12-de7d-448a-a103-977a7ae14f58`
- log lines: 47532–48526 (995 lines)
- log sha256: `5ee373d8eeeea9bee850ba763d70aab54240e13a57f02e2e0b264fdda26b78e7` (the log's first 48526 lines)
- commits: 51e83b4abdc97f742f7c56eb267d81d608af2470
- tokens: 154 input, 84673 output, 11165544 cache read, 966284 cache write

Prompts and replies only. Tool calls, tool results, thinking and metadata are
omitted; the full log is kept outside the repository (`agentrail sessions path`).

---

**Assistant** · 2026-12-12T01:22:26.665Z

Step 054 is pushed and the Pages deploy is running. I'll report when it's live.

---

**User** · 2026-12-12T01:22:47.247Z

<task-notification>
<task-id>bru4zjcfn</task-id>
<tool-use-id>toolu_01MHrhigkrKD4257n5HgVG5d</tool-use-id>
<output-file>/private/tmp/claude-501/-Users-mike-github-sw-vibe-coding-sw-apl/837bcc12-de7d-448a-a103-977a7ae14f58/tasks/bru4zjcfn.output</output-file>
<status>completed</status>
<summary>Monitor "Pages deploy of GRAPHS (step 054)" stream ended</summary>
<event>[{"conclusion":"success","headSha":"9bc4a45e42f9f4f54d2da85cee43056f3b3951b0"}]</event>
If this event is something the user would act on now, send a PushNotification. Routine or benign output doesn't need one.
</task-notification>

---

**Assistant** · 2026-12-12T01:22:55.713Z

GRAPHS, E's plotting workspace, is live on the E page; the deploy succeeded. To try it, type `)LOAD 2 GRAPHS`, then `DESCRIBE`, or pick one of the new GRAPHS Try examples.

**What GRAPHS does:**
- **Line graphs:** `PLOT`, `SPLOT` and `VS`/`AND`, e.g. `PLOT (1○X) AND (2○X) VS X←(⍳63)÷10`.
- **Bar and column charts:** `CHART`, stacked or grouped (`G`), as bars (`B`) or columns, filled (`F`).
- **Pie charts:** `PIECHART`, with percentages (`P`) or values (`N`) as labels.
- **Titles and axis labels:** `TITLE`, `LBLX`, `LBLY`. Plus `USE` for colors, `VIEW`, `ERASE`, `RESTORE`, and the GRAPHPAK variables `svp` and `w`.
- It's written in APL2 and follows the functions GRAPHPAK's guide describes; none of IBM's code is copied. I read the guide from your copy in `~/Documents`; nothing from it is in the repo.

**Also changed:**
- The page now draws the graphics field in the 3279 Model 3's proportions, letterboxed in its box. Before, it was stretched, which is why a pie came out oval.
- E has no `⍕` (format) or indexed assignment yet. GRAPHS formats its labels with a small function of its own and builds its arrays by catenation instead.
- To leave room for a title above a plot, lower the viewport first, e.g. `svp←10 7 96 62`.

**How it was checked:** I looked at screenshots of a plot, a chart and a pie. They caught four bugs, all fixed:
- every polyline also drew a line from the previous pen position;
- `PLOT Y1 AND Y2 VS X` didn't plot the first graph against `X`;
- the chart ticks sat at 0.5, 1.5 and so on;
- the pie was an oval.

A new page check draws a GRAPHS plot and pie. A new transcript sample was added, and the workspaces transcript was rebased because `)LIB 2` now lists GRAPHS beside LIFE. All 131 transcripts, the gates and the tests pass.

**Pushed:** 3af9d44 (GRAPHS), 3711dee (pages), 227635f (saga), 9bc4a45 (CHANGES).

**Next steps:**

| Step | What |
|---|---|
| 055 e95-structural | the remaining work on nested arrays |
| 056 e95-operators | each, and APL2's operator rules |
| 057 e95-selective | selective assignment, the remaining primitives |
| 058 e95-system | system functions and commands, `⍕` among them |

**Blockers:** none. The local preview server is running at http://127.0.0.1:8361/apl2.html.

---

**User** · 2026-12-11T22:32:06.621Z

This session is being continued from a previous conversation that ran out of context. The summary below covers the earlier portion of the conversation.


Summary:
1. Primary Request and Intent:
   - **Saga discipline:** continue the sw-apl agentrail saga on main, step by step whenever the owner says "go".
     - Each step: TDD → fmt → clippy → test → gates → commit → agentrail complete → publish if pages changed → CHANGES refresh → one push → watch the Pages deploy → step report (what was pushed, next steps, blockers).
   - **E '95 scope:** E '95 is IBM APL2 V2 on a 3279 Model 3. It is a separate implementation in components/e95 with its own binary, sw-apl2.
     - Never change the shared code or the A–D and U modes for E.
   - **Latest owner instruction:** "go", meaning work step 054-e95-graphs: GRAPHS, our own plotting workspace in library 2.
   - **Standing constraints (preserve verbatim):**
     - "ensure that downloaded materials are not re-distrubuted, i.e. gitignored or stored outside the repo entirely". The GRAPHPAK PDF at ~/Documents/SH21-1074-02_APL2_GRAPHPAK_-_Users_Guide_and_Reference_2017.pdf was extracted only to the scratchpad. Never commit it or its text; paraphrase, don't quote; cite in docs/citations.md (it is already cited there).
     - Downloads need explicit permission.
     - Never use the system python3: use `uv run --no-project python -I`.
     - just pages/publish/check-pages need `PATH=/private/tmp/claude-501/s/213111240829/scratchpad/bin:$PATH`. That holds a python3 shim, `#!/bin/sh\nexec uv run --no-project python "$@"`, already recreated in the new scratchpad; recreate it if missing.
     - NEVER run sw-install without an explicit request.
     - Don't commit cloud.png, docs/rubiks-cube-apl-eigencube.txt or docs/research3.txt.
     - Never use third-party photos.
     - American spelling.
     - Stage files by name; `git add -A .agentrail` is OK.
     - No backticks in agentrail args.
     - Clippy before tests; rerun tests after a clippy fix.
     - Expand, don't squeeze (sw-checklist: ≤25 LOC per fn, ≤4 fns per module, ≤4 modules per crate; lib.rs counts).
     - README and top-level markdown are ASCII-only.
     - User-facing docs have no "new"/"planned" framing.
     - Owner direction goes in docs/plan.md first.
     - Push once per step, watch the deploy, rerun the WHOLE run (never --failed).
     - Use the scratchpad, not /tmp; absolute paths in cd.
     - Never #[allow] or suppress.
     - Use agentrail insert for unplanned work.
     - Only one agent works in this repo.

2. Key Technical Concepts:
   - Rust multi-workspace repo; components/e95 is its own cargo workspace; reg-rs transcripts (130 tests, `scripts/reg.sh run`, `scripts/reg-seed.sh NAME`).
   - scripts/normalize-apl-output.sh masks E stamps: `YYYY-MM-DD H.MM.SS (GMT)` (alone, with a name, or after SAVED).
   - **E session:**
     - State has hooks {call, clock}.
     - Session {st, wsid: Wsid, user: User, editor}; User is web Browser (apl-e95-storage) or Dir("work").
     - Commands: session/command.rs handles CLEAR, VARS, FNS, ERASE and OFF; everything else goes to apl_e95_wscmd::command(name, args, &mut Ctx::new(...)), which falls back to apl_e95_own::command (LIBS, HELP, DIALECT), else INCORRECT COMMAND.
   - **Workspace file NAME.e.apl.ws:**
     - Line 2 is `⍝!MODES (E)`; line 3 is `⍝!SAVED stamp`.
     - Assignments run line by line; functions sit between `∇header` … `∇ stamp`.
     - Read by apl-e95-ws load(); a line that outputs anything is WS INVALID.
   - **Library 2** is built in via include_str in crates/apl-e95-library/src/supplied.rs.
   - **AP 126 / GDDM codes:**

     | Call | Code | Parameters |
     | --- | --- | --- |
     | ASREAD | 101 | |
     | GSAREA | 501 | flag |
     | GSCHAR | 502 | x y len (text in DAT) |
     | GSCLR | 503 | |
     | GSENDA | 504 | |
     | GSFLD | 505 | |
     | GSLINE | 506 | x y |
     | GSLT | 507 | |
     | GSLW | 508 | |
     | GSMOVE | 509 | x y |
     | GSPLNE | 510 | count xs ys |
     | GSWIN | 513 | left right bottom top |
     | GSCOL | 514 | color |
     | FSFRCE | 601 | |

     - Colors: 1 blue, 2 red, 3 pink, 4 green, 5 turquoise, 6 yellow, 7 neutral.
     - On the page, text is one row high (ch px), monospace; the field defaults to 80×32.
   - **E lacks (for now):** ⍕ format, indexed assignment, ⍬, ⎕AV, a character prototype (1↑0⍴'AB' gives 0), and each.
   - **E has:** labels, branching, dynamic scope (callees see caller locals), ⊤, ⍉, ↑, ↓, ∘.+, ⎕SVO (monadic gives 0 if unshared), 2○/1○, 10⍟, ∊, ≡.
   - **GRAPHPAK facts (paraphrase only):**
     - virtual space is 100×100; the default svp is 10 7 96 69; the 3279 M3 screen top-right is (100, 71.2); w is the problem window.
     - VS and AND structure data; PLOT takes a vector, a matrix (X col + Y cols) or the structured form.
     - SPLOT controls: A (no axes), L (labels), S (use w).
     - CHART controls: B (bars), G (grouped, default stacked), F fill, f fill+edge, A, L, S; bw is 0.8.
     - PIECHART controls: F, f, L/N values, P percent.
     - TITLE: P[1 2] is the center in problem coords. LBLX/LBLY: left arg positions; right arg is labels, rows, a ⌶-separated vector, or 0 for numbers.
     - USE modifies av; VIEW shows; ERASE clears; RESTORE resets.
     - After PIECHART, use w←svp before TITLE (ours: PIECHART sets cw←svp).

3. Files and Code Sections:
   - **Step 050 (done, pushed):** pages/apl2.js and pages/apl2.html (graphics return, #hint), scripts/check-pages.mjs, docs/plan.md.
   - **Step 051 e95-workspaces (done, pushed 0deb46f, 10102b6, 015e731, 75554bd; deploy success):**
     - New crates:
       - apl-e95-ws (literal.rs, read.rs, write.rs; tests/ws_tests.rs);
       - apl-e95-wscmd (lib.rs with Ctx/Wsid/command/library, save.rs with wsid/save/target/drop, load.rs with read/load/lib, copy.rs with copy/wanted/take);
       - apl-e95-library (lib.rs with SUFFIX, dir.rs with Dir(PathBuf), store.rs with the Store trait, supplied.rs; tests);
       - apl-e95-storage (wasm browser.rs and local.rs via web-sys Storage);
       - apl-e95-own (help.rs: LIBS, HELP, DIALECT).
     - Clock: now.rs (native SystemTime; wasm js_sys::Date::now via a format/parse to u64).
     - Session: workspace_tests.rs; session_tests.rs now expects `IS CLEAR WS`.
     - ws/e95/LIFE.e.apl.ws; samples/99-workspaces-95.apl plus its reg-rs files; tests/reg-rs/apl-sample-99-flat-95.out rebased.
     - scripts/check-provenance.sh allows the letter e; scripts/normalize-apl-output.sh gained the E stamp rule.
     - Docs: mode-e, parity, README, samples/README, plan.md.
     - Page: )LIB help text; ∇ added to the palette; check-pages has workspace and palette checks.
   - **Step 052 e95-keys (done, pushed 00e956f, 6d1a727, d9ed5f5, df46c08):**
     - crates/apl-e95-keys/src/layout.rs: `pub const LAYOUT: [(char,&str); 69]`.
       - Alt layer: `⋄¨¯<≤=≥>≠∨∧+×`, the letters per the typeball, `]` gives ≡, `;` gives [, `'` gives ], `,` gives ;, `.` gives :, `/` gives \.
       - Shift layer: ! ⌹ ⍒ ⍋ ⌽ ⍉ ⊖ ⍟ ⍱ ⍲ on Shift+1…0; `_` gives -; `+` gives ÷; `{` gives ←; `:` gives (; `"` gives ); E ⍷, L ⍞, H ⍙, B ⍎, N ⍕, C ⍝; `>` gives ⍀; `?` gives ⌿.
     - alt.rs glyph(key) falls back to lowercase.
     - tests/layout_tests.rs (4 tests); serde_json dependency removed; screen_tests updated (`*` now gives ⍟).
     - web wasm.rs exports alt(key) and layout().
     - pages/apl2.js: a KEYS code table, Alt via wasm.alt, keyTable(). pages/apl2.html: an "Every key" details table.
     - docs/glyph-entry.md "(E)'s keys" table; mode-e, parity, README.
     - check-pages checks every Alt and Alt+Shift key.
   - **Step 053 pages-deploy-split (done, pushed 3f7d853, 3aaaaa1, 30ec9ac):** .github/workflows/static.yml now has an upload job and a deploy job that needs it. Both deploys after it succeeded. Memory push-once-pages.md and MEMORY.md were updated.
   - **Step 054 e95-graphs (IN PROGRESS, nothing committed):**
     - ws/e95/GRAPHS.e.apl.ws was created.
       - Globals: svp←10 7 96 69, w←⍳0, av←4 2 1 6 5 3 7, bw←0.8, cw←10 7 96 69, st←10 10.
       - Public functions: DESCRIBE, RESTORE, ERASE (503), VIEW (101), USE R, PLOT R (calls ('L',(4=⍴w)/'S') SPLOT R), C SPLOT R, Y VS X (builds the rank-3 1 1 L form: G, counts, then per graph xs then ys), A AND B, C CHART R, C PIECHART R, P TITLE C, P LBLX R, P LBLY R.
       - Internal functions: ∆START (shares CTLGP/DATGP via `126 ⎕SVO 2 5⍴'CTLGPDATGP'` if unshared, then GSWIN 0 100 0 71.2), ∆GS, ∆COL, ∆TEXT (DATGP←,T then 502), ∆VX, ∆VY, ∆ENC, ∆STEP, ∆LIMITS, ∆WINDOW (uses the caller's C via dynamic scope), ∆AXES (uses lb), ∆UNDER, ∆LEFT, ∆LBL, ∆FMT (number to text).
       - Drawing functions end with ∆GS 601.
     - crates/apl-e95-library/src/supplied.rs now holds 2 entries:
       ```
       const WORKSPACES: [(&str, &str); 2] = [
           ("GRAPHS", include_str!("../../../../../ws/e95/GRAPHS.e.apl.ws")),
           ("LIFE", include_str!("../../../../../ws/e95/LIFE.e.apl.ws")),
       ];
       ```
     - The ∆LBL text line is `Z←(((+\B)=I-1)∧~B)/R ⋄ →0`.
     - Current ∆LBL:
       ```
       ∇Z←R ∆LBL PI;B;I
       I←¯1↑PI
       →(~(,R)≡,0)/TEXT
       Z←∆FMT PI[I] ⋄ →0
       TEXT:→(2=⍴⍴R)/ROWS
       B←R='⌶'
       Z←(((+\B)=I-1)∧~B)/R ⋄ →0
       ROWS:Z←R[I;] ⋄ Z←(-+/∧\⌽Z=' ')↓Z
       ∇
       ```
     - Current ∆FMT:
       ```
       ∇Z←∆FMT N;F;I;D
       F←⌊0.5+100×|N
       I←⌊F÷100 ⋄ F←100|F
       D←1++/I≥10*⍳9
       Z←'0123456789'[1+(D⍴10)⊤I]
       →(F=0)/SIGN
       Z←Z,'.','0123456789'[1+10 10⊤F]
       Z←(-+/∧\⌽Z='0')↓Z
       SIGN:Z←((N<0)/'¯'),Z
       ∇
       ```
     - CHART calls ∆BAR, which has not been written yet. The intended ∆BAR Q (c1 c2 v1 v2): X←Q[1 2 2 1], Y←Q[3 3 4 4]; swap when Hz; map with ∆VX/∆VY; draw an outline with 510 5 … when not Fl, else `501 0,509,X[1],Y[1],510 4,(1↓X),X[1],(1↓Y),Y[1],504`; if Ed, edge in color 7 after the fill.
     - agentrail step.toml files for 054 are modified (in progress).

4. Errors and fixes:
   - Step 051:
     - Literal of an enclosed scalar → scalar() helper.
     - The reader skipped a line (k=3 → 2).
     - The wasm clock: no `as` casts.
     - JS snippet files with hashed paths → switched to web-sys/js-sys.
     - sw-checklist FAIL/WARNs → split into crates and modules.
     - The provenance gate → staged LIFE and allowed mode e.
     - A check-pages scroll misread → reload first.
     - A Python edit dropped `check('the palette types its character',` → restored.
     - The flat-95 rebase was intentional (`IS CLEAR WS` per LR p.460).
   - Step 052:
     - The interrupted check-pages edit was redone.
     - The `(`/`)` typeball entries were restored.
   - Deploy:
     - "No artifacts named github-pages-N" failed 4 times.
     - `gh run rerun --failed` cannot work (it needs that attempt's upload).
     - Fixed by splitting the workflow (step 053, owner "y").
   - Step 054:
     - The first supplied.rs replace didn't match rustfmt's layout → fixed.
     - Last test run results (sw-apl2 piped):
       - )LOAD 2 GRAPHS gives SAVED; )FNS lists all functions.
       - ∆FMT 0/12.5/¯0.25/1000 are correct; ∆STEP 7 gives 1; ∆LIMITS gives ¯1 4 1.
       - ⍴1 2 3 VS 4 5 6 gives 1 1 8; AND encoding is correct; the ⌶ label split gives YY.
       - PLOT, PLOT AND/VS, TITLE, PIECHART, LBLX 'A⌶B⌶C', VIEW, ERASE, USE and RESTORE all run, CTLGP 0 0 0 0 0.
       - **Remaining failures:**
         - `0 ∆LBL 5 7 2` and `0 5 LBLY 0` give LENGTH ERROR at ∆FMT[8] `SIGN:Z←((N<0)/'¯'),Z`. N is a 1-element vector from PI[I] (I←¯1↑PI is a vector), so N<0 is a vector and the compress breaks. Fix: make I scalar (I←PI[⍴PI] or ↑¯1↑PI) and/or use N←↑N or N←1↑N in ∆FMT, e.g. `SIGN:Z←((↑N<0)/'¯'),Z`, or ensure a scalar (also check 0 ∆LBL uses positions PI without the trailing I: the positions are ¯1↓PI).
         - CHART gives VALUE ERROR because ∆BAR is undefined; write it.

5. Problem Solving:
   - Solved: )LIBS and the workspaces (051); a full key layout with the page table (052); the deploy flakiness (053).
   - Ongoing: completing and debugging GRAPHS.
   - Then:
     - a sample samples/99-graphs-95.apl, plus reg-rs seed;
     - page Try entries (")LOAD 2 GRAPHS" and e.g. "PLOT (1○X) AND (2○X) VS X←(⍳63)÷10", placed before the del example, which must stay last);
     - adjust the check-pages Try loop so `drawn` keeps the first (AP 126) picture, plus a check that the GRAPHS example draws;
     - docs: mode-e GRAPHS section (rank-3 VS/AND form, SPLOT, PLOT labels by default, USE taking colors 1–7 directly, PIECHART setting cw←svp, LBLX/LBLY right arg 0 or characters only, no ⍕ in E so GRAPHS formats numbers itself), parity row, README, samples/README;
     - library test (Supplied names include GRAPHS);
     - optionally verify the picture visually in Chrome.
   - The workspace's 2 supplied names mean )LIB 2 lists GRAPHS and LIFE; sample 99-workspaces-95 shows `)LIB 2` → output changes to "GRAPHS   LIFE", so rebase it with that reason.

6. All user messages:
   - "did you fix )LIBS and )LIB etc?"
   - "go; and include )DIALECT"
   - "eta until live demo 3279"
   - "when will live demo support )LIBS"
   - "is there any advantage to implementing Life in APL2 over APL?"
   - "the symbols list seems incomplete, missing ∇ for example"
   - "where is Alt+G decumented and what are all the other keys that have Alt+<?> versions?"
   - "yes, insert e95-keys after 051"
   - "is Alt on Mac the option key?"
   - "eta until )LIBS is live?"
   - "ok, then go on 052"
   - "status?  next steps?"
   - "go"
   - "y" (approving the split of the Pages workflow, step 053)
   - "go" (start 054 e95-graphs)

7. Pending Tasks:
   - Finish step 054-e95-graphs:
     - fix ∆FMT/∆LBL scalar handling;
     - write ∆BAR;
     - test every function;
     - sample and reg-rs (rebase 99-workspaces-95 for `)LIB 2` now listing GRAPHS);
     - page Try entries and check-pages;
     - docs (mode-e, parity, README, samples/README);
     - library test;
     - fmt → clippy → test → gates (expect 800+ passed, 4 Binary Freshness warnings) → publish (with the PATH shim) → check-pages → reg-rs → commit by name → agentrail complete → `git add -A .agentrail`, commit → gen-changes, commit → one push → watch the deploy → step report.
   - Later steps: 055 e95-structural, 056 e95-operators (each), 057 e95-selective, 058 e95-system.
   - Possibly mention later: E lacks ⍕ and indexed assignment (later steps); a Mac Option dead-key behavior is unverified.

8. Current Work:
   Step 054 e95-graphs.
   - ws/e95/GRAPHS.e.apl.ws is written and wired into library 2 (supplied.rs).
   - The release binary is built and exercised. Most functions run with CTLGP 0 0 0 0 0.
   - Two problems remain:
     - (a) a LENGTH ERROR in ∆FMT when called from ∆LBL with numeric labels, because N arrives as a 1-element vector;
     - (b) CHART fails with VALUE ERROR because ∆BAR doesn't exist yet.
   - Nothing for 054 is committed.

9. Optional Next Step:
   Continue step 054 per the owner's "go":
   - Fix ∆LBL/∆FMT. In ∆LBL use `I←↑¯1↑PI` and, for numbers, `Z←∆FMT PI[I]` with scalar I. Make ∆FMT robust with `N←↑N` at its start.
   - Add the ∆BAR function described above (with the Hz, Fl and Ed flags seen via dynamic scope from CHART).
   - Re-run the same sw-apl2 probe (`'GFL' CHART 3 2⍴1 4 2 5 3 6`, `'BL' CHART 3 1 4`, `0 5 LBLY 0`, `0 ∆LBL 5 7 2`) until all give CTLGP 0 0 0 0 0.
   - Then proceed with the sample, page Try entries and check-pages, docs, gates, publish, commit, complete, push, and watch the deploy.

If you need specific details from before compaction (like exact code snippets, error messages, or content you generated), read the full transcript at: /Users/mike/.claude/projects/-Users-mike-github-sw-vibe-coding-sw-apl/837bcc12-de7d-448a-a103-977a7ae14f58.jsonl

Of the tools listed above, you can't call these directly unless your tool list has them: WebFetch.
Continue the conversation from where it left off without asking the user any further questions. Resume directly — do not acknowledge the summary, do not recap what was happening, do not preface with "I'll continue" or similar. Pick up the last task as if the break never happened.

The messages after this summary are the most recent messages from before compaction, kept verbatim. The summary was written without seeing them, so something it says has not happened yet may already have happened in them.

go

---

**Assistant** · 2026-12-12T04:17:03.808Z

Starting step 055 (structural primitives for E); surveying how E dispatches primitives.

Step 055 begun. I'm reading APL2's Language Reference (extracted to the scratchpad only) and checking which structural primitives E already handles, to plan the work.

Still on step 055: I've read the LR rules for pick and grade with a collating sequence; now checking ravel, enclose and disclose with axis, then I'll write tests and code.

Writing the step 055 design now: E's own structural functions over items of any kind, plus a prototype for empty arrays.

Prototype field added to E's arrays, and it builds. Next: the failing tests for the structural functions.

Confirmed. Fixing three of my expectations, then building the crates.

Now the axis crate (frames, axis arguments, prototypes):

Axis crate written. Now take, drop, reverse and rotate:

Pick, enclose and disclose with an axis are written. Now the search functions (index of, membership, without, find, collating grade):

Now updating the nest crate: matching compares empty arrays' prototypes, and disclose rejects items of different ranks.

Now the router in the native crate, so every structural function reaches E's own code:

Most pass. Two expectations were mine and wrong: `'AA' ,'B'` is a catenation, and `(3 2) 4⊃` is rightly a RANK ERROR. Fixing those, and making an empty string literal carry a character prototype:

That one is my test again: `1↑` gives a one-item vector, not a scalar.

Clippy is clean. Running the whole E test suite:

One workspace test fails: an empty array doesn't round-trip through a saved workspace with its prototype. Checking how the writer spells an empty array:

The writer spells every empty array as `''`, which now reads back as characters. Teaching it to write `⍳0`, `''` or `0⍴⊂…` by prototype:

All E tests pass. Now the transcripts and sw-checklist:

Gates pass with four new function-length warnings; I'll split those functions to clear them.

All clean. Writing the transcript sample:

The sample runs as the LR describes. Seeding its transcript, then the docs:

`↑` of an empty array should give its prototype too; fixing that and adding a test:

Passing. Now the docs:

Gates pass with only the 4 expected warnings. Release build, full tests and transcripts, then publishing the page:

Everything passes. Committing, completing the step and pushing:
