⍝!MODES (E)
⍝ Partition in APL2: L⊂R cuts R into vectors, a new one wherever L
⍝ rises, and leaves out the positions where L is 0.
1 1 2⊂'ABC'
1 0 1⊂'ABC'
2 1 2⊂10 20 30
⍝ Words, the blanks between them left out.
X←' A STITCH IN TIME  '
(' '≠X)⊂X
⍴(' '≠X)⊂X
⍝ It adds a level of nesting.
OTB←'ONE' 'TWO' 'BUCKLE MY SHOE'
≡OTB
≡1 1 2⊂OTB
⍝ A matrix along its last axis, or along the axis named.
M←2 4⍴'AB CDE F'
1 1 0 1⊂M
N←4 3⍴⍳12
1 0 1 1⊂[1]N
⍝ The lengths must agree, unless L is one item.
1 0 1⊂'ABCD'
1⊂'ABC'
