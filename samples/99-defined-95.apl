⍝!MODES (E)
⍝ Defined functions, as the APL2 Language Reference (1994) chapters
⍝ 7 and 9 describe them. The del opens a definition in the line
⍝ editor, which prompts with each line's number; a del closes it.
∇Z←MEAN X
Z←(+/X)÷⍴X
∇
MEAN 3 4 5 8
⍝ Every function is ambivalent: called monadically, its left
⍝ argument has no value, and quad NC says so. RN is a label.
∇Z←Y ROUND X
→(0≠⎕NC 'Y')/RN ⍝ round to 2 places unless told
Y←2
RN:Z←(10*-Y)×⌊0.5+X×10*Y
∇
ROUND ○1
4 ROUND ○1
⍝ The header's names are local: a function it calls sees them.
A←5
∇Z←F;A
A←1
Z←G
∇
∇Z←G
Z←A+10
∇
F
A
⍝ A loop, by branching to a label; 0 leaves the function.
∇Z←FACT N
Z←1
L:→(N≤1)/0
Z←Z×N ⋄ N←N-1 ⋄ →L
∇
FACT 10
⍝ Lines displayed, replaced and inserted in the line editor.
∇FACT[⎕1-2]
[1.5] ⍝ N! BY A LOOP
[⎕]
∇
⍝ Quad FX fixes a function from its lines; quad CR gives them back.
⎕FX 'Z←DOUBLE X' 'Z←2×X'
DOUBLE 21
⎕CR 'DOUBLE'
⎕NC 4 6⍴'DOUBLEFACT  A     ⎕IO   '
⍝ An error in a function is reported with its name and line.
AVERAGE←'NOT A FUNCTION' ⋄ ⎕EX 'AVERAGE'
∇Z←AVERAGE X
Z←(+/X)÷⍴X
∇
AVERAGE 4 9 'B'
)FNS
)VARS
