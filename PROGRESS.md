# Progress

What I have proven so far, and nothing else. Every line here was observed: a test that ran,
or an answer that was checked. Written 2026-12-04, when the teaching workspace was removed
for a rewrite. The removed files are in git history up to commit `fc1dbfe`.
Rules and sources for whoever teaches me are in `AGENTS.md`.

## Where I am

- **Linear algebra:** started from zero on 2026-11-17. I have finished Strang chapter 1
  (§1.1–1.3) and nothing after it.
- **Machine learning reading:** ISL §2.2, *Assessing Model Accuracy* (ISLP 2023, printed
  pp. 27–39). Read, confirmed 2026-11-28.
- **Statistics:** mean, deviation, variance, standard deviation, and standardizing (`μ`, `σ`,
  `z`), from `lessons/0001-scaler.html`. Hand cases checked 2026-12-09 (see *Math I have done*).
- **Coding:** strong. Rust, no ML crate.
- **Build in progress:** the lab harness (split, scaler, MSE). The split is done. The scaler
  is next: both choices are signed and the hand cases are written and all correct
  (`lessons/scaler.typ`). Open: the `f64` comparison rule. Nothing is signed. I scratched the
  first lesson for it on 2026-12-14 (in git history at `e10eee5`). I have read Bruce Dawson,
  "Comparing Floating Point Numbers, 2012 Edition", and the purpose of its algorithm has not
  landed. Being taught again from the start under `MISSION.md`: lesson 1 is
  `lessons/0002-the-step.html` (neighbours and the step), written 2026-12-14. I reported it
  finished on 2026-12-17; the teacher did not see the boxes. It signs nothing. No test, no
  code. After it I reread Dawson and asked three questions (see *Questions answered from
  memory*). On 2026-12-17 I asked what is under the machine. A lesson on the bit layout
  was written and I dropped it the same day, not done. Lesson 2 is
  `lessons/0003-the-gap.html` (the machine gap after many operations, and the sheet gap of
  0.005), written 2026-12-17. I reported it finished on 2026-12-21; the teacher did not see the boxes.
  It signs nothing. No test, no code. Its closing questions I answered the same day, not after
  a gap (see *Questions answered from memory*). Lesson 3 is
  `lessons/0004-the-zero.html` (the relative allowance fails at an expected 0; Dawson's
  function line by line), written 2026-12-21. I reported it finished on 2026-12-21; the teacher
  did not see the boxes. It signs nothing. No test, no code. Then I read the two assigned
  Dawson sections and stated the argument (see *Questions answered from memory*). Lesson 4 is
  `lessons/0005-the-rule.html` (the multiple of `EPSILON`, the absolute allowance, and three
  ways for the 2-decimal sheet numbers), written 2026-12-21 with its sheet
  `lessons/rule.typ`. The sheet is blank. Nothing is signed. On 2026-12-29 I asked a run of
  short questions in conversation, starting from "1 is 2^0, how is it held in an `f64`", and
  wrote the value formula and the comparison algebra myself (see *Questions answered from
  memory*). My words at the end: "I have understand the floating number and float comparsion
  algorithm. Before this conversation, lessons still gives a foggy picture." Lesson 0002 was
  amended the same day with what cleared it: the range and the step count, where the 64 bits
  keep them, and that the check never divides. The new boxes in lesson 0002 are not done.
  The sheet is still blank. Nothing is signed. No test, no code.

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

## Math I have done

Strang, *Introduction to Linear Algebra*, 5th ed.

| § | Topic | Problems done | Date | What the record shows |
| --- | --- | --- | --- | --- |
| 1.1 | Vectors and linear combinations | 1, 19, 25 | 2026-11-20 | Correct after prompting. I drop conditions from the question |
| 1.2 | Lengths and dot products | 1, 2, 3, 8, 12 | 2026-11-21 | Correct. A vector at a given angle took 3 attempts |
| 1.3 | Matrices and `Ax = b` | 1, 4, 6 | 2026-11-23 | Done. First attempt built `S` from rows, which is `Sᵀx` |

None of the three has had its explain-back.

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

## Questions answered from memory

