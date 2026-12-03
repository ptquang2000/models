# 0011 — Multinomial naive Bayes

**Status:** `todo`
**Destination:** class probabilities sum to 1, a hand-computed 2-word example matches to
1e-12, and F1 on validation beats the majority-class baseline.
**Primary source:** ISL §4.4, the naive Bayes part, stop at §4.5
**Prerequisite:** element 0. Math map track B §12.2 and track D §12.2. Checkpoint B2.

## Why

This is the first text model. It classifies documents by counting words. It uses Bayes'
theorem and a strong independence assumption. The assumption is false in most text, but the
classifier still works well enough to set a baseline.

## Diagnostic

The diagnostic tests the probability prerequisite, not the new concept.

- **Question:** State Bayes' theorem for two classes. Use a 2×2 count table to compute
  `P(A|B)`. State what conditional independence means in one sentence.
- **Pass:** the theorem and the conditional probability are correct. Independence is stated
  as a product of conditionals.
- **Fail:** add a prerequisite unit from math map track B, §12.2.

## Idea

- **Idea:** classify a document by the class that gives the highest posterior probability.
  Assume the words are independent given the class. The product of word probabilities
  becomes a sum of log-probabilities.
- **Numeric example to do by hand:** two classes, a two-word vocabulary, six documents.
  Compute the priors and the conditional counts. Classify one new document with and without
  smoothing.
- **Objective:** maximize the posterior probability of the class given the document.
- **Assumption:** the words are conditionally independent given the class.
- **Failure mode:** a word that never appears in a class gives probability zero. Smoothing
  fixes this. The independence assumption is wrong, so the probabilities are not calibrated.
- **Derivation:** the learner starts from Bayes' theorem, applies the assumption, and moves
  to log space.

## Gate

- **Invariants:** the class probabilities sum to 1. Adding a constant to every count does not
  change the predicted class.
- **Oracle or closed form:** the hand-computed 2-word example matches.
- **Degenerate cases:** one class. An empty document (returns the prior). A word that
  appears in one class only. A word outside the vocabulary (ignored, or mapped to a stated
  token).
- **Baseline:** F1 on the validation set beats the majority-class baseline.
- **Constraints:** the tokenizer, the counts, the smoothing, and the log-space sum are
  hand-written.
- **Tolerance:** 1e-12 for the hand-computed example.

## Explain-back

- **Question:** State Bayes' theorem and name the naive Bayes assumption. Why does the
  classifier still work when the assumption is false?
- **Pass:** the answer states the assumption and separates classification accuracy from
  probability calibration.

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
