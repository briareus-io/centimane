---
type: Skill
title: Review sessions
description: >-
  Review explicitly selected recorded sessions for intent corrections or other requested
  patterns.
resources:
- source: resources/procedures/project-guidance.md
  shared: true
- source: resources/procedures/known-project-guidance.md
  shared: true
- source: resources/procedures/session-review.md
  shared: true
- source: resources/session/session-index.py
  destination: scripts/session-index.py
- source: resources/session/analyze.py
  destination: scripts/improvement.py
sources:
- resource: okf://harness.assets/resources/procedures/known-project-guidance.md
  id: procedure-known-project-guidance
- resource: okf://harness.assets/resources/procedures/session-review.md
  id: procedure-session-review
- id: session-mining
  resource: okf://product.main/capabilities/improvement/session-mining.md
---
## Explain a supplied exchange

For an explanation of the supplied exchange alone, answer from its request, response or action, and
any correction. Stop before opening history or procedures.

## Review selected recordings

Access recorded history only on explicit request for named sessions or a bounded selection. An
ambiguous selection needs clarification.

1. **Check external sources.** Read only the short “Resolve known project guidance” procedure
   in {{resource:resources/procedures/known-project-guidance.md}}. Follow its enrollment and check
   steps for consumer `review-sessions`, decision `external-source`, before opening recordings or
   additional guidance.
   Read the applicable rules it returns before using the logs. Open a further procedure only when
   the result or an applicable rule calls for it.

2. **Inspect and interpret.** Set `review_skill_dir` to this installed skill's absolute directory.
   Keep the working directory in the target project. Follow “Review selected sessions” and
   “Interpret the selected evidence” in
   {{resource:resources/procedures/session-review.md#review-selected-sessions}}.
   With a whole-file reader, select the ordinary review sections:

   ```sh
   awk '/^## Review selected sessions$/ { show = 1 } /^## Optional native analysis$/ { exit } show' \
     "$review_skill_dir/../../resources/procedures/session-review.md"
   ```

3. **Report.** Return coverage, findings, uncertainty and source references. The user decides on
   retention, evaluation or adoption.

## If the enrollment check fails

Follow “Recover an unresolved enrollment check” in
{{resource:resources/procedures/project-guidance.md#recover-an-unresolved-enrollment-check}} only
if the check is unresolved or unavailable. Hold the affected review while source access is unresolved.

## Run optional native analysis

Only for separately authorized host analysis, use “Optional native analysis” in
{{resource:resources/procedures/session-review.md#optional-native-analysis}} with the authorized
host, model, effort and evidence.
