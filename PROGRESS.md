# Progress of the build

What works and what I signed, and nothing else. Each line here was observed: a test that ran, or
a sheet that was checked. What I understand is in `learning-records/`. The words I can use are in
`GLOSSARY.md`. Rules for the teacher are in `AGENTS.md`.

Written 2026-12-04, when the first teaching workspace was removed for a rewrite. The removed
files are in git history up to commit `fc1dbfe`. On 2026-12-29 the workspace took the layout of
the `teach` skill, and the evidence of learning moved from this file to `learning-records/`.

## Build in progress

The lab harness: split, scaler, MSE, a leak test.

- **Split:** done.
- **Scaler:** next. Both choices are signed. The hand cases are written and all correct
  (`lessons/scaler.typ`).
- **Open: the `f64` comparison rule** for `test_scaler`. Lessons 0002 to 0005 teach it under
  `MISSION.md`. I reported lessons 0002, 0003 and 0004 finished; the teacher did not see the
  boxes. The four boxes added to lesson 0002 on 2026-12-29 are not done. Lesson 0005 has the
  three numbers to sign, with its sheet `lessons/rule.typ`. The sheet is blank. Nothing is
  signed. No test, no code.

## Code that works

Checked 2026-12-04 on Linux: `sh build.sh`, then `./build/test_linux_models.rs` from the
repo root. 4 tests pass (`test_mat`, `test_mean`, `test_load_numbers`, `test_split`).

| # | Step | Check that proved it | Date |
| --- | --- | --- | --- |
| 1 | `Mat` over the arena, row-major | `test_mat`: set/get on 2×3, shape; a transposed stride fails it | 2026-11-23 |
| 2 | `mean` returns `Option` | `test_mean`: 4 cases, empty slice is `None` | 2026-11-27 |
| 3 | Numbers from a file through the platform stub | `test_load_numbers`: hand sums 30, −10, 7, 18; an empty file is rejected | 2026-11-27 |
| 4 | `split_sizes`, rule B | `(10)→(6,2,2)`, `(11)→(7,2,2)`, `(8)→(5,2,1)`, `(4)→(2,1,1)`, tie `10 @ 36/36/28 → (4,3,3)`, `(3)→None` | 2026-12-01 |
| 5 | `split`: tape-driven shuffle, then three cuts | `test_split`, `n = 5`: distinct, in range, blocks disjoint, coverage, same result twice | 2026-12-01 |

Layout: `models.rs` is the core and calls no OS API. `linux_models.rs`, `osx_models.rs`,
`win32_models.rs` are the platform layers and include the core. `test_models.rs` compiles
through the platform file. Fixtures are in `data/`. Win32 was last run on 2026-11-30 with
3 tests green, before `test_split` existed.

## Choices I signed

The code and tests depend on these.

| Date | Choice | Consequence |
| --- | --- | --- |
| 2026-11-17 | I write every model and derive every formula. The assistant teaches and reviews | No implementation is written for me |
| 2026-11-23 | Hand-rolled `Mat` over an mmap arena (`NonNull<f64>`, row-major) | I own storage and indexing |
| 2026-11-23 | Build of record is `rustc` through the build script. `Cargo.toml` and `build.rs` only feed the editor | `cargo test` is not the check. Build and check are separate commands |
| 2026-11-23 | Oracle: fixtures computed by hand. No reference crate | The oracle is visible in the test |
| 2026-11-23 | Input checks use `debug_assert!` | Active at `-C opt-level=0`, compiled out above it |
| 2026-11-23 | OS failure handling lives in the platform layer | Model code assumes valid memory |
| 2026-11-25 | Split shares are 60 / 20 / 20. An empty set is an error | `split_sizes` returns `None` at `n = 3` |
| 2026-11-25 | Hand cases first, then the test | A test comes from cases on paper, never from the code's output |
| 2026-11-27 | Tests compile through the platform build; input paths are relative | The test binary runs from the repo root only |
| 2026-11-28 | **Size rule B.** Each set gets `floor(share × n)` rows. Leftover rows go one at a time to the set with the largest fractional part of `share × n`. Tie order: train → validation → test. At most one leftover row per set | — |
| 2026-12-01 | The shuffle accepts modulo bias: `value % (index + 1)` over the 101-value tape `data/numbers_random` | Repeatable, not uniform |
| 2026-12-01 | `mmap` failure stays unchecked in `debug_platform_initialize_platform_memory` | Debug-only. A check is required before a release path calls it |
| 2026-12-01 | The six size cases stay inside `test_split` | They report nothing when the binary runs outside the repo root |
| 2026-12-04 | Written answers go in Typst source files | The assistant grades the source text, not the PDF |
| 2026-12-09 | The scaler's `σ` divides by `n − 1` | `fit` needs at least 2 rows. The sum of `z²` over a fitted column is `n − 1` |
| 2026-12-09 | A column with `σ = 0` on train is an error | `fit` fails; the caller removes the column or stops |

## Hand cases checked

Scaler hand cases, `lessons/scaler.typ`, checked twice on 2026-12-09 against `n − 1` and the error rule:

| Case | Result |
| --- | --- |
| 1. `1, 1, 5, 5`: `μ = 3`, `σ = 2.31`, `z = ±0.87`, sum of `z²` = 3 | correct |
| 2. `1, 1, 3, 5, 5`: `μ = 3`, `σ = 2`, `z = −1, −1, 0, 1, 1` | correct. The `f64` comparison question is not answered yet |
| 3. `z` of 3 and of 8 with the case 1 fit | correct on the second check: 0 and 2.17. First written as 2.16, from dividing by a rounded `σ` |
| 4. Leak pair: fit on `1, 1, 5, 5, 8` gives `μ = 4`, `σ = 3`, `z = 1.33` | correct. The honest `z` copied beside it reads 2.17 on the third check |
| 5. Table (3, 2): `μ = 12, 2`, `σ = 2, 1.73` | correct on the second check, `z` = 1.15 and the grid is 3 rows by 2 columns. First written as 1.16, same cause |
| 6. Constant column | error, consistent with the signed rule |
| 7. One row, no rows | error for both, consistent with `n − 1` |

## Goal

Implement linear regression, logistic regression, k-means, and naive Bayes from a blank
file, without an ML library, and take one dataset end to end. Learn only the math each model
needs, at the depth it needs. No deadline. No GPU. Deep learning is out of scope.

The path I chose (a heading, not a plan): lab harness (split, scaler, MSE, a leak test) →
linear regression, closed form → linear regression, gradient descent → logistic regression →
k-means → multinomial naive Bayes → a capstone on one dataset. Upgrades (random forest,
XGBoost, hierarchical clustering, DBSCAN, TF-IDF) are explain-only. The capstone dataset is
not chosen.

## Open questions from code review

For me to answer, not tasks. Raised 2026-12-04.

- `models.rs:280` and `:298` write the same "finish one number" block.
- `mean` (`:95`) and `FileNumbers::sum` (`:244`) fold a slice the same way.
- The `TODO` at `:281` says the numbers must be adjacent, and `split` reads the tape as one
  slice.
