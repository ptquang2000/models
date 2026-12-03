# 0001 — Linear regression, closed form

**Status:** `todo`
**Destination:** the normal equations solve a small fit, and the residual is orthogonal to
every column of `X` to 1e-10.
**Primary source:** ISL §3.1–3.2, stop at §3.3
**Prerequisite:** element 0. Math map track A through §4.3. Checkpoints A1–A4.

## Why

This is the first model. It predicts a number. It is also the cleanest picture of least
squares: the fitted values are the projection of `y` onto the column space of `X`.

## Diagnostic

- **Question:** State the shape of `X`, `w`, and `y` in `Xw = y`. What does each column of
  `X` mean? What does the residual `e = y − Xw` measure?
- **Pass:** the shapes are correct, the column meaning is correct, and the residual is
  described as the part of `y` outside the column space.
- **Fail:** add a prerequisite unit from math map track A, §1.3 and §3.1.

## Idea

- **Idea:** least squares chooses the `w` that makes `Xw` the closest point to `y` in the
  column space. The closest point leaves a residual perpendicular to that space.
- **Numeric example to do by hand:** three points, one feature. Compute the mean of `x` and
  `y`, the slope, and the intercept.
- **Objective:** minimize `‖Xw − y‖²`. `X` is `n × d`, `w` is `d × 1`, `y` is `n × 1`.
- **Assumption:** the columns of `X` are independent.
- **Failure mode:** two identical columns. The code must return a clear error, not garbage.
- **Derivation:** the learner derives the normal equations three ways: geometry, calculus,
  algebra. Strang §4.1–4.3.

## Gate

- **Invariants:** `Xᵀe ≈ 0` to 1e-10. `R²` matches a hand-computed `1 − SSE/SST` fixture.
- **Oracle or closed form:** agrees with element 2's gradient descent to 1e-6 on standardized
  data.
- **Degenerate cases:** two identical columns (error). One feature. Constant feature.
  `n < d` (error, or a stated rule).
- **Constraints:** the intercept column is added explicitly, and the shape is stated before
  the multiply. Solve with your own elimination or a stated decomposition. Do not invert the
  matrix.
- **Tolerance:** 1e-6 for the cross-check, 1e-10 for orthogonality.

## Explain-back

- **Question:** Why is the residual orthogonal to the column space? Derive the normal
  equations.
- **Pass:** the derivation uses the projection picture and is checked against Strang §4.3.

## Signed choices

| Date | Choice | Consequence |
| --- | --- | --- |
| — | — | — |

## Steps

Not started. The first step, its hand cases, and its usage code are written when the element
starts. No signature exists yet: the learner's call site decides it.

| # | Step | Check that proved it | Date |
| --- | --- | --- | --- |
| — | — | — | — |

## Compressed

Filled after the gate, by the learner: reference card, glossary terms, code pulled out and
its two callers.

## Gap log

| Date | Gap | Unit added | Status |
| --- | --- | --- | --- |
| — | — | — | — |
