⍝!MODES (E)
⍝ APL2's operators take any function, primitive, defined or derived,
⍝ and work on nested arrays, as the APL2 Language Reference gives
⍝ them: each, reduction and scan, n-wise reduction, the outer and
⍝ inner products, and an axis on a dyadic scalar function.
⍝ Each applies a function to every item, or every pair of items.
⍴¨'ABC' (1 2) 7
1 2+¨3 4
3↑¨'AB' 'C'
2↑¨(1 2 3)(4 5 6)
⌈/¨(1 5)(7 2)
∇Z←TWICE X
Z←X,X∇
TWICE¨'A' (1 2)
⍝ A reduction goes from the right and encloses its result.
+/(1 2)(3 4)
,/'AB' 'CD' 'EF'
+\(1 2)(3 4)
+⌿2 2⍴(1 2) 3 (4 5) 6
∇Z←A MINUS B
Z←A-B∇
MINUS/1 2 3
MINUS\1 2 3
⍝ An empty reduction is the function's identity, in the prototype's
⍝ structure.
×/0↑(1 2)(3 4)
⍝ N-wise reduction: each window of n items; a negative n reverses
⍝ each window.
2+/1 2 3 4
¯2-/1 4 9
2,/'AB' 'CD' 'EF'
⍝ Outer and inner products with any functions.
1 2∘.⍴'AB'
(1 2)(3 4)∘.+1 10
(2 3⍴'ABCDEF')∧.=3 2⍴'ADBECF'
(1 2)(3 4)+.×(5 6)(7 8)
⍝ An axis on a dyadic scalar function matches the lower-rank
⍝ argument to the axes named.
1 2+[1]2 3⍴⍳6
10 20 30×[2]2 3⍴1
⍝ Life in one expression: nine boards shifted by outer products of
⍝ rotations, summed, and the rule as an inner product.
M←6 6↑3 3⍴0 1 0 0 0 1 1 1 1
↑1 M∨.∧3 4=+/,¯1 0 1∘.⊖¯1 0 1∘.⌽⊂M
)OFF
