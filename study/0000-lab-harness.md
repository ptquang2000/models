# 0000 — Lab harness

**Status:** `reading`
**Destination:** a split, a scaler fit on train only, and MSE each match hand fixtures to
1e-12, and a deliberately leaky scaler test fails.
**Primary source:** ISL §2.2, *Assessing Model Accuracy* (ISLP 2023, printed pp. 27–39, stop
at the Python lab). Read, confirmed 2026-11-28.
**Prerequisite:** programming diagnostic — passed 2026-11-27.

## Why

Nothing is measurable without a split, a scaler, and a metric. This element builds the three
tools that measure every later model. It is not a model. It is the lab.

## Diagnostic

The diagnostic tests the programming contract. It does not test the harness concepts.

- **Question:** Write a Rust function `fn mean(xs: &[f64]) -> f64`. Write a `#[test]` for it.
  Read a file with one number per line and return the sum. State the shape of a 3×2 matrix
  stored as `Vec<Vec<f64>>` and the meaning of each index.
- **Pass:** the function compiles, the test passes, the file input works, and the shape
  statement names rows and columns.
- **Result:** passed 2026-11-27, after gap unit `0000a`. LR-0004.

## Idea

- **Idea:** training error is not an estimate of performance on new data. A model can fit
  the training rows exactly and still fail on a new row. The fix is a held-out set.
- **Numeric example:** fit a line through `(0,1)` and `(1,3)`. The training MSE is 0. Fit a
  line through `(0,5)` and `(1,−2)`. The training MSE is 0 again. The number is fixed by the
  setup, not by the data. Done 2026-11-24, LR-0002.
- **Objective:** estimate the error on unseen data.
- **Assumption:** the training rows and the test rows come from the same distribution.
- **Failure mode:** leakage. If the scaler sees all rows, the test rows change the train
  scaling. The measurement is no longer held out.
- **Lesson:** `../lessons/0000-lab-harness.html`

## Gate

- **Invariants:** the split is reproducible, disjoint, and exhaustive. The three sizes
  follow rule B, including when the shares do not divide evenly.
- **Oracle:** each metric matches a hand-computed fixture. No reference crate.
- **Degenerate cases:** `n = 3` at 60/20/20 (error). `n = 10`. `n = 11`. `n = 8`. A column
  that is constant on train.
- **Leak test:** a deliberately leaky scaler test must fail.
- **Tolerance:** 1e-12 for the fixtures.

## Explain-back

- **Question:** Why is training error not an estimate of performance on new data? Why does
  the scaler use train statistics only?
- **Pass:** the answer names the mechanism, not the goal. The fit-on-train boundary is
  stated.

## Signed choices

| Date | Choice | Consequence |
| --- | --- | --- |
| 2026-11-23 | Hand-rolled `Mat` over an mmap arena, row-major | The learner owns storage and indexing |
| 2026-11-23 | Input checks use `debug_assert!` | Active at `-C opt-level=0`, compiled out above it |
| 2026-11-23 | Oracle: hand-computed fixtures, no reference crate | The oracle is visible in the test |
| 2026-11-25 | Shares are 60 / 20 / 20 | — |
| 2026-11-25 | Hand cases first, then the test | The test comes from cases computed on paper, never from the code's output |
| 2026-11-28 | **Size rule B.** Each set gets `floor(share × n)` rows. Leftover rows go one at a time to the set with the largest fractional part of `share × n`. On a tie the order is train → validation → test. A set receives at most one leftover row | Supersedes the unsigned TA draft of 2026-11-25 |
| 2026-11-25 | An empty set is an error | `split_sizes` returns `None` at `n = 3` |
| 2026-12-01 | The shuffle accepts modulo bias: `value % (index + 1)` over a 101-value tape | Repeatable, not uniform. Rejection sampling stays an option if a larger tape changes the claim |
| 2026-12-01 | `mmap` failure stays unchecked in `debug_platform_initialize_platform_memory` | Debug-only helper. The check is required before a release path calls it |
| 2026-12-01 | The six size cases stay inside `test_split` | They report nothing when the binary runs outside the repo root |

**Open, to sign before the scaler step:** a column that is constant on train has `σ = 0`.
Error, or `z = 0` for that column?

## Steps

**Next step:** the scaler. `fit` reads the train rows only and yields `μ` and `σ` per
column; `transform` applies them without recomputing.
**Hand cases:** not yet computed. One 3-row, 2-column train block and one held-out row, by
hand, plus the constant-column case under the choice signed above. Answer file:
`../answers/2026-12-04-0000-scaler-hand-cases.typ`.
**Usage code:** not yet written. The learner writes the test call site first.
**Cost:** to state before the code (rows × columns, one pass for `fit`, one for
`transform`).

Still between here and the gate: MSE, the leak test, the explain-back.

| # | Step | Check that proved it | Date |
| --- | --- | --- | --- |
| 1 | `Mat` over the arena, row-major | `test_mat`: set/get on 2×3, shape; a transposed stride fails it | 2026-11-23 |
| 2 | `mean` returns `Option` | `test_mean`: 4 cases, empty slice is `None` | 2026-11-27 |
| 3 | Numbers from a file through the platform stub | `test_load_numbers`: hand sums 30, −10, 7, 18; an empty file is rejected | 2026-11-27 |
| 4 | `split_sizes`, rule B | `(10)→(6,2,2)`, `(11)→(7,2,2)`, `(8)→(5,2,1)`, `(4)→(2,1,1)`, tie `10 @ 36/36/28 → (4,3,3)`, `(3)→None` | 2026-12-01 |
| 5 | `split`: tape-driven shuffle, then three cuts | `test_split`, `n = 5`: distinct, in range, blocks disjoint, coverage, same result twice | 2026-12-01 |

Checks as of 2026-12-03: `sh build.sh`, then `./build/test_linux_models.rs` from the repo
root — 4 tests green.

## Compressed

Filled after the gate, by the learner.

- **Reference card:** `../reference/0000-lab-harness.html` (split and size rule written;
  scaler and MSE formulas to confirm after the explain-back)
- **Glossary terms so far:** training set, test set, test MSE
- **Code pulled out, and its two callers:** none yet

Repeated meaning seen in review, as questions for the learner, not tasks:

- `models.rs:280` and `models.rs:298` write the same "finish one number" block. What do the
  two places share, and what would its name be?
- `models.rs:96` (`mean`) and `models.rs:244` (`FileNumbers::sum`) fold a slice the same
  way. Is that one meaning or a coincidence?
- `models.rs:281` carries an open `TODO`: `numbers` must point at `count` adjacent values.
  `split` reads the tape as one slice. What guarantees adjacency today?

## Gap log

| Date | Gap | Unit added | Status |
| --- | --- | --- | --- |
| 2026-11-27 | Extent confused with index (`m.len()` answered as `i`) | `0000a-shape-vs-index.md` | `verified` 2026-11-27 |
| 2026-12-03 | Matrix built from its columns read as diagonal (§1.3 problem 1, twice) | `0000b-matrix-from-columns.md` | `verified` 2026-12-04 |
