---
type: Contract
title: Defects and lessons
description: What a defect report and a lesson state, and how the fix proceeds.
refinement: Sketched
depends_on:
- /architecture/knowledge-model/planning-model
status: draft
---
# Defects and lessons

A defect is a difference between expected and observed behavior. A lesson is an observation from
work that can change how a later task is done. Kept lessons are Planning records. The
[Planning model](planning-model.md) defines when to keep a defect or lesson.

## Defects

A defect report states the expected behavior, the observed behavior, the affected scope and how to
reproduce the observation. Refer to the maintained expectation and identify the actual input,
entry point, configuration and relevant baseline where they change the result. Include enough of
the failing result or a precise evidence reference for the next executor to recognize the same
failure. Identify a reproduction step that remains unavailable when the observation cannot yet be
repeated. Label a suspected cause unchecked until someone checks it. If the problem already has a
defect report, add the observation there. Retain exact revisions in Planning where the evidence
depends on them.
[Record baselines](retention.md#exact-revisions)

Set a new Defect's `state` to `Open`. Keep it open while follow-up remains. Use `Resolved` when
the body records the outcome, the evidence or authorized disposition that supports it, and the
scope it covers. When a correction was verified, identify the check and the result that
distinguishes it from the original failure. If new evidence leaves follow-up outstanding,
return the record to `Open` and describe what remains.

## Lessons

A Lesson states what happened and what to do differently in a later task. Its body carries those
facts and any follow-up context.

## Corrections

Recording a defect or lesson changes nothing else. The fix proceeds as a [direct
correction](../../capabilities/delivery/variants/direct-correction.md) or [managed
delivery](../../capabilities/delivery/variants/managed-delivery.md).

When coordination requires a WorkItem, link the Defect from the brief and give the executor
the assigned fix or investigation and its check there. When a correction establishes a lasting
technical decision or a reusable entry point, reconcile it with the appropriate Product owner.
Keep the observed discrepancy and its disposition in the Defect while they serve follow-up.
[Reconciling a WorkItem outcome](../coordination/knowledge-lifecycle.md#reconciling-a-workitem-outcome)

When recurring defects or repairs call the value or feasibility of the same guarantee into question,
use [layer precedence](../coordination/knowledge-lifecycle.md#layer-precedence) to bring the
question to whoever can change that guarantee. Give one representative failing case, the user
impact, and the trade-off of a simpler outcome if one is available. The agreed guarantee governs
acceptance until its decision-maker changes it. Identify which work depends on the pending choice
and continue eligible independent work.
