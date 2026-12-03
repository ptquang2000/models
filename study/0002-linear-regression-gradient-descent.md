# 0002 — Linear regression, gradient descent

**Status:** `todo`
**Destination:** the loss never increases at a small enough step, the gradient check passes
to 1e-6, and the weights match element 1 to 1e-6.
**Primary source:** Boyd & Vandenberghe ch. 5, the gradient-descent part, stop at Newton's
method
**Prerequisite:** element 1. Calculus refresher (chain rule, partials), math map track B.

## Why

The closed form needs a matrix solve. It does not scale to large data. It also does not
generalize to logistic regression, which has no closed form. Gradient descent is the general
tool. This element builds it on a loss that already has a known answer, so the check is
cheap.

## Diagnostic

The diagnostic tests the calculus prerequisite, not the new concept.

- **Question:** State the chain rule for `f(g(x))`. Differentiate `z²`, `log z`, and
  `3w₁ + 2w₂`. State the shape of the gradient of a scalar function of `w`.
- **Pass:** the three derivatives are correct and the gradient shape is correct.
- **Fail:** add a prerequisite unit from the calculus refresher in math map track B.

## Idea

- **Idea:** the gradient points uphill. Move against it. The step size controls the descent.
  The loss is convex, so a small enough step reaches the minimum.
- **Numeric example to do by hand:** `f(w) = (w − 3)²`. Start at `w = 0`, step size `0.1`.
  Compute the first three steps.
- **Objective:** minimize `L(w) = ‖Xw − y‖²`.
- **Assumption:** `L` is convex and differentiable. A small enough step decreases it.
- **Failure mode:** a step that is too large increases the loss. Feature scaling changes the
  curvature and the safe step size.
- **Derivation:** the learner derives the gradient of `L`. Its shape is the shape of `w`.

## Gate

- **Invariants:** the loss does not increase at a small enough step.
- **Oracle or closed form:** the gradient check agrees to relative error < 1e-6 in float64 on
  3–5 parameters. The final weights match element 1 on standardized data to 1e-6.
- **Degenerate cases:** a deliberately wrong gradient must fail the check. A step size that
  is too large must increase the loss. A non-finite loss stops the run. A zero gradient
  stops the run.
- **Tolerance:** 1e-6 relative error for the gradient check.

## Explain-back

- **Question:** Why does feature scaling change the number of steps? What is the gradient of
  `‖Xw − y‖²`?
- **Pass:** the answer gives the gradient and connects the curvature ratio to the step size.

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
