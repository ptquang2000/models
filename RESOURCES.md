# Models Resources

## Local

In `docs/`, outside git. The page pins were checked against the files.

- Strang, *Introduction to Linear Algebra*, 5th ed., with its solutions manual.
  Use for: the linear algebra that a model needs. §1.3 box items and equations (2), (5): printed pp. 22–23. §12.1, mean and sample variance, equations (1) and (3): printed pp. 535–536; it divides by `N − 1`. §7.3 (PCA) puts samples in columns and measurements in rows, and subtracts the mean of each row: the transpose of ISL's layout and of his `Mat`.
- `james2023islp.pdf`, the ISLP edition that he reads.
  Use for: model assessment and each model. §2.2: printed pp. 27–39 = PDF pp. 37–49. §4.7.6, printed p. 185: standardizing, "fit and then applied"; that lab fits the scaler on all rows before the split, the leak that his harness must catch. Formula (6.6), printed p. 242, divides by `n`; printed p. 186 notes both conventions.
- Also on disk: `ISLR_First_Printing.pdf` (the R edition, different pagination), `The Elements of Statistical Learning.pdf`, `mml-book.pdf`, `bv_cvxbook.pdf`, `main_notes.pdf` (CS229), `ed3book_aug26.pdf` (Jurafsky & Martin).
  Use for: a second source when the two above do not cover a step. No page is pinned yet.

## Teaching method

- K. A. Stroud with D. J. Booth, *Engineering Mathematics*, 8th ed., 2020. [Publisher's preview, PDF](https://api.pageplace.de/preview/DT0400.9781352010282_A42593852/preview-9781352010282_A42593852.pdf).
  "How to use this book", printed p. xxiv, read 2027-01-01: numbered frames, a response in almost every frame with the answer in the next one, *Learning outcomes*, *Can You?* checklist, *Test exercise*, *Further problems*. Use for: the form of each lesson (`AGENTS.md`, *Lesson*). It is also a practice book for algebra, matrices and differentiation (Part I, Programmes F.1 to F.13, and Part II). It has no machine learning.
- [Article: "Method is more than the sum of its parts" by Nigel Steele, Times Higher Education, 2000](https://timeshighereducation.com/node/25727)
  Why Stroud's method works for a student who goes at their own pace. One opinion, by a former colleague. No ranking of textbooks for self-study was found that is better than forum opinion.

## Knowledge

Floating-point comparison, the topic of `MISSION.md`.


- [Article: "Floating Point Visually Explained" by Fabien Sanglard](https://www.fabiensanglard.net/floating_point_visually_explained/)
  Windows between powers of two, divided into equal offsets. Uses the 32-bit float. Use for: the picture behind the step. Assigned in lesson 0002.
- [Article: "Comparing Floating Point Numbers, 2012 Edition" by Bruce Dawson](https://randomascii.wordpress.com/2012/02/25/comparing-floating-point-numbers-2012-edition/)
  Absolute, relative and ULP comparisons, and where each fails. Read on or before 2026-12-14; the purpose did not land. Use for: the lessons on tolerance; return to it after them.
- [Docs: Rust standard library, primitive type `f64`](https://doc.rust-lang.org/std/primitive.f64.html)
  `EPSILON`, `next_up`, `next_down` (stable since 1.86), `total_cmp`, `is_nan`. Use for: any claim about what Rust does.
- [Essay: "Exposing Floating Point" by Bartosz Ciechanowski](https://ciechanow.ski/exposing-floating-point/), with the tool [float.exposed](https://float.exposed)
  The format bit by bit, and a page where each bit can be flipped. Use for: looking at one value's neighbours. The bit layout has been in the mission since 2026-12-29. Checked 2026-12-17: sections Encoding, Discrete Space, Raw Integer Value, and Double cover the layout and the integer trick.
- [Reference: "Double-precision floating-point format", Wikipedia](https://en.wikipedia.org/wiki/Double-precision_floating-point_format)
  Sections "binary64" and "Exponent encoding": 1 / 11 / 52 bits, bias 1023, exponent fields 0 and 2047. Read 2026-12-17. Use for: citing the layout, if a lesson needs it.
- [Article: "Tricks With the Floating-Point Format" by Bruce Dawson, 2012](https://randomascii.wordpress.com/2012/01/11/tricks-with-the-floating-point-format/)
  The 32-bit layout read as an integer; the post before his comparison article. Checked 2026-12-17, about 1,100 words. Use for: the 32-bit layout read as an integer.
- [Paper: "What Every Computer Scientist Should Know About Floating-Point Arithmetic" by D. Goldberg, 1991](https://docs.oracle.com/cd/E19957-01/806-3568/ncg_goldberg.html)
  The standard account of rounding error. Dense. Use for: citing a rule; not reachable as reading yet.
- [Code: `listing_0172_reference_haversine.cpp` by Casey Muratori (Computer, Enhance!, Part 4)](https://github.com/cmuratori/computer_enhance/blob/main/perfaware/part4/listing_0172_reference_haversine.cpp)
  `ApproxAreEqual`, lines 57-67: one fixed allowance, `Diff > -Epsilon && Diff < Epsilon` with `Epsilon = 0.00000001f`, and a comment on what the allowance trades. Read 2026-12-14. Use for: a practitioner choosing an absolute tolerance because the size of the answers is known. The video it belongs to, ["Reference Haversine Code"](https://www.computerenhance.com/p/reference-haversine-code), is for paid subscribers.
- [Code: `listing_0175_math_check.cpp` by Casey Muratori (same course)](https://github.com/cmuratori/computer_enhance/blob/main/perfaware/part4/listing_0175_math_check.cpp)
  Tables of reference answers written to about 70 digits, and a tester that records the largest and the average `fabs(Expected - Output)` and the input where the largest occurred. Read 2026-12-14. Use for: measuring the gap against a trusted reference before choosing an allowance. Assigned in lesson 0003: lines 19–27 (`math_test_result`) and 229–241 (the gap and the largest gap), pinned 2026-12-17.

## Wisdom (Communities)

- [Handmade Network forums](https://handmade.network/forums)
  Programmers who build from scratch, the tradition this repo follows. Use for: how people test numeric code without a framework.
- [The Rust Programming Language Forum](https://users.rust-lang.org)
  Use for: questions about `f64` behaviour in Rust.

No preference about joining communities is recorded yet.

## Gaps

- Casey Muratori has no article or free video on comparing floats. Checked 2026-12-14: the course table of contents has no title about floating point, precision, error or comparison. His position is readable only from the two listings above.
- Dawson's two final functions, `AlmostEqualUlpsAndAbs` and `AlmostEqualRelativeAndAbs`, are in the article's section "Infernal zero". Fetched whole on 2026-12-21 and copied into lesson 0004. `CompareAsInt.cpp` (opened 2026-12-21) holds older functions only, not these two.
- Dawson's code blocks did not survive the fetch on 2026-12-14. Take function bodies from his [`CompareAsInt.cpp`](https://github.com/randomascii/blogstuff/blob/main/FloatingPoint/CompareAsInt/CompareAsInt.cpp), not yet opened. The names `AlmostEqualRelativeAndAbs` and `AlmostEqualUlpsAndAbs` were not found in the article body.
- The Goldberg link was not opened on 2026-12-14; check it before citing a section.
