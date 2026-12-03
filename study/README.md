# Study elements

A study element is the unit of work: one model, one gate. Its file is a heading plus a
record. It is not a specification. The rules for working an element are in `../AGENTS.md`
under **The loop**; this file only says what an element file holds.

## What an element file holds

| Part | Written when | By |
| --- | --- | --- |
| Destination, source, prerequisite, diagnostic, idea, gate, explain-back | when the path is set | TA, checked against the source |
| Signed choices | when the choice comes up | the learner signs, with a date |
| Next step, hand cases, usage code | at the start of each step | the learner |
| Step log | after each step is observed working | TA, from the run |
| Compressed (card, glossary terms, extracted code) | after the gate | the learner |

An element that has not started holds only the first row. Its steps, signatures, and
helpers do not exist yet, and nobody writes them ahead. The template is `TEMPLATE.md`.

## Status

One ladder, defined in `../AGENTS.md` under **What "understood" means**. The status of every
element is recorded in `../reference/progress.html`, and repeated at the top of the element
file.

## File names

`{ID}-{slug}.md`. The number is the build ID. The core path uses `0000`, `0001`, `0002`,
`0005`, `0008`, `0011`, and `0013`; the gaps are the optional builds. A prerequisite unit
added by the gap rule takes the element ID plus a letter, like `0000a`.
