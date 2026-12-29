# The gap is measured, the allowance is chosen

He separates the two words: a test measures a gap and accepts it when `gap <= allowance`. He knows two sources of a gap in a correct program: rounding in the machine, which grows with the count of operations, and a sheet that is written to 2 decimals, which is at most half a step of the sheet (0.005).

## Evidence

- Lesson 0003, closing question 1, 2026-12-21: the largest gap of a sheet with 3 decimals is `0.001 / 2 = 0.0005`. Pass, on the day of the lesson.
- Closing question 2, 2026-12-21: more additions give more roundings. Pass on the reason, after two defects in the wording of the page.
- 2026-12-21: he asked for "allowance" against "gap", and why the sheet gap is half a step. Both were answered and are now in lesson 0003.

## Implications

Not yet shown back: closing question 2 in its new wording ("a list of 4 numbers", "a list of 1000 numbers"), and the half step of the sheet.
