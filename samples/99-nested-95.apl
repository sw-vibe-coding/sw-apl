⍝!MODES (E)
⍝ Nested arrays in (E) '95, displayed as the APL2 Language Reference
⍝ (1994) shows them in its chapter 2: indented one blank with one
⍝ after; characters right-justified in a column with numbers and
⍝ left-justified in one without; columns set apart by their items'
⍝ structure.
(1 2 3) (4 5) 6 (7 8 9 10)
4 2⍴'ONE' 'TWO' 1111 22 ¯4 5 7 '?'
3 3⍴'ONE' 1111 22 'TWO' ¯4 5 'THREE' 7 '?'
3 2⍴1 2 3,(⊂4 5 6),7,⊂⊂8 9
⍝ Enclose, disclose, first, depth and match.
⊂1 2 3
⊃'ONE' 'TWO' 'THREE'
⊃(1 2) 3
↑'ONE' 'TWO'
≡'ONE' 'TWO'
≡⊂⊂1 2
'ABC'≡'ABC'
(1 2) 3≡1 2 3
⍝ The scalar functions reach into nested items.
1 (2 4) 3+4 5 6
⍝ Vector assignment.
(A B)←10 20
B A
NAMES←'BROWN' 'MCGREW' 'VAN DER MEULEN'
⍴NAMES
NAMES[2]
)OFF
