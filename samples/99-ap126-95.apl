⍝!MODES (E)
⍝ Shared variables and auxiliary processor 126, the GDDM processor,
⍝ as the APL2 System Services Reference (1994) chapter 21 describes
⍝ them. Share a control and a data variable; AP 126 couples both.
126 ⎕SVO 2 6⍴'CTL126DAT126'
⎕SVC 2 6⍴'CTL126DAT126'
⍝ ASREAD, request code 101: hrc rc rs nnp lcd np (Figure 68).
CTL126←101
CTL126
⍝ Two requests in one: query four options, then the hard-copy
⍝ destination, which there is none of (Figure 69).
CTL126←¯7 4,¯9
CTL126
⍝ Characters go in the data variable first: GSCHAR at 10 90, then
⍝ a line in red (GSCOL 514 is IBM's code; the rest are ours).
DAT126←'SALES'
CTL126←502 10 90 5,514 2,509 0 0,506 100 100,101
CTL126
⍝ What AP 126 refuses: a code it has not got, characters short.
CTL126←999
CTL126
CTL126←502 0 0 9
CTL126
⍝ Command 1 lists the calls: their codes, and their names in eight.
CTL126←¯1
3↑5↓CTL126
24↑DAT126
⍝ Retracting the control variable retracts AP 126's side of both.
⎕SVR 2 6⍴'CTL126DAT126'
⎕SVO 'CTL126'
)OFF
