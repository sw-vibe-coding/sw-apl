⍝!MODES (E)
⍝ The structural functions of APL2 on nested and mixed arrays, as the
⍝ APL2 Language Reference gives them: with an axis, pick, find,
⍝ without, grade with a collating sequence, and the prototype that
⍝ fills an overtake or an expand.
⍝ Take and drop with an axis, and an overtake filled with the
⍝ prototype: the first item's, with its numbers 0 and its characters
⍝ blanks.
M←3 4⍴⍳12
2↑[1]M
¯2↑[2]M
1↓[2]M
4↑'AB' 3
¯6↑1 'A' 2 'B'
⍝ An empty array keeps its prototype.
''≡⍳0
3↑0⍴'AB'
⍝ Reverse, rotate, replicate and expand on any array.
⌽'AB' 3 (1 2)
1 0⌽[1]2 2⍴⍳4
1 0 1/'AB' 3 (1 2)
1 ¯2 1/1 2
1 0 1\'AB' (1 2)
1 0 1⍀2 2⍴⍳4
⍝ Catenate, laminate and ravel with an axis.
1 2,[0.5]3 4
1 2,[1.5]3 4
⍴,[2 3]3 2 4⍴⍳24
⍴,[⍳0]1 2 3
⍝ Enclose and disclose with an axis.
⊂[1]3 4⍴'PINEODORDATA'
⊂[2]2 3⍴⍳6
⊃[1](1 2)(3 4 5)
⊃[2]'ABCD' 'WXYZ'
⍝ Pick: each item of the left argument picks one level deeper.
2⊃'FOUR' 'TO' 'GO'
3 2 4⊃'S' 'SI' ('SIR' 'SIRE')
C←2 2⍴'ONE' 'TWO' 'BUCKLE' ('MY' 'SHOE')
(⊂2 1)⊃C
((2 2) 1)⊃C
⍝ Find, without, index of and membership compare items by match.
'AN'⍷'BANANA'
(2 2⍴1 2 4 5)⍷3 3⍴⍳9
'THE CAT'~'AEIOU'
((1 2) 3 (1 2) 'A')~⊂1 2
((1 2) 3 'AB')⍳3 (1 2) 'X'
(1 2) 3 ∊ 1 (1 2)
⍝ Grade with a collating sequence: the last axis of the sequence is
⍝ the most significant, so spelling counts before case.
'ABCDE'⍋'BEAD'
K←5 4⍴'dealDealdeadDeadDEED'
H←2 12⍴'abcdefghijklABCDEFGHIJKL'
K[H⍋K;]
⍝ Disclose wants items of one rank.
⊃(1 2)(2 2⍴⍳4)
)OFF
