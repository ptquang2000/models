# Mission: machine learning from scratch

## Why

I want to be able to look at a dataset, name the problem type, and build the model that
fits it — with my own code and my own understanding of why it works. Libraries should be
a convenience I choose, not a black box I depend on. The math is the bottleneck I am
fixing: I tend to over-study and do every textbook exercise, which burns time without
producing understanding.

## Success looks like

- Implement linear regression, logistic regression, k-means, and naive Bayes from a blank
  file, from memory, without an ML library.
- Derive the normal equations from the projection picture, and the logistic gradient from
  the likelihood, on paper, without notes.
- Explain the upgrade paths — random forest, XGBoost, hierarchical clustering, DBSCAN,
  TF-IDF + logistic regression — and when each one beats its starter model.
- Take one dataset end to end: split, baseline, train, evaluate, diagnose, compare, and
  defend the choice with numbers rather than vibes.
- Read the linear algebra I actually need, at the depth the model needs it, not the whole
  book.

## Constraints

- Self-directed and deadline-free. Work continues until each gate in `reference/curriculum.html` is
  met, not until a date or a session count.
- Stack: Rust, compiled with `rustc` through the build scripts, on a hand-rolled matrix over
  an arena. Model code uses no ML crate. The oracle is a hand-computed fixture.
- Programming is a prerequisite. The path tests it once and does not teach it. A failure
  adds a repair unit, not a new core element.
- The path is study-element based. Each model has a diagnostic, a concept lesson, a build,
  an explain-back, and a reference card. The build grows one observed step at a time; its
  shape is found, not planned.
- The linear algebra text on hand is Strang, *Introduction to Linear Algebra*, 5th ed.
  (`docs/`). It is the spine of the math track, not the only permitted source.
- Math study is scope-bound, not time-bound: the assigned subset of problems is the unit of
  work, and finishing that subset is the only stopping rule. Completing a chapter is not a
  goal; using a section is.
- No GPUs assumed. Everything must run on a laptop CPU in seconds.

## Out of scope (for now)

- Deep learning and neural networks.
- Distributed training, big-data tooling, MLOps, serving.
- Kaggle leaderboard optimization.
- Implementing papers that need GPU-scale compute.
- Calculus, probability, and optimization from cover to cover — only the pieces the
  models require.

## Open questions

- Which dataset domains are interesting enough to sustain the capstone?
