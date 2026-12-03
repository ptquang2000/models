# LR-0006: Write the grid before the product

**Date:** 2026-12-04
**Context:** Gap unit 0000b, after two fails on Strang §1.3 problem 1 (2026-12-01, 2026-12-03).

Both fails read a matrix given by its columns as diagonal, and in neither was `S` written as
a grid. The learner attributes the second to a misread of the input. On 2026-12-04 the gate
used columns not seen before, `(2,1,0)`, `(1,3,1)`, `(0,2,4)`, in a matrix that is neither
triangular nor symmetric. He wrote the grid first, with rows `(2,1,0)`, `(1,3,2)`, `(0,1,4)`,
then got `Ax = (4,13,14)` both a row at a time and as a combination of the columns, first
try, with every product written out.

**Why it changes what to teach next:** the assembly itself is sound when the grid is on the
page; the errors came when the product was attempted straight from the column list. Together
with LR-0001 this makes one habit: for any `Xw`, the grid (or its shape and what each axis
means) is written before anything is multiplied. Ask for the grid, not for the answer, when
a matrix arrives as a list of columns. The first place this matters in code is the scaler,
where `μ` and `σ` run down columns of `X`.
