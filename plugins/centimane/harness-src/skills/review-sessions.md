---
type: Skill
title: Review sessions
description: >-
  Review explicitly selected recorded sessions for intent corrections or other requested
  patterns.
resources:
- source: resources/procedures/project-guidance.md
  shared: true
- source: resources/procedures/session-review.md
  shared: true
- source: resources/session/session-index.py
  destination: scripts/session-index.py
- source: resources/session/analyze.py
  destination: scripts/improvement.py
sources:
- resource: okf://harness.assets/resources/procedures/session-review.md
  id: procedure-session-review
- id: session-mining
  resource: okf://product.main/capabilities/improvement/session-mining.md
---
Use this skill when the user explicitly requests review of named recorded sessions or a bounded
selection. Resolve ambiguity before accessing history. For a question about an exchange already
supplied, answer from that exchange and leave history unopened.

Before relying on external logs, resolve `external-source` as consumer `review-sessions` with
{{resource:resources/procedures/project-guidance.md}}.

Set `review_skill_dir` to the absolute directory containing this installed skill's loaded
`SKILL.md`. Keep the working directory in the target project. Follow “Review selected sessions”
and “Interpret the selected evidence” in {{resource:resources/procedures/session-review.md}}.
Use “Optional native analysis” only when a separate authorized host analysis serves the request.
Return coverage, findings, uncertainty and source references. The user decides on retention,
evaluation or adoption.
