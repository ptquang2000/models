# At an expected 0, only an absolute allowance works

He states Dawson's argument: an expected 0 takes the absolute allowance, a number away from 0 takes the relative one, and no one setting fits each program. A misconception is corrected: on 2026-12-17 he said "comparing to 0 is useless". Only the relative rule and the ULP rule fail at 0.

## Evidence

2026-12-21, after lesson 0004 and the two assigned sections of Dawson. His words: "know what numbers I will compare against, and choose the absolute/relative allowance based on my needs". Pass.

## Implications

He did not say where the sizes come from. The absolute allowance comes from the numbers that the program subtracted (about `maxInput × EPSILON`), not from the expected 0. The steps of the relative allowance come from the count of operations. Lesson 0005 asks him to sign these two numbers: check both reasons on `lessons/rule.typ`.
