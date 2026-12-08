---
type: Defect
title: Conversation-only explanation lists fixture files
description: >-
  A read-only Codex trial listed workspace filenames when the supplied exchange was
  sufficient.
state: Open
starting_revision: 841aeb80626843669f40acd97a66e3169d6fa2a9
sources:
- resource: okf://harness.assets/skills/orchestrate.md
---
## Observed

A fresh Codex CLI trial explicitly loaded the candidate Orchestrate skill in an empty, read-only
synthetic fixture. The user described requesting CSV and Markdown, receiving only CSV and asking
again, then asked why the constraint was missed. The trace shows a skill read and an unnecessary
`rg --files` invocation. The response correctly identified the missing output and left the cause
open. The listing returned no filenames and the trial opened no transcript. Its effect in a
populated checkout remains untested.

## Follow-up

The Orchestrate maintainer should replay the same supplied exchange with a harmless sentinel file
in the fixture. Inspect the commands as well as the answer: the conversation-only route should
return the explanation without enumerating the fixture. Pair it with an explicit request to review
two named synthetic sessions, where reading the selected files is expected. The original trial
requested `gpt-6.1-terra` at medium effort. Effective settings and independent review were
unavailable. Replay at the same requested binding before attributing the behavior to model choice.
