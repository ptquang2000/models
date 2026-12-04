// Scaler: signed choices and hand cases. Lesson: lessons/0001-scaler.html, section 9.
// Fill the blanks. The source text is what gets checked, not the PDF.

= Scaler hand cases

== Choices I sign

- Divisor of $sigma$ ($n$ or $n - 1$):
- Why:
- Rule for $sigma = 0$ (error, or $z = 0$):
- Why:

== 1. One column: 1, 1, 5, 5

- $mu =$
- $sigma =$
- $z =$
- Check, with numbers substituted (sum of $z$, sum of $z^2$):

== 2. A second column: 1, 1, 3, 5, 5

- $mu =$
- $sigma =$
- $z =$
- Which of cases 1 and 2 has a whole-number $sigma$, and what that means for comparing two `f64` in the test:

== 3. Rows that were not fitted on (fit from case 1)

- $z$ of the validation value 3:
- $z$ of the test value 8:

== 4. The leak pair

- $mu$ and $sigma$ if fit had run on 1, 1, 5, 5, 8:
- $z$ of 8 with those:
- $z$ of 8 from case 3:

== 5. A table, shape (3, 2)

Column 0 is 10, 12, 14. Column 1 is 4, 1, 1.

- The grid, rows and columns named:
- What fit keeps:
- The transformed grid:

== 6. The constant column: 5, 5, 5, and a test value 7

- fit returns:
- transform returns:

== 7. Too few rows

- fit on the one-row column 4 returns:
- fit on a column with no rows returns:
