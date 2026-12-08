# Handoff: rebuild the teaching workspace

For the next session. Delete this file when the new workspace stands.

## The task

Rebuild the teaching workspace in this repo from nothing, one observed step at a time. The
learner's proven state is `PROGRESS.md`; read it first and trust nothing else about what he
knows. His code (`models.rs`, the three platform files, `test_models.rs`, `data/`, the build
scripts) is his and works; do not change it.

On 2026-12-04 every teaching file was removed at the learner's request: the charter
(`AGENTS.md`), `MISSION.md`, `NOTES.md`, `RESOURCES.md`, and the directories `study/`,
`lessons/`, `reference/`, `learning-records/`, `answers/`, `assets/`. They are in git at
commit `fc1dbfe` if a fact is needed. Do not restore them as a structure.

## Why the old workspace failed

These are the learner's reports and what the files showed. The new workspace has to pass
all four.

1. **Questions came before knowledge.** Every lab and gate was introduced without its base
   knowledge. The scaler step asked him to choose a divisor for `σ` and a rule for `σ = 0`
   while no file had said what `σ` is. His words: "I can not make any progress on my own."
2. **The cited source was out of reach.** The fix attempted on 2026-12-04 pointed him at
   Strang §12.1, pp. 535–536. He has finished chapter 1 only. His words: "I don't think it
   is possible for me to read Strang pp. 535–536." A page reference is not teaching. A
   lesson has to carry the knowledge itself, starting from what `PROGRESS.md` says he has,
   and a source is cited to be trusted, not to be read first, unless it is within his reach.
3. **The math ran on a separate track from the build.** The plan filed mean and variance
   under a track four models away, and spent the sessions quizzing chapter 1, while the
   build in front of him needed mean and spread.
4. **Process outgrew the work.** A 22 KB charter, ten kinds of file, and three rewrites of
   the workspace (2026-11-26, 2026-12-03, 2026-12-04) moved no status. Elements, gates,
   diagnostics, and explain-backs were written for seven models before the first one had a
   lesson he could use.

## How to rebuild

- **Destination:** the learner can take his next step alone, from one page, and the page
  after it exists only when he gets there.
- **Next step:** one self-contained lesson for the scaler. It teaches mean, spread, and
  standardizing on small numbers, assuming only arithmetic, chapter 1, and ISL §2.2. It has
  practice with immediate self-check, and it ends at the hand cases he needs for the code.
  It is observed working when he completes it without asking what a word means.
- **Then compress.** Write a rule, a template, a tracker format, or a shared asset only when
  a second lesson needs the same thing. The first lesson needs no charter. Let the workspace
  be whatever the working lessons leave behind.
- Keep `PROGRESS.md` true as evidence arrives. It is the only state file today.

## What the learner has decided, and still wants

- He writes every model and derives every formula. Teach, review, and check; never
  implement a loss, gradient, split, distance, or update for him. On an explicit "show me",
  mark the item as shown, to be redone from a blank file.
- Progress moves on evidence only: a run that was seen, an answer that was checked.
- Numbers before notation. Two contrasting small cases before a definition.
- Pinpointed, reachable reading. Never "read chapter 4".
- Curated math: his failure mode is doing every textbook problem. Assign a small fixed
  subset and stop.
- No deadlines, no session budgets. Direct feedback, no praise padding, at most three review
  comments.
- Written answers in Typst source files. Typst is installed (`/usr/bin/typst`).
- No commits unless he asks.
- Stack, layout, and build are in `PROGRESS.md` under *Choices I signed*.

## The path he chose (a heading, not a plan)

Lab harness (split, scaler, MSE, a leak test) → linear regression, closed form → linear
regression, gradient descent → logistic regression → k-means → multinomial naive Bayes → a
capstone on one dataset. Upgrades (random forest, XGBoost, hierarchical clustering, DBSCAN,
TF-IDF) are explain-only. The capstone dataset is not chosen.

## Open at the moment of handoff

- The scaler: choices signed and hand cases checked on 2026-12-09 (see `PROGRESS.md`). One
  stale number in case 4 and the `f64` comparison rule are open. No test, no code.
- On 2026-12-04 he was shown `μ`, `σ`, `z`, `fit`, and `transform` on the column `2, 4, 6`.
  He has not answered a question on them. Treat them as unseen.
- Three questions from code review, for him, not tasks: `models.rs:280` and `:298` write the
  same "finish one number" block; `mean` (`:95`) and `FileNumbers::sum` (`:244`) fold a
  slice the same way; the `TODO` at `:281` says the numbers must be adjacent, and `split`
  reads the tape as one slice.

## Sources on disk

`docs/` is local and not in git. Page pins below were checked against the files.

- Strang, *Introduction to Linear Algebra*, 5th ed., and its solutions manual. §1.3 box
  items and equations (2), (5): printed pp. 22–23. §12.1 mean and sample variance,
  equations (1) and (3): printed pp. 535–536. Strang divides the sample variance by `N − 1`.
- `james2023islp.pdf` (ISLP, the edition he reads). §2.2: printed pp. 27–39 = PDF pp. 37–49.
  Standardizing, and "fit and then applied": §4.7.6, printed p. 185; that lab fits the scaler
  on all rows before splitting, which is the leak his harness must catch. Formula (6.6),
  printed p. 242, divides by `n`. Printed p. 186 notes both conventions.
- `ISLR_First_Printing.pdf` (the R edition, different pagination), `The Elements of
  Statistical Learning.pdf`, `mml-book.pdf`, `bv_cvxbook.pdf`, `main_notes.pdf` (CS229),
  `ed3book_aug26.pdf` (Jurafsky & Martin).

## Prompt to start the next session

> Read `HANDOFF.md` and `PROGRESS.md`. Rebuild the teaching workspace with /teach, using the
> /handmade approach: one self-contained lesson for my next step first, then only what a
> second lesson proves is needed.
