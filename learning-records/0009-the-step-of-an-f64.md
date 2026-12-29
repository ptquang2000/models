# The step of an `f64` is `2ᵉ × 2⁻⁵²`, and `x` is `m × 2ᵉ`

He finds the step at a value from the power of two at or below it, and he writes a value as `m × 2ᵉ` with `m` from 1 up to 2. A misconception is corrected: on 2026-12-17 he took `x` to be a power of two, so `x × EPSILON` looked like "the same value as the larger one".

## Evidence

- 2026-12-17, from memory: `1000 = 1.95 × 2⁹`, so `1000 × EPSILON` is 1.95 steps. Pass on the third try. First "0.20 × 2⁻⁴³", then "0.19": probably a decimal point one place off. He did not confirm the cause.
- 2026-12-29, his words, first try: "the step count is the same, but the step size is not".
- He reported lesson 0002 finished on 2026-12-17. The teacher did not see the boxes.

## Implications

`EPSILON` is the step from 1 up to 2 only. He used it as the step of the range 4 to 8 once, on 2026-12-29 (see [[0013-an-f64-is-a-range-and-a-step-count]]).
