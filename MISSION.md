# Mission: Floating-point comparison

Drafted 2026-12-14 from `PROGRESS.md` and what I said that day. Mine to correct.

## Why
`test_scaler` must compare an `f64` from my program with a number from my hand sheet, and I
have not signed how. Every model after the scaler returns `f64`, so the rule I sign is the
rule every later test uses. I have read Bruce Dawson's 2012 article and the purpose of its
algorithm did not land.

## Success looks like
- For any `f64`, I work out by hand how far it is from its neighbour.
- For each line of Dawson's final function, I name what breaks without it, with a number.
- For a test of mine, I say which gap a correct program can show and how large it is.
- I sign the comparison rule for `test_scaler` and write the comparison myself.
- When a later test compares unscaled numbers, I can say whether the rule still holds.

## Constraints
- I write the code and derive the formulas. The assistant teaches and checks (`AGENTS.md`).
- Numbers first: two small contrasting cases, then the definition.
- A lesson assumes only what `learning-records/` and `GLOSSARY.md` say I have.
- No deadline.

## In scope, corrected 2026-12-29
- The bit layout of an `f64`: 1 sign bit, 11 bits for the range (`e + 1023`), 52 bits for
  the step count. The first draft put it out of scope. It is what made the step and the
  comparison clear, so lessons use it.

## Out of scope
- Subnormal numbers, the reserved bit patterns (infinity, NaN), `f32`.
- Compiler flags, extended precision, and error analysis of whole algorithms.
