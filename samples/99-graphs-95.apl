⍝!MODES (E)
⍝ GRAPHS, (E)'s plotting workspace in library 2: line graphs, charts
⍝ and pies drawn through AP 126, after the APL2 GRAPHPAK guide. At the
⍝ terminal the picture is not drawn; each request's return codes show
⍝ it was taken, and the page draws it.
)LOAD 2 GRAPHS
DESCRIBE
⍝ The scaling viewport, in GRAPHPAK's virtual space of 100 by 100.
svp
⍝ VS and AND build the data PLOT takes: the number of graphs, each
⍝ graph's points, then the X's and Y's. A vector AND takes the X's of
⍝ the graph on its right.
X←0.5×⍳4
,(X*2) AND X VS X
PLOT (X*2) AND X VS X
⍝ The window PLOT chose: left, bottom, right, top.
cw
CTLGP
'GFL' CHART 3 2⍴1 4 2 5 3 6
CTLGP
'FP' PIECHART 3 1 2 4
CTLGP
⍝ A window of one's own, in w: SPLOT with S keeps it.
w←0 ¯2 10 2
'LS' SPLOT 1○(⍳60)÷6
cw
2 1.5 TITLE 'SINE'
CTLGP
RESTORE
w
)OFF
