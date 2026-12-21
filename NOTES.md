# Notes for the teacher

- `/teach floating-point comparison` was started on 2026-12-14 inside the models workspace.
  `AGENTS.md` still governs: `PROGRESS.md` is the record of evidence, lessons are reachable
  and numbers-first, the code is his.
- No learning record or glossary entry until he shows the understanding. Covered is not learned.
- His words are **neighbour** and **step**. Use them; mention "ULP" only as the name other texts use.
- Signals from 2026-12-14: he scratched the first f64 lesson, then asked "what are neighbor part?"
  and "where is the step coming from?". The first lesson used "neighbouring f64 values" without
  teaching it.
- Shared components live in `assets/`: `lesson.css`, and `check.js` (numeric boxes, answer in
  `data-a`, absolute tolerance in `data-tol`).
- Each lesson opens with the "from memory" questions of the one before.
- A lesson where he signs a choice gets a Typst sheet beside it. Lesson 0002 signs nothing.
- Lesson 0002 (`lessons/0002-the-step.html`) was written 2026-12-14 with the purpose stated first, because
  his question was "I don't understand the purpose behind the algorithm". Planned after it, one win each:
  0003 the gap a correct program shows (steps after several operations, and the 2-decimal sheet gap);
  0004 Dawson's function line by line, including why the relative rule breaks at 0; 0005 he signs the
  rule, with a Typst sheet. Adjust to what he shows.
- No reference page or glossary yet: `AGENTS.md` keeps new kinds of file inside the lesson until a second
  lesson needs them, and no term is recorded before he uses it correctly.
- A plain scaler on `1, 1, 5, 5` gives a sum of z² of 3.0000000000000004, one step above his sheet's 3
  (my scratch run, not his code). His own scaler may differ by order of operations.
- He asked for Casey Muratori's reference twice. It is the two listings in `RESOURCES.md`.
- 2026-12-17, after lesson 0002: his questions were about the ULP integer subtraction and why
  `max × EPSILON` fits every range. The second was a page defect; section 6 now has the
  "allowance in steps" table (1 to 2 steps). Lesson 0004 must teach `to_bits` ordering with
  numbers before Dawson's code: 1.0 → 4607182418800017408, next_up → …409; 1.5 to 3.0 is
  2⁵² steps by integer minus, 1.5 by float minus; opposite signs break it. He said "comparing
  to 0 is useless": correct it to "the relative and ULP rules are useless at 0".
- The local rustc is 1.99.1 on 2026-12-17; lesson 0002 cites 1.100.1, lesson 0003 cites 1.99.1.
- 2026-12-17 follow-up: he believed `x` is a power of two, so `x × EPSILON` would be "the same value
  as the larger one". Section 3's box and section 6 now write `x = m × 2ᵉ`, `1 ≤ m < 2`. Teach the
  significand `m` with numbers in 0004 before any bit layout. He also asked why Dawson does not combine
  the relative and ULP rules: the answer is that they measure the same thing (1–2 steps against n steps).
- 2026-12-17: after he found `m = 1.95` for 1000 he asked "what is actually under the machine". A
  lesson on the bit layout (sign, exponent field with bias 1023, fraction; `x * EPSILON` leaves the
  fraction and subtracts 52 from the exponent field; one `fmul`) was written as 0003 and he said "drop
  lesson 3" the same day. Reason not given. The file is deleted. The next lesson takes number 0003.
  Do not reuse the bit layout unless he asks again.
- 2026-12-17: lesson 0003 (`lessons/0003-the-gap.html`) written. Two gaps: the machine gap grows with
  operations (0.1 summed 10/100/1000 times: 1, 11, 99 steps) and the sheet gap (2 decimals, step 0.01,
  at most 0.005 when the sheet rounds once). Uses his case 3 (2.16 → gap 0.0051, 2.17 → 0.0049). He
  classifies each sheet number as kind 1 (exact) or kind 2 (rounded). It ends with a paper question for
  0004: an expected 0 and a program value of 1e-16 under `larger * EPSILON` (it rejects). Next: 0004
  Dawson's function line by line, with `to_bits` ordering first; then 0005 he signs.
- 2026-12-21, after lesson 0003: "a correct sum of" stopped him (now "two programs have no bug"), and
  "half a step" was stated without numbers (section 2 now has the 0.862–0.868 table). He asked again why
  `larger × EPSILON` and the integer ULP difference agree: fourth question on this point since 2026-12-17,
  none shown back. Lesson 0004 opens there, with boxes: at one `x`, 1 step apart and 2 steps apart, both
  rules. The local rustc is 1.100.1 again.
- 2026-12-21, later: he showed back both units at 0.87 (integer minus = 3 steps; float rule rejects, 1.74 < 3),
  first try, same day. He objected that only the relative rule had been explained: teach both sides of a
  comparison, never assert one. `to_bits` landed as "a position in a line"; no bit layout was needed.
  Lesson 0004 can take the positive case as known after one from-memory box, and spend itself on 0 and signs.
- He read "the other adds 1000" as adding the number 1000. Write the noun after every count.
- Lesson 0004 (`lessons/0004-the-zero.html`) written 2026-12-21: expected 0, the column 0.1, 0.2, 0.3 whose
  z of 0.2 is −2.78e-16 in my scratch scaler, Dawson's `AlmostEqualRelativeAndAbs` line by line, the absolute
  allowance as a floor. Verdict boxes use 1 = accept, 0 = reject. Next, 0005: he signs the rule (absolute
  allowance, multiple of EPSILON, what to do with 2-decimal sheet numbers), with a Typst sheet.
- Lesson 0005 (`lessons/0005-the-rule.html`) written 2026-12-21 with `lessons/rule.typ` (three choices, ten
  hand cases for the comparison). The page chooses nothing. Scratch measurements behind it: a one-loop scaler
  (`Σx² − nμ²`) on 0.1, 0.2, 0.3 gives a sum of z² 5 steps from 2, the two-loop one 0 steps; `3σ²` on
  1, 1, 5, 5 is 1 step below 16; the divisor-`n` bug gives σ = 2 and a sum of z² of 4. Verdicts on the sheet
  depend on what he signs: grade them by running Dawson's function with his `k` and `maxDiff`, not from a key.
  Dawson's "There is no silver bullet. You have to choose wisely." and Muratori's lines 57–67 were re-fetched
  and confirmed that day. Next: check the sheet, record the signed choices, then he writes the comparison and
  `test_scaler`. The mission ends there; ask before starting the next one (the scaler code, then MSE).
