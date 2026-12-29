# LR-0005: A span is argued from the relation, not the count

**Date:** 2026-11-30
**Context:** §1.1 retrieval re-say, span of two vectors.

The re-say opened well: `(3,6)` judged in, `(3,5)` judged out, and the second
was checked against the line `y = 2x` rather than against the label. The reason
for the shape repeated LR-0003's defect, though — "a line, because it is the
combinations of two vectors".

The counterexample that broke it was a pair of pairs, not a definition:
`v = (1,0), w = (0,1)` is also two vectors and spans a plane; `v = (1,0),
w = (2,0)` spans a line. Given both, he answered plane, then line, and named the
condition geometrically: the second vector lies on the same line as the first.
The algebraic form `w = c·v` was supplied after that, not before.

**Why it changes what to teach next:** the deciding property is a relation
between the vectors — one is a multiple of the other — never how many vectors
there are. Every later claim about rank, dimension, and `AᵀA` invertibility
(checkpoints A1, C2; §3.4–3.5) gets stated as a relation ("is the nullspace
trivial", "is one column a combination of the others"), never as a count. Also
confirmed: two contrasting numeric pairs do the work that one definition does
not. Keep reaching for the pair.
