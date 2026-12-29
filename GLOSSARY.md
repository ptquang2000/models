# Models Glossary

The words and letters of this workspace: linear algebra, statistics, model assessment, and floating-point comparison. A term is here only after he used it correctly.

## Linear algebra

**Linear combination**:
A sum of scalar multiples of vectors, `cu + dv`.

**Column picture**:
`Ax = b` read as `b = x₁a₁ + ⋯ + xₙaₙ`, a linear combination of the columns of `A`. The row picture, `(row i)·x = bᵢ`, gives the same `b`.

**Dependent columns**:
Columns where some nonzero linear combination is zero, so one column lies in the span of the others.

## Model assessment

**Training set**:
The observations that a model is allowed to fit on.

**Test set**:
The observations held back from fitting, used only to measure.

**Test MSE**:
The average squared prediction error over the test set, with `f̂` fixed beforehand.

## Floating point

**Neighbour**:
The next value that an `f64` can hold above a value, or below it.
_Avoid_: adjacent float

**Step**:
The distance from an `f64` to its neighbour above: `2ᵉ × 2⁻⁵²`, where `2ᵉ ≤ x < 2ᵉ⁺¹`. `EPSILON` is the step from 1 up to 2 only.
_Avoid_: ULP (the name in other texts), gap between floats

**Range**:
The values from one power of two up to the next, `2ᵉ` up to `2ᵉ⁺¹`. Each range holds 2⁵² values.
_Avoid_: window (Sanglard's word), binade

**Step count**:
How many steps a value is past the start of its range: `x = 2ᵉ + count × 2ᵉ × 2⁻⁵²`. The last 52 bits of the `f64` hold it.
_Avoid_: bucket (Sanglard's word), mantissa, fraction

## Symbols

A letter keeps one meaning in all lessons and dialogues.

| Letter | Meaning |
| --- | --- |
| `μ`, `σ`, `z` | The mean, the standard deviation (divisor `n − 1`), and the standardized value of a column |
| `n` | A count of rows |
| `e` | The power of two at or below a value: `2ᵉ ≤ x < 2ᵉ⁺¹` |
| `m` | The value over its power of two, `x = m × 2ᵉ`, from 1 up to 2 |
| `s` | The step count |
| `k` | The multiple in the relative check, `gap <= larger × k × EPSILON`. He has not signed it yet |
| `p` | A power that a lesson box asks for, as in `2ᵖ` |

Flagged: on 2026-12-29 he wrote the step count as `k`. Lesson 0005 and `lessons/rule.typ` already use `k` for the multiple, so the step count is `s`. His own lines in the learning records keep his `k`.
