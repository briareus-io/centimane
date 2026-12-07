---
type: GuidanceRule
title: Assess task complexity
decisions:
- work-planning
skills:
- plan-work
owner: Centimane maintainers
applies_when: >-
  An assignment needs a complexity assessment for planning, model selection or a
  calibration preview.
effect: obligation
rule_refs:
- locator: okf://harness.assets/resources/procedures/plan-work
  heading:
  - Plan work procedure
  - Assess WorkItem complexity
description: WorkItem complexity signals for planning and model selection decisions.
---
# Assess task complexity

## Classification rules

Apply these levels to the assignment at hand. They follow the
[WorkItem complexity definitions](okf://harness.assets/resources/procedures/plan-work.md#assess-workitem-complexity).

- **Low** — For a change confined to one maintained asset, use Low when an established check
  covers its consumers. Regenerating derived files alone adds no design choice.
- **Medium** — Use Medium when a known interface coordinates multiple consumers and each can be
  checked against an established contract.
- **High** — Use High when changing a shared contract requires resolving interacting ownership,
  compatibility, or recovery constraints that affect how correctness can be demonstrated.

## Examples

- **Low** — Rename a fixture label with one known consumer and an exact expected output.
- **Medium** — Rename a field while supporting old and new consumers through a known compatibility
  mechanism. Both call paths need checks.
- **High** — Change a Planning identity contract used by Add and Close when a moved WorkItem can
  still hold its original prefix. Correctness depends on how allocation, retirement, and recovery
  interact.

## Reassessment

- Reassess when the scope, dependencies, or verification approach changes.
- Record WorkItem complexity when it helps decide whether to split work, clarify an assumption,
  or strengthen verification. Leave the field absent while unassessed.
- Estimate duration and risk separately.
