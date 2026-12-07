---
type: Capability
title: Improve guidance at a checkpoint during development
description: >-
  At a user-selected checkpoint in active work, evaluate a potential guidance
  improvement, settle its use and resume the task.
refinement: Sketched
intents:
- /intent/continuous-improvement
- /intent/proportional-delivery
status: draft
---
# Improve guidance at a checkpoint during development

A user can explicitly opt in to a checkpoint for an active development task. The user selects a
boundary between work items or subincrements, or a condition based on a specified observation. For
example, they can select the end of design or a repeated misunderstanding. The task follows ordinary
delivery until the selected boundary or condition is reached. An ordinary development request
proceeds without this checkpoint when the user has not opted in.

At the checkpoint, the workflow retains the intended task outcome, decisions, work completed
and eligible next step. It uses evidence already available for the task to identify a scoped
improvement or report that there is insufficient evidence for one. When testing a candidate is in
scope, the [guidance evaluation capability](guidance-evaluation.md) governs the comparison and
its limits.

A checkpoint may use supplied evidence for an evaluation or lesson while leaving session logs
unopened. It accesses session logs only when the user also explicitly requests to
[mine recorded sessions](session-mining.md). The stated mining scope governs any discovery or
reading of session logs.

The checkpoint records whether it recommends a change, applies a change within the current run,
or refers a change to shared guidance for an accountable decision. A recommendation is
inspectable advice. Authorized application defaults to the current run. Shared prompts, skills
and policy require [applicable decision authority](../coordination/accountable-decisions.md)
and delivery checks.
Opting in to a checkpoint supplies no further authority to change shared guidance.

After disposition, the workflow resumes eligible work toward the same task outcome. It can resume
under current guidance or under the authorized run-local change. The final account shows what the
resumed work actually did, its result and available checks, and any unresolved task outcomes. At the
next requested checkpoint, the workflow checks the intervening work item's actual outcome and cost,
identifies what can be measured, and reports unavailable measurements. Completion of the checkpoint
alone leaves completion of the development task open.
