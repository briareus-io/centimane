---
type: Capability
title: Calibrate model selection on development work
description: >-
  Compare model and effort on representative assignments to determine which combinations
  suit the work under review.
refinement: Sketched
intents:
- /intent/continuous-improvement
- /intent/proportional-delivery
consumers:
- /intent/consumers/owner
- /intent/consumers/harness-agents
status: draft
sources:
- resource: okf://product.main/architecture/dimensions/model-selection.md
  id: model-selection
---
# Calibrate model selection on development work

The owner can explicitly request calibration to find which model and reasoning-effort combinations
suit the work under review and whether the project's complexity criteria, when applicable, fit that
work. Calibration can inform model selection and complexity criteria for Centimane's own development
or for projects that use Centimane.

The owner can nominate tasks. The harness can also propose representative tasks from completed or
anticipated project work. Before trials begin, the owner can inspect and adjust the proposed set.
The proposal shows how each task represents the work covered by the selected policy and which
outcomes the trials assess. The owner can share observations or hypotheses about prior work to guide
case selection and interpretation. The comparison identifies the work and project context its
findings can inform.

For each assignment in the comparison, eligible bindings of the selected role are tried under
comparable conditions. For a comparison that varies model and effort only, the attempts use the same
packaged role and instructions. Each result shows quality against the task's required outcomes,
elapsed time to the evaluated outcome, and cost where the evidence supports it. Missing
measurements, failed runs and differences that affect comparability remain visible. The owner can
see which options met the quality requirements and what trade-offs the qualifying options offer in
quality, time, or cost.

The comparison can challenge the initial task classification. It considers comparable cases and
signals the coordinator could know before dispatch. The report distinguishes what the evidence
supports about task classification from what it supports about the binding. It identifies
inconclusive findings when the available evidence leaves either question open.

An owner investigating a missed complexity signal can compare ordinary routing with a request that
explicitly asks for independent advice. The comparison shows which features of the task were
available before dispatch, which the coordinator acted on, what the Advisor contributed, and which
decision or outcome changed. This can inform when to seek advice or adjust coordination, and when a
different model or effort would help. See [proportional
coordination](../delivery/proportional-coordination.md#delegation-and-model-selection) and
[independent advice](../coordination/variants/independent-advice.md).

The report shows the exact project change proposed by each actionable recommendation, its effects,
and the trade-offs. It identifies which affected work the evidence covers and where more evidence
could change the recommendation. The owner can direct application of a selected change independently
or keep the findings for later. That choice authorizes only the selected changes. The project report
distinguishes proposed changes from applications and identifies what took effect. Ordinary dispatch
uses the target project's applicable model selection policy. Applying a selected change updates the
owning policy for a model selection change or the separate criteria for a classification change. The
owner can observe a subsequent dispatch use the revised choice with the same installed package.

The [model selection criterion](../delivery/criteria/complexity-aware-model-selection.md)
illustrates the signals and outcomes a calibration can assess when investigating task
classification.

For a decision about competing solutions to a particular task, use the
[one-off task comparison](compare-task-solutions.md).
