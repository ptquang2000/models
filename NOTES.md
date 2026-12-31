# Notes for the teacher

## How he learns

- **Numbers first.** A definition alone has not landed once. A small computed case has, each time, and two contrasting cases work better than one.
- **He checks by assertion.** He has written "it matches `b`" with no computation. Ask for the substituted number.
- **Rows and columns are the fragile point, not the arithmetic.** Ask for the grid before the product (learning records 0001, 0004, 0006).
- **A dialogue cleared what four lessons did not** (2026-12-29). He asked one small thing at a time, each answer was a few lines with a table, and he wrote the next formula himself for a check. If a lesson leaves "a foggy picture", do this and do not write one more lesson. The teacher's reading, which he has not confirmed: the lessons gave the step in words and by range, and the one formula with the step count in it was missing.
- **Write the noun after each count.** He read "the other adds 1000" as adding the number 1000.
- **Teach both sides of a comparison.** Never assert one side.
- **He wants the style of a self-study textbook** (2027-01-01). He called the explanations "very messy", and asked for the style of the most recommended textbook for a self-taught person. The teacher chose Stroud; the form is in `AGENTS.md`, *Lesson*.

## Open items to ask again

- The explain-back of Strang §1.1, §1.2, §1.3 (learning record 0007).
- Lesson 0003 closing question 2 in its new wording, and the half step of the sheet (0010).
- Lesson 0003 closing question 3: that 2.16 rounded twice (0008).
- Dawson pairs each rule with an absolute check, not with the other rule (0011).
- Where the two allowance sizes come from (0012).
- The four new boxes in lesson 0002 section 3 (0013).

## Working notes

- 2027-01-01: lessons 0001 to 0005 were rewritten in Stroud's form. The section numbers and the old
  boxes are the same, so older notes, the sheets and his saved entries still point to the right
  place. New boxes have a `data-id`: `a…` in a section, `t…` in the test exercise. He has not done
  them. In lesson 0005 section 2.1, the boxes on 1, 1, 5, 5 ask the open check of 2026-12-31
  (`Σx²`, `nμ²`, the difference). The derivation of `Σx² − nμ²` is still *shown*, in a `<details>`.
  A power is `p` on every page now; 0003 and 0004 used `k`.

- `/teach floating-point comparison` was started on 2026-12-14 inside the models workspace.
  On 2026-12-29 the workspace took the layout of the `teach` skill: evidence of learning is in
  `learning-records/`, terms and letters are in `GLOSSARY.md`, and `PROGRESS.md` holds the build
  only. `AGENTS.md` still governs: lessons are reachable and numbers-first, the code is his.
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
- No reference page yet: `AGENTS.md` keeps new kinds of file inside the lesson until a second
  lesson needs them. `GLOSSARY.md` started on 2026-12-29; no term goes in before he uses it correctly.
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
  He asked again on 2026-12-29, and the bit layout is now in `MISSION.md` and in lesson 0002 section 3.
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
- 2026-12-31: "what is loop in section 2" of lesson 0005. The page said "one loop" and "two loops"
  without saying what is walked, and section 1 said "two-pass" for the same thing. Section 2 now
  defines a loop as one walk over the rows and shows what each loop adds up on 0.1, 0.2, 0.3.
  Not shown back yet; closing question 1 of 0005 asks it.
  Same day: "why Σx² − nμ² but not Σ(x − nμ)²?" The page gave the one-loop formula with no
  derivation. Shown (not derived by him): the square opened, `Σx = nμ`. Section 2 now has it.
  Asked him to check it on 1, 1, 5, 5 (`Σx² = 52`, `nμ² = 36`, difference 16). No answer yet.
- 2026-12-29: a dialogue from "1 is 2^0, how to present in f64" to his own derivation of the relative
  check (learning records 0011 and 0013). Lesson 0002 got the range and step count subsection, the
  64-bit split, and "the check never divides". The letter `k` had three meanings (a power, the multiple,
  the step count): lessons now use `p`, `k`, `s`. The sheet `lessons/rule.typ` is still blank. Next:
  check the sheet when he fills it.
