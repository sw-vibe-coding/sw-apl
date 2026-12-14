⍝!MODES (E)
⍝ Defined operators in APL2: the header names the operands in
⍝ parentheses with the operator, and the body uses them by those
⍝ names. An operand may be any function, or an array.
∇Z←(F TWICE)X
Z←F F X∇
∇Z←INC X
Z←X+1∇
INC TWICE 5
⌽TWICE 1 2 3
+/TWICE 2 2⍴⍳4
⍝ A dyadic operator, here ambivalent: G applied to each argument,
⍝ then F between them.
∇Z←L (F OVER G) R
Z←(G L) F G R∇
3 - OVER | ¯5
⍝ An array operand. A right operand binds before a strand, so a
⍝ vector operand goes in parentheses.
∇Z←(F WITH A)X
Z←A F X∇
(+ WITH 10) 1 2 3
(⍴ WITH (2 2)) 7
⍝ The derived function goes to other operators.
INC TWICE¨1 (2 3)
(+ WITH 1)¨1 2
⍝ An operator's name class is 4; its operands are local.
⎕NC 'TWICE'
⎕CR 'OVER'
⎕NC 'F'
)OFF
