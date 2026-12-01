⍝!MODES (E)
⍝ (E) '95, APL2 Version 2: the flat language, read the way APL2 reads
⍝ it. Each column of a matrix is formatted on its own; brackets bind
⍝ before a strand; statements may share a line, set apart by diamonds.
2+3
10-2×3
÷3
3 4⍴⍳12
2 2⍴1 100 2.5 3
'CAN''T'
A←2 3 ⋄ B←10 ⋄ A+B
+/⍳10
+\⍳5
1 2 3∘.×1 2 3
1 2 3+.×4 5 6
1 0 1/'ABC'
(4 5 6)[3]
'ABCDEFGH'[8 5 1 4]
4 5 6[3]
M←3 4⍴⍳12
M[2 3;1 4]
+⌿M
⎕IO←0 ⋄ ⍳3
⎕IO←1
X←⎕←'SHOWN'
1 2 3+4 5
)WSID
)VARS
)CLEAR
)VARS
)OFF