| Material | Last asked | Result |
| --- | --- | --- |
| §1.1 problem 1(a)–(c), p. 8: line, plane, or all of R³ | 2026-11-28 | pass |
| §1.1 pp. 5–6: why `cu + dv` fills a plane or a line | 2026-11-30 | pass, after a contrasting pair of examples |
| §1.2 problem 3, p. 19: vectors at 0°, 90°, 180° to `w`, with the dot products | 2026-11-30 | pass, twice |
| §1.3 problem 1, p. 29: the three dot products (row of `S`)·`x` | 2026-12-04 | pass, after fails on 2026-12-01 and 2026-12-03 |
| ISL §2.2, p. 27: why estimate performance on unseen data | 2026-11-24 | pass, after a 2-point line example |
| Dawson 2012, after lesson 0002: what the article argues | 2026-12-17 | half. Right: the allowance must scale with the larger input. Wrong: "comparing to 0 is useless". Only the relative and ULP rules fail at 0; the article uses an absolute allowance there |
| My question: does the integer minus in the ULP rule differ from the float minus? | 2026-12-17 | asked, answered by the teacher: float minus gives a distance, integer minus on `to_bits` gives a count of steps. Not yet shown back |
| My question: why does scaling by the larger number work when the step changes per range? | 2026-12-17 | asked, answered: `x × EPSILON` is 1 to 2 steps at every `x`. Section 6 of lesson 0002 now shows it. Shown back 2026-12-29 |
| Follow-up: is `x × EPSILON` the same size as `x`? Why not combine the relative and ULP rules? | 2026-12-17 | asked. Showed a gap: I took `x` to be a power of two. Answered with `x = m × 2ᵉ`, so `x × 2⁻⁵²` is `m` steps. Relative and ULP rules are the same test in two units; Dawson pairs each with an absolute check, not with each other. The `m` steps part shown back 2026-12-29; the pairing with an absolute check not yet |
| From memory: write 1000 as `m × 2ᵉ`; how many steps is `1000 × EPSILON`? | 2026-12-17 | pass on the third try: `m = 1.95`, so `1000 = 1.95 × 2⁹` and `1000 × EPSILON` is 1.95 steps. First "0.20 × 2⁻⁴³", then "0.19": likely a decimal point one place off (0.195). Cause not confirmed by me |
| Lesson 0003, closing question 1: largest gap of a sheet written to 3 decimals | 2026-12-21 | pass: `0.001 / 2 = 0.0005`. Same day as the lesson |
| Lesson 0003, closing question 2: 4 additions against 1000 | 2026-12-21 | pass on the reason, after two wording defects. "A correct sum of" stopped me; then I read "adds 1000" as adding the one number 1000, and answered that the 4 numbers round more. The reason is right: more additions, more roundings. The page now says "a list of 4 numbers" and "a list of 1000 numbers". Not yet answered in that wording |
| Lesson 0003, closing question 3: why 2.16 missed 0.005 and 2.17 did not | 2026-12-21 | half. Right: 2.17 keeps the full values to the end. Not said: 2.16 rounded twice (`σ`, then `z`) |
| My question: why is the sheet's largest gap half a step? | 2026-12-21 | asked, answered with true values 0.862 to 0.868 between 0.86 and 0.87. Section 2 of lesson 0003 now has the table. Not yet shown back |
| My question: why are `larger × EPSILON` and the integer ULP difference the same? | 2026-12-21 | asked, the fourth question on this point. Answered at 5: 1 step apart both accept, 2 steps apart both reject. Shown back at 1000 the same day: the four verdicts correct. The reason half: I wrote "the gap at 1000 is big". Correct: the allowance is 1.95 steps, between 1 and 2, so only a gap of 0 or 1 whole steps fits, at any size |
| Dawson 2012, after lesson 0004: what the article argues | 2026-12-21 | pass, with one point added. My words: "know what numbers I will compare against, and choose the absolute/relative allowance based on my needs". Right: an expected 0 takes the absolute allowance, a number away from 0 the relative one, and no single setting fits every program. Not said: the size of the absolute allowance comes from the numbers the program subtracted (about `maxInput × EPSILON`), not from the expected 0; the steps of the relative allowance come from how many operations ran. The 2026-12-17 error ("comparing to 0 is useless") is gone |
| Follow-up at 0.87: do the two rules still agree? | 2026-12-21 | pass: yes, `0.87 / 0.5 = 1.74` steps |
| My objection: the teacher explained only the relative rule; "converting to bit may have a bigger gap" | 2026-12-21 | asked. Fair: the integer side had not been taught. Answered with `to_bits` of 0.87, 5 and 1000 and their next two values up: the integers are huge and each neighbour is the integer plus 1. Shown back the same day, first try: `…082 − …079 = 3` steps, and the float rule rejects because the allowance is 1.74 steps and `1.74 < 3` |
| My questions: "allowance" against "gap"; why the allowance is the value divided by the power of two below it | 2026-12-21 | asked. Answered: the gap is measured, the allowance is chosen, the test is `gap <= allowance` (now defined at the top of lesson 0003). The division only converts the allowance to steps: `(x × 2⁻⁵²) / (2ᵉ × 2⁻⁵²) = x / 2ᵉ`, at 0.87 `1.93e-16 / 1.11e-16 = 1.74`. Shown back 2026-12-29 (the derivation row below) |
| My questions on the bit layout: how 1 is held; what `3FF` and `400` are; whether every range has 52 bits; how the machine tells the ranges apart; why 1023 | 2026-12-29 | asked, answered by the teacher. 64 bits = 1 sign bit, 11 bits holding `e + 1023`, 52 bits holding the step count. 1 is `3FF0000000000000`: range 2⁰, count 0. Every range has 2⁵² values; the step is the width of the range over 2⁵². One misreading on the way: I took 2⁻¹⁰ as the smallest range, from 1023 = 2¹⁰ − 1. 1023 is a number to subtract, not a power; the smallest ordinary range starts at 2⁻¹⁰²². Now in lesson 0002 section 3. The subnormal values and the reserved stored numbers 0 and 2047 were named, not taught |
| My question: where is the division by the step in `larger × EPSILON`? | 2026-12-29 | asked, answered: nowhere in the code. The gap is already a whole count of steps, so `gap <= allowance` is `j × step <= m × step`. Now in lesson 0002 section 6 |
| Shown back, my own formula: 5 as a power of two plus a count of steps | 2026-12-29 | pass on the second try. First `5 = 2² + k × 2⁻⁵²`: the step of the range 1 to 2 used in the range 4 to 8. Then `5 = 2² + k × 2² × 2⁻⁵²`, with `k` the step count: correct, `k = 2⁵⁰`. Then the general form `x = 2ᵉ + k × 2ᵉ × 2⁻⁵²`, and "the step count is the same, but the step size is not": correct, first try |
| Derived by me: the relative check in step counts | 2026-12-29 | pass, first try, three lines. `larger × EPSILON = (1 + k × 2⁻⁵²) × 2ᵉ × 2⁻⁵²`; `a − b = (ka − kb) × 2ᵉ × 2⁻⁵²`; so the check is `ka − kb <= 1 + ka × 2⁻⁵²`. I wrote `<` for `<=`. Not said by me: the right side is `m`, from 1 up to 2, so the check accepts a count difference of 0 or 1 only; and the second line assumes `a` and `b` share one `e`. Across a power of two the lower side has half-size steps and the float rule and the integer rule can differ by one step. This shows back the 2026-12-17 rows on scaling by the larger number and on `x × EPSILON` as `m` steps. My letter `k` is the step count here; lesson 0005 and `rule.typ` use `k` for the multiple, so the lessons write the count as `s` |

