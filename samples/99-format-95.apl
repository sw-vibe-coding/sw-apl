⍝!MODES (E)
⍝ Format by specification: a width and a precision for each column.
R←3 2⍴1 .468987 2 57.276 3 27963
4 2 12 ¯5⍕R
4 0 10 2⍕R
S←3 2⍴⍳6
7 2⍕S
3⍕S
22 0⍕2*70
⍝ Characters take their own columns.
A←4 2⍴'AMT' 'PERCENT' 5 26.31 6 31.5 8 42.11
3 0 9 2⍕A
D←'ITEM' 'PENS' 'BOOKS' 'PAPER',A
5 0 5 0 9 2⍕D
2⍕1(2 3)
⍝ Format by example: numbers laid out in a picture.
L←' 55@  $55.50 EA'
L⍕3 2⍴3 4.99 7 7.45 12 .5
' 055.50'⍕.3 33.2 0 300
' -551.20CR'⍕¯4 40 ¯400
' -551.40CR'⍕¯1 10 ¯100
' $553.50'⍕3.1 32.23 324
'0006/06/06 06:06'⍕1991 12 17 12 35
' ¯1.7000E¯01'⍕¯25.784 .0034
'555_555_5555'⍕8324632190
⍝ The format control: point, comma, fill, overflow, blank, minus.
⎕FC
' 55.55'⍕345 .6789
⎕FC[4]←'?'
' 55.55'⍕345 .6789
10 0⍕2*70
⎕FC[3]←'∘'
' -85555.10'⍕¯17.3 56.43
⎕FC←',.*0_-'
0 2⍕¯1234.5 6
