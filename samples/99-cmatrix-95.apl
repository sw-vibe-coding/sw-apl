⍝!MODES (E)
⍝ Matrix divide and matrix inverse in APL2 take complex numbers.
R←2 2⍴0J1 0 0 2
R
⍝ L⌹R solves R+.×Z ←→ L, for a vector L or each column of a matrix.
1 4⌹R
L←2 2⍴1 2 4 8
L⌹R
L≡R+.×L⌹R
⍝ ⌹R is the inverse, the identity divided by R.
⌹R
(2 2⍴1 0 0 1)≡R+.×⌹R
⍝ More rows than columns: the least squares fit.
1 0J1 2⌹3 1⍴1 0J1 1
⍝ A vector inverts in the unit circle; a scalar to its reciprocal.
⌹0J1 1
⌹0J2
⍝ A singular matrix, or more columns than rows, is a DOMAIN ERROR.
⌹2 2⍴0J1 0J1 1 1
⌹2 3⍴0J1
