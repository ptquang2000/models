# Mean, sample standard deviation and `z`, by hand

He computes `μ`, `σ` (divisor `n − 1`) and `z` for a column and for a table, and names the leak when the fit sees a test row. Rounding `σ` before the division gave two wrong last digits, so he now keeps the full values to the end.

## Evidence

Seven hand cases in `lessons/scaler.typ`, all correct on 2026-12-09. The table of cases is in `PROGRESS.md`, because the cases are the fixtures of `test_scaler`. Case 3 was first 2.16 and case 5 first 1.16: both from a division by a rounded `σ`.

## Implications

Lesson 0003, closing question 3 (2026-12-21) was half right: he said that 2.17 keeps the full values to the end. He did not say that 2.16 rounded twice (`σ`, then `z`). Ask it again.
