---
type: Criterion
title: A judged task comparison explains solution trade-offs
description: >-
  The owner can trace the recommendation for a one-off task to judgments on the requested
  dimensions and evidence from the implementations compared.
refinement: Sketched
manual: true
capability: /capabilities/improvement/compare-task-solutions
status: draft
---
# A judged task comparison explains solution trade-offs

Give Centimane one implementation task, at least two eligible model and reasoning-effort
combinations, and the dimensions the owner wants evaluated. The owner can request this comparison
without a tier selection. The attempts start from the same relevant task inputs and project state.
The report identifies which combinations ran, the actual outputs judged, and the outcome of each
attempt, including missing or incomplete outputs.

The judge reports a judgment for each available candidate on each requested dimension and cites the
specific output or check result that supports it. The report identifies any dimension where evidence
is insufficient and distinguishes observed checks from the judge's qualitative assessment. When a
candidate's effective binding is unknown, an evidenced judgment about its artifact can still help
the owner evaluate the solution. Any recommendation that depends on identifying that binding remains
open. Producer self-reports and configured model names alone cannot establish what the candidate
did.

For example, the owner asks for correctness, maintainability, and elapsed time to complete the task.
Both candidates pass the required checks, one makes fewer assumptions about future changes, and the
other completes the task faster. The report explains the maintainability judgment with details from
the actual changes and gives the observed timing evidence. Per-candidate elapsed times use
comparable intervals. The report keeps any observed time spent waiting for other candidates or on
shared judging separate from per-candidate time. If a checked outcome depends on shared judgment and
its time cannot be attributed per candidate, the report states which interval it can compare.

The report ties any recommendation to the requested dimensions. If the choice depends on the
relative importance of speed and maintainability, it names the combination best supported for each
priority and shows the trade-off. If observations are insufficient to recommend a combination, it
identifies what remains inconclusive. A single unexplained score or a winner chosen without
addressing a requested dimension fails the case.

When the evidence supports a model and effort recommendation, the owner can see it even if they
select no implementation for delivery. Delivery and human acceptance follow the applicable project
process.
