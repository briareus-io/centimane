---
name: review-sessions
description: Review explicitly selected recorded sessions for intent corrections or other requested patterns.
---

Use this skill when the user explicitly requests review of named recorded sessions or a bounded
selection. Resolve ambiguity before accessing history. For a question about an exchange already
supplied, answer from that exchange and leave history unopened.

Before relying on external logs, resolve `external-source` as consumer `review-sessions` with
[the shared guidance](../../harness-src/resources/procedures/project-guidance.md).

Set `review_skill_dir` to the absolute directory containing this installed skill's loaded
`SKILL.md`. Keep the working directory in the target project. Follow “Review selected sessions”
and “Interpret the selected evidence” in [the shared guidance](../../harness-src/resources/procedures/session-review.md).
Use “Optional native analysis” only when a separate authorized host analysis serves the request.
Return coverage, findings, uncertainty and source references. The user decides on retention,
evaluation or adoption.
