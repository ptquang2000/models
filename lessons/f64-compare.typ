// Comparing two f64 in the scaler test. Lesson: lessons/0002-comparing-f64.html, section 6.
// Fill the blanks. The source text is what gets checked, not the PDF.
// Numbers come from lessons/scaler.typ.

= Comparing two f64

== Choices I sign

- Decimals my paper carries for a number that is not exact:
- Tolerance for a number copied from paper:
- Tolerance for a number that is exact:
- Why these, in one line each:

== 1. The floor and the ceiling of the paper tolerance

- Floor: the largest gap on my sheet between a paper number and the program's number (which number, and the gap):
- Ceiling: the smallest gap on my sheet between a right answer and a mistake I want caught (which mistake, and the gap):
- My tolerance, between them:

== 2. The divisor mistake, with numbers substituted

- Case 1, $sigma$ from a fit that divides by $n$:
- Distance to my sheet's $sigma$:
- Against my tolerance, the test (passes or fails):

== 3. The leak pair, with numbers substituted

- Distance between the honest $z$ of 8 and the leaked one:
- Against my tolerance, can the test tell them apart:

== 4. Which comparison each fixture gets

Write `eq` for `assert_eq!` or `tol` for a tolerance, and the reason in a few words.

- Case 1, $sigma$:
- Case 2, $sigma$ and the five $z$:
- Case 3, $z$ of 3:
- Case 3, $z$ of 8:
- Case 5, column 0:
- Case 5, column 1:
- Sum of $z^2$ over a fitted column equals $n - 1$:

== 5. NaN

- The comparison as I will write it (one line of Rust):
- What it does when the scaler returns NaN:
