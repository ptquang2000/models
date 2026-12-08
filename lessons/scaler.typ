// Scaler: signed choices and hand cases. Lesson: lessons/0001-scaler.html, section 9.
// Fill the blanks. The source text is what gets checked, not the PDF.

= Scaler hand cases

== Choices I sign

- Divisor of $sigma$ ($n$ or $n - 1$): n - 1
- Why: the population estimation
- Rule for $sigma = 0$ (error, or $z = 0$): error
- Why: mathematic correctness

== 1. One column: 1, 1, 5, 5

- $mu = 3$
- $sigma = 2.31$
- $z = -0.87, -0.87, 0.87, 0.87$
- Check, with numbers substituted (sum of $z$, sum of $z^2$): 0, 3

== 2. A second column: 1, 1, 3, 5, 5

- $mu = 3$
- $sigma = 2$
- $z = -1, -1, 0, 1, 1$
- Which of cases 1 and 2 has a whole-number $sigma$, and what that means for comparing two `f64` in the test: 2 has whole-number $sigma$

== 3. Rows that were not fitted on (fit from case 1)

- $z$ of the validation value 3: 0
- $z$ of the test value 8: 2.17

== 4. The leak pair

- $mu$ and $sigma$ if fit had run on 1, 1, 5, 5, 8: 4, 3
- $z$ of 8 with those: 1.33
- $z$ of 8 from case 3: 2.17

== 5. A table, shape (3, 2)

Column 0 is 10, 12, 14. Column 1 is 4, 1, 1.

- The grid, rows and columns named: rows are observation, columns are measurement
#table(
  columns: (auto, auto),
  [10], [4],
  [12], [1],
  [14], [1],
)
- What fit keeps:
#table(
  columns: (auto, auto, auto),
  [], [10], [4],
  [], [12], [1],
  [], [14], [1],
  [$mu$], [12], [2],
  [$sigma$], [2], [1.73],
)
- The transformed grid:
#table(
  columns: (auto, auto, auto),
  [], [-1], [1.15],
  [], [0], [-0.58],
  [], [1], [-0.58],
)

== 6. The constant column: 5, 5, 5, and a test value 7

- fit returns: error
- transform returns: nothing

== 7. Too few rows

- fit on a column with a single row, whose value is 4, returns: error
- fit on a column with no rows returns: error
