# Citations

Every source sw-apl's behavior, documentation and workspaces refer
to. The code and the docs describe what these say in their own words;
none of them is copied into the repository. The one borrowed file the
repository does carry, the 2741 keyboard picture, is listed last with
the license it is carried under.

bitsavers refuses scripted downloads from its main host; its mirrors
carry the same files, for example
`bitsavers.informatik.uni-stuttgart.de` and
`bitsavers.trailing-edge.com`.

## APL\360 -- the (A) '70 mode

- **APL\360 User's Manual**, IBM, August 1968. The reference for
  everything the (A) mode does: the primitives, the del editor, the
  system commands, the trouble reports, and locked functions.
  <https://www.bitsavers.org/pdf/ibm/apl/APL_360_Users_Manual_Aug68.pdf>
- **APL\360 User's Manual**, GH20-0683-1, IBM, March 1970. The second
  edition. Its primitives are the 1968 edition's -- take and drop are
  in both, and domino is in neither -- and the rules checked against
  both editions so far read the same in each.
  <https://www.bitsavers.org/pdf/ibm/apl/GH20-0683-1_APL_360_Users_Manual_Mar70.pdf>
- **APL\360-OS and APL\360-DOS User's Manual**, SH20-0906-0, IBM,
  December 1970. The Program Product release (5734-XM6, 5736-XM6)
  that (A) models, and where domino comes from: it gives the keying of
  ⌹ that `data/glyphs.toml` quotes, and the line editing `[n⎕m]`
  follows ("Line editing", p. 3.18, and its example on p. A.5).
  <https://www.bitsavers.org/pdf/ibm/apl/SH20-0906-0_APL_360-OS_and_APL_360-DOS_Users_Manual_Dec70.pdf>
- **IBM APL\360-OS (5734-XM6)**, Computer History Museum catalog.
  <https://www.computerhistory.org/collections/catalog/102787847>

## The IBM 5100 family -- the (B) '75 mode

- **IBM 5110 APL Reference Manual**, SA21-9303-0, IBM, December
  1977. The reference for the (B) mode: its commands, system
  variables and functions, editor, keyboard, and its appendices on
  how the 5110 differs from the 5100 and from APLSV. The system
  variables (Chapter 5) and the order of the atomic vector
  (Appendix B) are built from it; `⎕AV`'s order is facts from the
  table, not a copy of it.
  <https://www.bitsavers.org/pdf/ibm/5110/SA21-9303-0_IBM_5110_APL_Reference_Manual_Dec1977.pdf>
- **IBM 5110 APL User's Guide**, SA21-9302-1, IBM, August 1978.
  <https://www.bitsavers.org/pdf/ibm/5110/SA21-9302-1_IBM_5110_APL_Users_Guide_Aug1978.pdf>
- **IBM 5100 APL Reference Manual**, SA21-9213-2, IBM, May 1976. The
  5100's APL, and its own appendix on how it differs from APLSV.
  <https://www.bitsavers.org/pdf/ibm/5100/SA21-9213-2_IBM_5100_APL_Reference_Manual_May1976.pdf>
- **IBM 5100**, Wikipedia: announced September 1975, the year in
  the (B) '75 mode's name. <https://en.wikipedia.org/wiki/IBM_5100>
- **IBM 5100 Portable Computer**, Datapro report M11-491-201,
  October 1975: announced 9 September 1975, for delivery beginning
  that month.
  <https://bitsavers.org/pdf/datapro/datapro_reports_70s-90s/IBM/M11-491-20_7510_IBM_5100.pdf>
- **IBM 5120**, Wikipedia: the 5120 as a 5110-class machine.
  <https://en.wikipedia.org/wiki/IBM_5120>
- **IBM Beam Spring Keyboards**, Deskthority wiki: the 5100 and 5120
  keyboards sharing a layout. <https://deskthority.net/wiki/IBM_Beam_Spring_Keyboards>
- **Ibm5100 (2297950254).jpg**, Marcin Wichary, Wikimedia Commons: a
  photograph of a 5100 keyboard; not carried, license unchecked.
  <https://commons.wikimedia.org/wiki/File:Ibm5100_(2297950254).jpg>

- **IBM 5100 APL Reference Manual**, SA21-9213-2, May 1976, as above:
  its section on the scan operator is what keeps scan in (B).

## APLSV -- what the 5100 family's APL derives from

- **APL Language**, GC26-3847-0, IBM, March 1975. The language
  APLSV implements: execute, format, and the system variables and
  functions.
  <https://www.bitsavers.org/pdf/ibm/apl/GC26-3847-0_APL_Language_Mar75.pdf>
- **APL Shared Variables (APLSV) User's Guide**, SH20-1460-1, IBM,
  March 1975. What is particular to the APLSV system: its system
  variables' values in a clear workspace, its limits, its additional
  commands, and how its function editing differs.
  <https://www.bitsavers.org/pdf/ibm/apl/SH20-1460-1_APL_Shared_Variables_Users_Guide_Mar75.pdf>
- **APL/CMS User's Manual**, SC20-1846, IBM, July 1974. Covers
  APL\360 and APLSV workspaces together.
  <https://www.bitsavers.org/pdf/ibm/apl/SC20-1846_APL-CMS_Users_Manual_197407.pdf>

## University of Maryland APL -- the (U) '74 mode

No manual of UMD APL or APL 1100 is online; `mode-u.md` says what each
of its decisions rests on.

- **Beginning of Computing and Computer Science at the University of
  Maryland**, Jack Minker, 2004, page 38: APL for the UNIVAC 1108 under
  Patrick E. Hagerty, workspaces of 16K to 256K bytes, domino, shared
  variables, and the APL print bar.
  <https://www.cs.umd.edu/sites/default/files/MinkerHistory.pdf>
- **The owner's notes**, a chat with an LLM, kept out of the
  repository (it carries the chat app's sidebar): the history, and a
  reconstructed card layout, run stream and `$` table, which
  `mode-u.md` checks and corrects.
- **ibm-1130-rs**, sw-comp-history, the owner's, MIT: the IBM 029's
  characters and card codes, `crates/punch-card-core/src/hollerith.rs`.
  The demo page draws its cards to the layout of its keypunch card,
  `components/src/components/keypunch.rs`.
  <https://github.com/sw-comp-history/ibm-1130-rs>
- **console-3D**, softwarewrighter, the owner's, MIT: the IBM 029 in
  the demo's 3D view, `pages/machines/029.glb`, built by its
  `scripts/build.py 029` (Blender, X_eTaL), with ambient occlusion
  baked in, as console-3D publishes it at commit 3911d0f (its
  `docs/live/029/ibm029.glb`).
  <https://github.com/softwarewrighter/console-3D>
- **console-3D**'s `models/029-keyboard.json` (at 6890d5a): the 029
  combination keyboard's keys, legends and places, as the owner
  measured them from the IBM 029 manual A24-3332-1 (Columbia
  University's copy), Figure 8; `pages/keys029.json`, unchanged.

## APL2 on the 3279G -- the (E) '95 mode

Read in the session scratchpad, outside the repository, with the
owner's leave; paraphrased in `mode-e.md`, never kept here.

- **An Introduction to APL2**, SH20-9229-1, IBM, December 1985 (second
  edition, Release 2 of program product 5668-899). Background: the
  language as taught, the system commands,
  the system functions and variables, and the appendix listing what
  APL2 extended, added, changed and withdrew (pages 246-253), with
  the Release 2 summary of amendments (page vii).
  <https://bitsavers.org/pdf/ibm/apl/APL2/SH20-9229-1_An_Introduction_to_APL_2_Dec85.pdf>
- **APL2 Programming: Language Reference**, SH21-1061-01, IBM,
  February 1994 (Version 2). The source of record for (E) '95: the
  language as APL2 Version 2 had it.
  <https://bitsavers.org/pdf/ibm/apl/APL2/SH21-1061-01_APL2_Programming_-_Language_Reference_199402.pdf>
- **APL2 Migration Guide**, SH21-1069-01, IBM, March 1994: APL2
  compared with VS APL, feature by feature (chapter 3), and what
  Version 2 changed from Version 1 -- which is how what came after
  Release 2 (the diamond, in Version 2 Release 2) is told apart.
  <https://bitsavers.org/pdf/ibm/apl/APL2/SH21-1069-01_APL2_Migration_Guide_V2R2_199403.pdf>
- **IBM 3270 Information Display System: Color and Programmed
  Symbols**, GA33-3056-0, IBM, September 1979: the 3279's models,
  screen sizes, seven extended colors, highlighting and character
  cell.
  <https://bitsavers.org/pdf/ibm/3278/GA33-3056-0_3270_Information_Display_System_Color_and_Programmed_Symbols_3278_3279_3287_Sep1979.pdf>
- **APL2 Programming: System Services Reference**, SH21-1054-01,
  IBM, March 1994 (Version 2 Release 2). Auxiliary processor 126, the
  GDDM processor: its control and data variables, request codes and
  return code vector, and the workspaces built on it.
  <http://bitsavers.trailing-edge.com/pdf/ibm/apl/APL2/SH21-1054-01_APL2_Programming_-_System_Services_Reference_V2R2_199403.pdf>
- **APL2 Programming: Using the Supplied Routines**, SH21-1056-01,
  IBM, March 1994. GDMX, the cover function for AP 126, with its
  examples, and the other GDDM workspaces.
  <http://bitsavers.trailing-edge.com/pdf/ibm/apl/APL2/SH21-1056-01_APL2_Programming_-_Using_the_Supplied_Routines_V2R2_199403.pdf>
- **APL2 GRAPHPAK: User's Guide and Reference**, SH21-1074-02, IBM,
  2017 (copyright 1980-2017). What GRAPHPAK's functions do, which
  GRAPHS follows in a subset of its own; its examples were made on a
  3279 Model 3, a 32 by 80 screen with an overlapping graphics field.
  <http://bitsavers.trailing-edge.com/pdf/ibm/apl/APL2/SH21-1074-02_APL2_GRAPHPAK_-_Users_Guide_and_Reference_2017.pdf>
- **APL2 at a Glance**, James A. Brown, Sandra Pakin and Raymond P.
  Polivka, Prentice Hall, 1988. A textbook of APL2 through Release 3;
  a copy the owner holds, read for examples.

## APL generally

- **APL\360**, APL Wiki. <https://aplwiki.com/wiki/APL%5C360>
- **The APL collection**, Computer History Museum Software
  Preservation Group. <https://softwarepreservation.computerhistory.org/apl/>
- **APL language features**, Try MTS: APL on the Michigan Terminal
  System. <https://try-mts.com/apl-language-features/>
- **Running APL\360 on OS/360 MVT 21.8F**, hercules-390 mailing list:
  how the library workspaces were resurrected from tape.
  <https://hercules-390.yahoogroups.narkive.com/SakfTQxp/running-apl-360-on-os-360-mvt-21-8f-resurrecting-library-workspaces>
- **Roll**, Roger Hui, Jsoftware. The Lehmer generator behind roll
  and deal, which sw-apl's matches, and J's mapping of a link onto a
  range, which sw-apl's does not. <https://www.jsoftware.com/papers/roll.htm>

## The feature history

`apl-feature-history.md` draws on these, besides the manuals above.

- **APL\1130 Primer**, C20-1697-0, IBM, 1968.
  <https://www.bitsavers.org/pdf/ibm/apl/C20-1697-0_APL_1130_Primer_1968.pdf>
- **APL80**, Phelps Gates and Ramware, undated: the manual for APL on
  the TRS-80.
  <https://archive.org/details/APL80_19xx_Phelps_Gates-Ramware>
- **APL80**, Phelps Gates and Ramware, 1980, 26 pages: a second edition
  of the manual, listed in Ira Goldklang's TRS-80 catalog, which dates
  APL80 to 1980.
  <https://www.trs-80.com/sub-publications-manuals-software-1.htm#apl80-2>
- **APL Reference**, 1502219, IBM, May 1983: IBM Personal Computer APL.
  <https://bitsavers.trailing-edge.com/pdf/ibm/pc/languages/1502219_APL_Reference_May83.pdf>
  Read for `ibm-pc-apl-plan.md`: the two displays and the libraries
  (chapter 1), AP205 and AP210 (chapter 3), the extensions (chapter 1).
- **An APL System for the IBM Personal Computer**, M. L. Tavera and
  M. Alfonseca, IBM Systems Journal 24, no. 1: the June 1983
  announcement.
  <https://bitsavers.trailing-edge.com/pdf/ibm/IBM_Systems_Journal/241/ibmsj2401H.pdf>
  Read for `ibm-pc-apl-plan.md`: the APL character set on the color
  display, and the EPROM that put it on the monochrome one.
- **An Introduction to APL2**, SH20-9229-1, IBM, December 1985.
  <https://www.bitsavers.org/pdf/ibm/apl/SH20-9229-1_An_Introduction_to_APL_2_Dec85.pdf>
- **APL2 Migration Guide**, Version 2 Release 2, IBM, 1994.
  <https://public.dhe.ibm.com/ps/products/apl2/pubs/apl2mig.pdf>

## The timeline

`apl-timeline.md` draws on these, besides the manuals above.

- **Chronology of APL**, ACM SIGAPL.
  <https://www.sigapl.org/APLChronology.php>
- **Time-sharing**, **APL\1130**, **APL.SV** and **APL2**, APL Wiki.
  <https://aplwiki.com/wiki/Time-sharing>,
  <https://aplwiki.com/wiki/APL%5C1130>,
  <https://aplwiki.com/wiki/APL.SV>, <https://aplwiki.com/wiki/APL2>
- **IBM 5110** and **IBM System/370**, Wikipedia.
  <https://en.wikipedia.org/wiki/IBM_5110>,
  <https://en.wikipedia.org/wiki/IBM_System/370>

## The BIRDS workspace

- **To Mock a Mockingbird**, Raymond Smullyan, Knopf, 1985. The birds
  and their names.
- **The Sage Bird: Y Combinators in an Eager Array Language**,
  Software Wrighter, 2026. The core aviary BIRDS draws its list from,
  and the case for Z over Y in an applicative language.
  <https://blog.softwarewrighter.com/2026/09/21/rabbit-hole-sage-y-combinator/>
- **The combinator demos**, sw-MLPL. The same birds in another
  language. <https://mlpl.softwarewrighter.com/>

## The timeline's history, besides the sources above

- **Beginning of Computing and Computer Science at the University of
  Maryland**, Jack Minker, 2004: APL 1100 for the UNIVAC 1108.
  <http://www.cs.umd.edu/projects/photohistory/retirement/MinkerHistory.pdf>
- **ISO 8485:1989** and **ISO/IEC 13751:2001**, ISO and the APL Wiki.
  <https://www.iso.org/standard/15692.html>,
  <https://www.iso.org/standard/22817.html>,
  <https://aplwiki.com/wiki/ISO_8485:1989>,
  <https://aplwiki.com/wiki/ISO/IEC_13751:2001>
- **Our History**, Dyalog: Dyalog APL v1.0 at APL83.
  <https://dyalogdev.gos.dyalog.com/?p=14520>
- **GNU APL 1.0 Released**, Savannah, 27 September 2013.
  <https://savannah.gnu.org/news/?id=7702>
- **The past and present of Futhark**, Troels Henriksen.
  <https://futhark-lang.org/blog/2021-12-19-past-and-present.html>
- **BQN's development history**, Marshall Lochbaum.
  <https://mlochbaum.github.io/BQN/commentary/history.html>
- **Kap**, **Uiua**, **TinyAPL** and **Timeline of influential array
  languages**, APL Wiki. <https://aplwiki.com/wiki/Kap>,
  <https://aplwiki.com/wiki/Uiua>, <https://aplwiki.com/wiki/TinyAPL>,
  <https://aplwiki.com/wiki/History>
- **Fortran**, **Lisp**, **ALGOL**, **COBOL** and **Forth**, Wikipedia: the
  other languages of the timeline's early years, by name and year only.
  <https://en.wikipedia.org/wiki/Fortran>,
  <https://en.wikipedia.org/wiki/Lisp_(programming_language)>,
  <https://en.wikipedia.org/wiki/ALGOL>, <https://en.wikipedia.org/wiki/COBOL>,
  <https://en.wikipedia.org/wiki/Forth_(programming_language)>
- **STSC** and **SHARP APL**, APL Wiki: APL*PLUS from 1970, SHARP APL by name
  from about 1976. <https://aplwiki.com/wiki/STSC>,
  <https://aplwiki.com/wiki/SHARP_APL>
- **I. P. Sharp Associates** and **A+ (programming language)**,
  Wikipedia. <https://en.wikipedia.org/wiki/I._P._Sharp_Associates>,
  <https://en.wikipedia.org/wiki/A%2B_(programming_language)>
- **Chronology of APL**, ACM SIGAPL, for APL*PLUS in 1970 and the
  MCM/70 shown in May 1973.
  <https://sigapl.hosting.acm.org/APLChronology.php>
- **rubenverg/tinyapl**, GitHub: its first release, 11 March 2024.
  <https://github.com/rubenverg/tinyapl>
- **History of I-APL**, J Wiki: version 1.0 in January 1988, Paul
  Chapman's interpreter for the BBC Micro and PCs, and its backers.
  <https://code.jsoftware.com/wiki/Essays/History_of_I-APL>
- **I-APL instruction manual**, Anthony Camacho, 1989: the
  machines it ran on. ISBN 9781871020045.
- **APL Collection**, York University Computer Museum: TryAPL2 on
  diskette, IBM, 1989 and 1990.
  <https://museum.eecs.yorku.ca/collections/show/16>
- **The IBM Personal Computer APL System**, M. Tavera, M. Alfonseca and
  J. Rojas, 1984, and **APL Reference**, IBM, May 1983: the Math
  Co-Processor among the requirements.
  <http://arantxa.ii.uam.es/~alfonsec/docs/artint/apl84.pdf>,
  <http://bitsavers.trailing-edge.com/pdf/ibm/pc/languages/1502219_APL_Reference_May83.pdf>

## The pictures on the landing page and the timeline

The pictures in `pages/machines/` are the owner's own: generated
from procedural 3D models the owner built, with X_eTaL and Blender,
and some edited afterward. They are not photographs and not borrowed
work. The badges they show are part of the historical machines they
depict.

## Carried in the repository, under license

- **APL-keybd2.svg**, Wikimedia Commons user Rursus, July 2007:
  the IBM 2741 APL keyboard. Carried under CC BY-SA 3.0, with an
  adaptation beside it; the license, the credit and what was changed
  are in `images/redistributed/apl-keyboard/`.
  <https://commons.wikimedia.org/wiki/File:APL-keybd2.svg>
- **APL385 Unicode**, Adrian Smith, 2016: the font the browser demo
  draws its glyphs in. Public domain, by the author's dedication;
  carried as WOFF2, converted and otherwise unchanged, with its terms
  and credit in `images/redistributed/apl385-font/`.
  <https://www.apl385.com/fonts/>
- **JuliaMono**, Cormullion, v0.63.2: the font (C) '80's screen and board
  are drawn in, the one the owner's other projects use. SIL Open Font
  License 1.1. Loaded by the page from jsDelivr's mirror of its GitHub
  release, not redistributed; offline, (C) falls back to APL385.
  <https://github.com/cormullion/juliamono>

## The 2741's printing in (A)'s demo

The owner's own projects, MIT, each © Michael A Wright:

- **ibm-1130-rs**, sw-comp-history: its printer demo's two trimmed
  samples, a key's strike (80 ms) and the space bar (120 ms), are
  `pages/sounds/key.wav` and `pages/sounds/space.wav`, unchanged, and
  (U)'s keypunch plays them too. The
  pitch varied by character is its idea too.
  <https://github.com/sw-comp-history/ibm-1130-rs>
- **text-to-sfx-gen**, softwarewrighter: its generated `thud.wav`
  (`thud_generator.py`) is `pages/sounds/return.wav`, the carriage
  return.
  <https://github.com/softwarewrighter/text-to-sfx-gen>
- **apl-horse-race**, sw-comp-history: the 2741's pace, fifteen
  characters a second with a little variation, and the green-bar
  paper drawn by CSS.
  <https://github.com/sw-comp-history/apl-horse-race>
- **console-3D**, softwarewrighter: the 2741 in the 3D view,
  `pages/machines/2741.glb` with its rig, `2741-mechanism.json`, built
  by its `just render-2741` (Blender, X_eTaL) at its pinned commits;
  how its viewer moves the carrier, tilt and spin, and its typing
  view. The model is the one with ambient occlusion baked in, at
  console-3D commit 3911d0f (its `docs/live/2741/ibm2741.glb`), and
  the four shadings follow its shading preview. three.js, which draws
  it, is carried under its own license in
  `images/redistributed/three/`.
  <https://github.com/softwarewrighter/console-3D>

## The 5100 in (B)'s 3D view

- **s5100-3D**, softwarewrighter, the owner's, MIT, © Michael A
  Wright: the IBM 5100, `pages/machines/5100.glb`, with ambient
  occlusion baked in and its screen named "5100 display screen", as
  s5100-3D publishes it at commit 50ab29c (its
  `docs/live/5100/ibm5100.glb`, built from its commit e77bd0a). Its
  proportions are taken from photographs and the museum dimensions
  s5100-3D's report names. (B) lays the session over the screen.
  three.js draws it, as for the 2741.
  <https://github.com/softwarewrighter/s5100-3D>

## The TRS-80 in (C)'s 3D view

- **console-3D**, softwarewrighter, the owner's, MIT, © Michael A
  Wright: the TRS-80 Model I with its video monitor, expansion
  interface and disk drive, `pages/machines/trs80.glb`, with ambient
  occlusion baked in, as console-3D publishes it at commit 3911d0f
  (its `docs/live/trs80/trs80.glb`). Its proportions are taken from
  photographs and the museum dimensions console-3D's report names.
  (C) lays the session over the CRT's face. three.js draws it, as for
  the 2741.
  <https://github.com/softwarewrighter/console-3D>

## The PC in (D)'s 3D view

- **console-3D**, softwarewrighter, the owner's, MIT, © Michael A
  Wright: the IBM PC with a monochrome and a color monitor,
  `pages/machines/pcdual.glb`, with ambient occlusion baked in, as
  console-3D publishes it at commit 3911d0f (its
  `docs/live/pcdual/pcdual.glb`). Its chassis follows the 5150's
  nominal dimensions; the monitors and the keyboard are taken from
  photographs, as console-3D's report says. (D) lays the session over
  the left monitor's phosphor and the color display's frame over the
  right's. three.js draws it, as for the 2741.
  <https://github.com/softwarewrighter/console-3D>

## The 3279 in (E)'s 3D view

- **console-3D**, softwarewrighter, the owner's, MIT, © Michael A
  Wright: the IBM 3279 graphics workstation, `pages/machines/3279.glb`,
  built by its `make-ibm3279.xtl` (`build_3279`; Blender 5.3, X_eTaL)
  with ambient occlusion baked in, as console-3D publishes it at
  commit 3911d0f (its `docs/live/3279/ibm3279.glb`). Its proportions are taken from photographs. (E) replaces the screen
  picture its glass carries with the session. three.js draws it, as
  for the 2741.
  <https://github.com/softwarewrighter/console-3D>
