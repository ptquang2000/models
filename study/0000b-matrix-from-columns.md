# 0000b — A matrix built from its columns

**Status:** `verified`
**Primary source:** Strang §1.3, printed pp. 22–23: box items 1–3 on p. 22, equations
(2) and (5), and the note "Multiplication a row at a time" on p. 23. Pages checked against
the PDF 2026-12-04.
**Added by:** gap-fill rule, 2026-12-03. Does not block the scaler step of element 0.

## 1. Why this unit exists

§1.3 problem 1 puts `s₁ = (1,1,1)`, `s₂ = (0,1,1)`, `s₃ = (0,0,1)` into the columns of `S`.
Two answers read `S` as diagonal:

- 2026-12-01: `b₁ = 3s₁`, `b₂ = 4s₂`, `b₃ = 5s₃` — a column read as one number.
- 2026-12-03: rows taken as `(1,0,0)`, `(0,1,0)`, `(0,0,0)`.

On 2026-12-04 the same problem was answered correctly (rows `(1,0,0)`, `(1,1,0)`, `(1,1,1)`;
products 3, 7, 12). The learner reports that the 2026-12-03 answer was a misread of the
input. That answer came one day after the fail, on the same numbers, so it is not counted as
the gate. The gate uses a matrix not seen before.

Related: LR-0001 (rows vs columns at assembly).

## 2. The one idea

Column `j` of the grid is the vector `aⱼ`, written top to bottom. Row `i` of the grid is
then the `i`-th component of every column, read left to right. Source: p. 22, equation (2),
where `u`, `v`, `w` "go into the columns of the matrix A".

## 3. Gate

Closed book. Three columns the learner has not seen, and an `x`. The matrix is not
triangular and not symmetric, so a diagonal reading and a transposed reading each give a
different `b`.

1. Write the matrix as a grid.
2. Compute `Ax` a row at a time: three dot products.
3. Compute `Ax` as a combination of the columns.

**Pass:** the grid has the given vectors as columns, and steps 2 and 3 give the same three
numbers, each computed, not asserted.

## 4. Step log

| Date | What was observed | Result |
| --- | --- | --- |
| 2026-12-04 | §1.3 problem 1 re-answered: 3, 7, 12 with the rows written out | correct; not the gate |
| 2026-12-04 | Gate: columns `(2,1,0)`, `(1,3,1)`, `(0,2,4)`, `x = (1,2,3)`. Grid rows `(2,1,0)`, `(1,3,2)`, `(0,1,4)`; `Ax = (4,13,14)` by rows and by columns | pass, first try. LR-0006 |
