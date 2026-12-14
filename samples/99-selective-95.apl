⍝!MODES (E)
⍝ Selective specification in APL2: an expression on the left of the
⍝ arrow selects positions in the array its rightmost name names, and
⍝ the items on the right replace what is there.
M←3 4⍴'ABCDEFGHIJKL'
M[2;3]←'-'
M
M[1 3;1 4]←'*'
M
(4↑,⍉M)←'○*÷-'
M
V←10 20 30 40
(2↑V)←100 200
V
((V>30)/V)←0
V
(⌽V)←⍳4
V
⍝ Pick and first replace a whole item; enlist every simple scalar.
A←(2 3)(2 3 4 5)(10 20)
(2⊃A)←'NEW'
A
(3↑2⊃A)←'XYZ'
A
(∊A)←0
A
⍝ Enlist and index, as functions.
∊(1 2)(3 (4 5))
N←3 4⍴⍳12
2 3⌷N
(⊂1 3)⌷[1]N
)OFF
