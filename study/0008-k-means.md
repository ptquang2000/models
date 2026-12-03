# 0008 — k-means

**Status:** `todo`
**Destination:** inertia never increases, and the code recovers three well-separated blobs.
**Primary source:** ISL §12.4.1, stop at §12.4.2
**Prerequisite:** element 0. Distance and mean. Checkpoint C4.

## Why

This is the first unsupervised model. It groups points without labels. It has no gradient
and no likelihood. It minimizes a distance objective by alternating two steps.

## Diagnostic

The diagnostic tests the prerequisite, not the new concept.

- **Question:** Compute the squared Euclidean distance between `(1,2)` and `(4,6)`. Compute
  the mean of `(1,1)`, `(3,5)`, and `(5,0)`. State why the mean is the point that minimizes
  the sum of squared distances.
- **Pass:** the distance and the mean are correct, and the mean is named as the minimizer.
- **Fail:** add a prerequisite unit on distance and mean from math map track A, §1.2.

## Idea

- **Idea:** k-means minimizes the sum of squared distances from each point to its assigned
  centroid. It alternates an assignment step and a centroid update.
- **Numeric example to do by hand:** six points on a line, `k = 2`. Start with centroids at
  0 and 10. Compute one assignment step and one update step.
- **Objective:** minimize `J = Σⱼ Σ_{x ∈ Cⱼ} ‖x − μⱼ‖²`, where `μⱼ` is the centroid of
  cluster `Cⱼ`.
- **Assumption:** the clusters are roughly spherical and have similar size. The features are
  scaled.
- **Failure mode:** a bad initialization gives a bad local minimum. An empty cluster has no
  mean. The result depends on the scale of the features.
- **Derivation:** the learner argues why neither step can increase `J`, and why the
  algorithm terminates.

## Gate

- **Invariants:** inertia does not increase at any iteration. Two runs on the same seed
  agree exactly.
- **Oracle or closed form:** the hand-computed 6-point example matches. Three well-separated
  blobs are recovered with adjusted Rand index > 0.99.
- **Degenerate cases:** duplicate points. `k = 1`. `k = n`. `k > n` (error). An empty
  cluster, handled by a stated rule.
- **Tolerance:** exact agreement for the same seed. 0.99 for the blob check.

## Explain-back

- **Question:** Which objective does k-means minimize, and why does Lloyd's algorithm never
  increase it?
- **Pass:** the answer names the objective and gives the two-step argument.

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
