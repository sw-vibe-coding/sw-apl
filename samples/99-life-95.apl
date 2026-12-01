⍝!MODES (E)
⍝ Conway's life in (E) '95: a glider on a 6 by 6 board that wraps at
⍝ its edges. The flat form, from the APL of the 1970s, needs two
⍝ temporaries; the APL2 form is one expression over the nine shifted
⍝ boards at once, enclosed (⊂), shifted by outer products, summed, and
⍝ taken back out with first (↑).
M←6 6↑3 3⍴0 1 0 0 0 1 1 1 1
M
M←(3=S)∨M∧4=S←(1⊖T)+(¯1⊖T)+T←M+(1⌽M)+¯1⌽M
M
M←(3=S)∨M∧4=S←(1⊖T)+(¯1⊖T)+T←M+(1⌽M)+¯1⌽M
M←(3=S)∨M∧4=S←(1⊖T)+(¯1⊖T)+T←M+(1⌽M)+¯1⌽M
M←(3=S)∨M∧4=S←(1⊖T)+(¯1⊖T)+T←M+(1⌽M)+¯1⌽M
M
M←6 6↑3 3⍴0 1 0 0 0 1 1 1 1
↑1 M∨.∧3 4=+/,¯1 0 1∘.⊖¯1 0 1∘.⌽⊂M
)OFF
