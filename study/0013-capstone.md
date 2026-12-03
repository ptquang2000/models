# 0013 — Capstone

**Status:** `todo`
**Destination:** one report on one dataset, where one command reproduces every number and
the model choice follows a validation number.
**Primary source:** ISL ch. 5, *Resampling Methods*, stop at the lab
**Prerequisite:** elements 0, 1, 2, 5, 8, 11

## Why

The mission asks for one dataset end to end: split, baseline, train, evaluate, diagnose,
compare, and defend the choice with numbers. This element proves the whole path on one
problem. It adds no new model code.

## Diagnostic

The diagnostic tests the evaluation prerequisite, not the new concept.

- **Question:** Name the metric for your problem type and the baseline. State why the test
  set is read once. State the difference between a validation set and cross-validation.
- **Pass:** the metric, the baseline, and the one-read rule are correct.
- **Fail:** add a prerequisite unit from ISL ch. 5 and element 0.

## Idea

- **Idea:** a model choice is a decision under uncertainty. The validation number is the
  evidence. The test number is the final report, not a tuning signal.
- **Numeric example to do by hand:** one dataset, two models, one split. Show that the model
  with the lower training error can have the higher validation error.
- **Objective:** choose one model and defend it with a validation number.
- **Assumption:** the split is random and the rows are independent.
- **Failure mode:** test-set peeking. A model choice made on the test set is not a held-out
  result.

## Gate

- **Invariants:** every number in the report comes from the command. No metric comes from
  training data alone. The report states the row count, the feature count, and the split
  sizes.
- **Oracle or closed form:** the baseline is measured, not assumed.
- **Degenerate cases:** a small dataset. An imbalanced class. A feature with missing values.
  A missing seed stops the run. A missing baseline stops the report.
- **Tolerance:** the report states the tolerance for each comparison.

## Explain-back

- **Question:** Defend the model choice with a validation number. State one failure mode and
  what you would do with 10× more data.
- **Pass:** the answer uses a measured number and names a real failure mode.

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