## Gaps found and closed

| Date | Gap | How it closed |
| --- | --- | --- |
| 2026-11-27 | An extent confused with an index (`m.len()` answered as `i`) | Same day. `m.len()` is the row count, `m[0].len()` the column count, `m[2][1]` is row 2 column 1 |
| 2026-12-03 | A matrix given by its columns read as diagonal (§1.3 problem 1, twice) | 2026-12-04, on an unseen matrix: columns `(2,1,0)`, `(1,3,1)`, `(0,2,4)` → grid rows `(2,1,0)`, `(1,3,2)`, `(0,1,4)`; `Ax = (4,13,14)` for `x = (1,2,3)`, by rows and by columns, first try |

## What has landed, and how

1. **Rows and columns are my fragile point, not the arithmetic** (2026-11-23, 2026-11-27,
   2026-12-04). I get a matrix right when I write the grid first and say what each axis
   means. I get it wrong when I multiply straight from a list of columns.
2. **Training error is fixed by the setup** (2026-11-24). A line through any two points has
   training MSE 0. `f̂` comes from the training rows; test rows only supply `(x₀, y₀)`.
3. **A span is decided by a relation, not a count** (2026-11-25, 2026-11-30). Two vectors
   span a line when one is a multiple of the other, and a plane otherwise.
4. **Numbers first.** A definition has not landed for me on its own once. A small computed
   case has, every time, and two contrasting cases work better than one.
5. **I check by assertion.** I have written "it matches `b`" without computing it. A
   substituted number is the fix.
6. **One formula I write myself, built up by my own short questions** (2026-12-29). Four
   lessons on the step left "a foggy picture", in my words. One conversation cleared it. I
   asked one small thing at a time, each answer was a few lines with a table, and I wrote
   the next formula myself for the teacher to check: `5 = …`, then `x = …`, then the check.
   The teacher's reading, not confirmed by me: the lessons described the step in words and
   by range; what was missing was one formula with the step count in it, and the bits that
   hold it.

## Terms I can use correctly

- **Linear combination:** a sum of scalar multiples of vectors, `cu + dv`.
- **Column picture:** reading `Ax = b` as `b = x₁a₁ + ⋯ + xₙaₙ`, a combination of the columns
  of `A`. The row picture, `(row i)·x = bᵢ`, gives the same `b`.
- **Dependent columns:** some nonzero combination of them is zero, so one lies in the span of
  the others.
- **Training set:** the observations a model is allowed to fit on.
- **Test set:** observations held back from fitting, used only to measure.
- **Test MSE:** the average squared prediction error over test observations, with `f̂` fixed
  beforehand.
- **Step:** the distance from an `f64` to its neighbour above, `2ᵉ × 2⁻⁵²` where
  `2ᵉ ≤ x < 2ᵉ⁺¹`. `EPSILON` is the step from 1 up to 2 only.
- **Step count:** how many steps a value is past the start of its range,
  `x = 2ᵉ + count × 2ᵉ × 2⁻⁵²`. Held in the last 52 bits. Every range has 2⁵² of them.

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
