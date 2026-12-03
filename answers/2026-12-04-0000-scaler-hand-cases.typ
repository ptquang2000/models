// Answer file. The TA wrote the questions; the learner writes everything under "Answer".
// Render (optional, for your eyes only): typst watch answers/2026-12-04-0000-scaler-hand-cases.typ
// The agent grades this source text, not the PDF.
//
// Typst math crib (inside $ ... $; put spaces inside the dollars for a display line):
//   fraction      (a + b) / n          root        sqrt(x)
//   subscript     x_1   x_(i j)        power       x^2   A^T
//   sum           sum_(i=1)^n x_i      Greek       mu  sigma  lambda
//   matrix        mat(1, 2; 3, 4)      column      vec(1, 2, 3)
//   accents       hat(x)  overline(x)  relations   !=  <=  approx
//   product       a dot b              text        "train"

#set page(margin: 2cm)
#set text(size: 11pt)

= 0000 lab harness: the scaler, choices and hand cases

Element: `study/0000-lab-harness.md`, next step (the scaler). \
Asked: 2026-12-04. Material: the element's open choice and its "Hand cases" line. \
Paper first. No code output in this file: every number here comes from your hand.

== 1. Choices to sign

*1a.* A column that is constant on train has $sigma = 0$. Error, or $z = 0$ for that
column? State the rule in one sentence and what the caller sees.

*Answer:*


*1b.* Your $sigma$ divides by something. Name the divisor, and say why that one.

*Answer:*


Signed (name, date):

== 2. Case A, normal: a 3-row, 2-column train block

Choose the numbers yourself. Write the block as a grid, then $mu$ and $sigma$ for each
column, then the transformed block.

*Answer:*


== 3. Case B, edge: one held-out row

Choose one row that is not in the train block. Write its transformed values, and say in
one sentence which numbers from case A you used and which you did not compute.

*Answer:*


== 4. Case C, degenerate: a column constant on train

Change the block so that one column is constant on train. Write what `fit` and
`transform` give under the rule signed in 1a, for a train row and for a held-out row whose
value in that column differs.

*Answer:*


== 5. Cost

Before any code: the expected count for `fit` and for `transform` on a block of $n$ rows
and $d$ columns.

*Answer:*


== Result

// Filled by the TA after grading. The tracker row points here.
