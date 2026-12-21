// The f64 comparison rule: signed choices and hand cases.
// Lesson: lessons/0005-the-rule.html, section 6.
// Fill the blanks. The source text is what gets checked, not the PDF.

= The comparison rule

== Choices I sign

A reason is a number from the lesson or from my own run.

- The multiple $k$ in `gap <= larger * k * f64::EPSILON` (lesson section 2):
- Why:
- The absolute allowance for `test_scaler` (lesson section 3):
- Why:
- The way for the sheet numbers written to 2 decimals: A, B, C, or a mix (lesson section 4):
- Why:
- If A: the second allowance, and how the test says which kind an expected number is:
- If B: the seven numbers, rewritten:
- If C: the relation for each of the seven numbers:

== Hand cases for the comparison

For each pair: the verdict my signed rule gives (accept or reject), and what gave it
(the absolute check, the relative check, or neither). "Steps" are steps of the `f64`.

== 1. Expected 3, the program held 3.0000000000000004 (1 step above 3)

- Verdict:
- Given by:

== 2. Expected 2, the program held 2.000000000000002 (5 steps above 2)

- Verdict:
- Given by:

== 3. Expected 0, the program held -2.78e-16

- Verdict:
- Given by:

== 4. Expected 0, the program held 1e-10

- Verdict:
- Given by:

== 5. Expected -1000, the program held 1 step below -1000 (gap 1.14e-13)

- Verdict:
- Given by:

== 6. Expected 3, the program held 5

- Verdict:
- Given by:

== 7. Case 1 of the scaler sheet: $sigma$, the program held 2.309401076758503

- What my test compares it with, under the way I signed:
- Verdict:
- Given by:

== 8. The same check as case 7, on a program that divides by $n$ and holds $sigma = 2$

- Verdict:
- Given by:

== 9. Order of the arguments

- Case 1 with the two numbers swapped. Verdict:
- Why it is the same or different:

== 10. One pair of my own

A pair my rule rejects, that I want rejected.

- Expected:
- The program held:
- Verdict:
- Given by:
