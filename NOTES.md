# Notes for the teacher

- `/teach floating-point comparison` was started on 2026-12-14 inside the models workspace.
  `AGENTS.md` still governs: `PROGRESS.md` is the record of evidence, lessons are reachable
  and numbers-first, the code is his.
- No learning record or glossary entry until he shows the understanding. Covered is not learned.
- His words are **neighbour** and **step**. Use them; mention "ULP" only as the name other texts use.
- Signals from 2026-12-14: he scratched the first f64 lesson, then asked "what are neighbor part?"
  and "where is the step coming from?". The first lesson used "neighbouring f64 values" without
  teaching it.
- Shared components live in `assets/`: `lesson.css`, and `check.js` (numeric boxes, answer in
  `data-a`, absolute tolerance in `data-tol`).
- Each lesson opens with the "from memory" questions of the one before.
- A lesson where he signs a choice gets a Typst sheet beside it. Lesson 0002 signs nothing.
- Lesson 0002 (`lessons/0002-the-step.html`) was written 2026-12-14 with the purpose stated first, because
  his question was "I don't understand the purpose behind the algorithm". Planned after it, one win each:
  0003 the gap a correct program shows (steps after several operations, and the 2-decimal sheet gap);
  0004 Dawson's function line by line, including why the relative rule breaks at 0; 0005 he signs the
  rule, with a Typst sheet. Adjust to what he shows.
- No reference page or glossary yet: `AGENTS.md` keeps new kinds of file inside the lesson until a second
  lesson needs them, and no term is recorded before he uses it correctly.
- A plain scaler on `1, 1, 5, 5` gives a sum of z² of 3.0000000000000004, one step above his sheet's 3
  (my scratch run, not his code). His own scaler may differ by order of operations.
- He asked for Casey Muratori's reference twice. It is the two listings in `RESOURCES.md`.
