⍝!MODES (E)
⍝ Complex numbers in APL2: written with J, or as a magnitude and an
⍝ angle with D (degrees) or R (radians), and always shown with J.
3J4
1D90 2D180
1 2J3 4
⍝ The arithmetic: conjugate, magnitude, direction, and the four.
+3J4
|3J4
×3J4
3J4×3J¯4
1J2÷3J4
⍝ Roots and logarithms of negative numbers leave the reals.
¯1*.5
¯16*÷2
¯8*÷3
⍟¯1
⍝ The complex number functions: real part, magnitude, imaginary part
⍝ and phase, and their inverses.
9 10 11 12○3J4
¯9 ¯10 ¯11 ¯12○0J1
*0J1×○1
8 ¯8○2
⍝ Equal compares both parts; order is for real numbers alone.
3J4=3J4 3J¯4
3J4<5
2 2⍴1J2 3 4J5 6
⍝ Floor and ceiling take the corner of a rectangle around the number;
⍝ residue follows floor.
⌊1J2 1.2J2.5 ¯1.2J¯2.5
⌈1.5J2.5
3J4|4J6 7J10
⍝ Factorial is the gamma function of one more.
!3J2
2!3J1
⍝ Decode and encode take complex radices.
1J1⊥1 2 3 4
0 3J4⊤7J10
