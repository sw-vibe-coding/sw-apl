⍝!MODES (E)
⍝ Execute in APL2: ⍎R evaluates the statement R represents.
⍎'⍳4'
1+⍎'⍳4'
⍎'195÷5×13'
⍎'''AGNES'''
⍝ An assignment executed shows nothing.
⍎'MATRIX←3 3⍴⍳9'
MATRIX
⍝ An empty statement has no value: conditional execution.
V←⍳0
⍎(0=⍴V)/'''EMPTY'''
CTR←0
⍎(1=CTR)/'124'
S←⍎''
⍝ An error is shown inside the statement, then at the execute.
1+⍎'2÷0'
⍝ A branch, only from an execute leftmost in its statement.
∇Z←F
Z←1
⍎'→L1'
Z←2
L1:Z←Z+10
∇
F
2+⍎'→1'
⍎¨'2+2' '3×3'
⍝ Monadic format: the display as a simple character array.
⍕4×⍳4
⍴⍕4×⍳4
R←2 3⍴'ONE' 1 1 'TWO' 2 22
⍕R
⍴⍕R
D←(1 2) (3 4 5) 6 (2 2 3⍴6+⍳12)
⍴⍕D
⎕PP←5
I←⍕÷3 6
⎕PP←10
I
