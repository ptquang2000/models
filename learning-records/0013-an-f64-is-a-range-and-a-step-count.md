# An `f64` is a range and a step count: `x = 2ᵉ + k × 2ᵉ × 2⁻⁵²`

He wrote the formula himself and reads it from the bits: 1 sign bit, 11 bits that hold `e + 1023`, 52 bits that hold the step count. Each range has 2⁵² values, so the step is the width of the range over 2⁵². This was the missing piece: his words on 2026-12-29 were "Before this conversation, lessons still gives a foggy picture."

## Evidence

2026-12-29, in a dialogue that he started with "1 is 2^0, how to present in f64":

- `5 = 2² + k × 2⁻⁵²`: wrong, the step of the range 1 to 2 in the range 4 to 8. Then `5 = 2² + k × 2² × 2⁻⁵²`, with `k` the step count: correct, `k = 2⁵⁰`.
- The general form `x = 2ᵉ + k × 2ᵉ × 2⁻⁵²`: correct, first try.
- A misreading on the way: he took 2⁻¹⁰ as the smallest range, from `1023 = 2¹⁰ − 1`. 1023 is a number to subtract, not a power. The smallest ordinary range starts at 2⁻¹⁰²².

## Implications

- The mission changed: the bit layout was out of scope, and it is in scope now (`MISSION.md`, 2026-12-29).
- He asked "what is under the machine" on 2026-12-17, and the lesson on it was dropped that day. A question about the mechanism is a reason to teach it.
- His letter for the step count is `k`. Lessons write it `s` (see `GLOSSARY.md`).
- Named, not taught: the subnormal values, and the stored numbers 0 and 2047.
- The four new boxes in lesson 0002 section 3 are not done.
