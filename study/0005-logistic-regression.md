# 0005 — Logistic regression

**Status:** `todo`
**Destination:** the gradient check passes, every probability is in `(0, 1)`, and F1 on
validation beats the majority-class baseline.
**Primary source:** ISL §4.1–4.3, §4.4.2 pp. 155–156, §6.2.1, stop at §4.4.3
**Prerequisite:** element 2. Math map track B. Checkpoints B1–B3.

## Why

This is the first classifier. It predicts a probability, not a number. It replaces the
squared loss with the likelihood of the labels. The model is still linear in the parameters,
but the output passes through a sigmoid.

## Diagnostic

The diagnostic tests the probability and calculus prerequisites, not the new concept.

- **Question:** State Bayes' theorem for two classes. Differentiate `log z` and `e^z`. State
  the chain rule for `log σ(z)`, where `σ(z) = 1 / (1 + e⁻ᶻ)`.
- **Pass:** the theorem is correct and the two derivatives are correct.
- **Fail:** add a prerequisite unit from math map track B, §12.1–12.2 and the calculus
  refresher.

## Idea

- **Idea:** model the log-odds as a linear function of `x`. The sigmoid turns the linear
  score into a probability. Fit the weights by maximum likelihood, not by least squares.
- **Numeric example to do by hand:** one feature, two points. Compute the probability for
  `w = 0` and for `w = 1`. Show that the log-loss punishes a confident wrong answer.
- **Objective:** maximize the Bernoulli likelihood of the labels.
- **Assumption:** the log-odds are linear in `x`. The rows are independent.
- **Failure mode:** perfect separation drives the weights to infinity. L2 regularization
  controls this. A threshold is not a probability.
- **Derivation:** the learner writes the likelihood, takes the log, and differentiates.

## Gate

- **Invariants:** every probability is in `(0, 1)`. The loss does not increase.
- **Oracle or closed form:** the gradient check passes to relative error < 1e-6. Two runs
  from different starting points agree to 1e-6.
- **Degenerate cases:** one class only. A constant feature. A feature with zero variance. A
  label outside `{0, 1}` (error). A non-finite probability (error).
- **Baseline:** F1 on the validation set beats the majority-class baseline. Precision,
  recall, and F1 are hand-written.
- **Tolerance:** 1e-6 for the gradient check and the restart check.

## Explain-back

- **Question:** Derive the logistic log-loss from the Bernoulli likelihood. Write the
  gradient in matrix form.
- **Pass:** the derivation is correct, and the gradient is checked against the source and
  against the gradient check.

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
