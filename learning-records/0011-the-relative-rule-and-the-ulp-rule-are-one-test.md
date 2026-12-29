# The relative rule and the ULP rule are one test in two units

He derived that `gap <= larger × EPSILON` is a comparison of step counts: the allowance is `m` steps, so the check accepts a difference of 0 or 1 steps at each size. The integer rule counts the same steps with a minus on `to_bits`. This point took five questions from 2026-12-17 to 2026-12-29, so do not teach it again.

## Evidence

- 2026-12-21 at 1000: the four verdicts correct. The reason was half: "the gap at 1000 is big".
- 2026-12-21 at 0.87, first try: the integer minus gives `…082 − …079 = 3` steps, and the float rule rejects because `1.74 < 3`.
- 2026-12-29, derived by him, first try, three lines:
  `larger × EPSILON = (1 + k × 2⁻⁵²) × 2ᵉ × 2⁻⁵²`;
  `a − b = (ka − kb) × 2ᵉ × 2⁻⁵²`;
  so the check is `ka − kb <= 1 + ka × 2⁻⁵²`. He wrote `<` for `<=`.

## Implications

He did not say two things. The right side is `m`, from 1 up to 2. The second line assumes one `e` for `a` and `b`: across a power of two the lower side has steps of half the size, and the two rules can differ by one step. Not yet shown back: Dawson pairs each rule with an absolute check, not with the other rule.
