---
type: Capability
title: Compare model-generated solutions to one task
description: >-
  Produce competing implementations of an explicitly requested task and judge their
  outputs against the owner's evaluation dimensions.
refinement: Sketched
intents:
- /intent/human-direction
- /intent/proportional-delivery
consumers:
- /intent/consumers/owner
- /intent/consumers/harness-agents
status: draft
---
# Compare model-generated solutions to one task

The owner can ask Centimane to implement a specific task using multiple model and reasoning-effort
combinations, evaluate the resulting solutions against dimensions the owner names, and recommend a
model and reasoning effort for that task. The owner chooses the bindings for this comparison and can
use its findings without changing project model selection.

Each attempt starts from comparable inputs and conditions. A model acting as judge, in an assignment
separate from production, examines the actual outputs and available checks, applies the same
dimensions to each candidate, and explains its judgments using evidence the owner can inspect. The
report identifies the implementations compared, the producing bindings, the judge, the dimensions it
could assess, and any limits that affect the comparison.

The report shows competing strengths and gaps and recommends model and effort combinations based on
the task, the requested dimensions, and the evidence. When the recommendation depends on the owner's
priorities, the report explains which combination suits each supported priority. It identifies
insufficient evidence when a recommendation remains inconclusive. Qualitative judgments are
sufficient when they explain the result. A numeric score is optional.

The report may also recommend a specific implementation. The owner decides whether to adopt one
through the applicable delivery process.

The separate [calibration capability](model-calibration.md) addresses model and effort suitability
for a project's model selection policy and the task complexity criteria when that policy
uses them.
