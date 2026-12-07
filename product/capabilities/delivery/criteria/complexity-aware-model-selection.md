---
type: Criterion
title: Model selection reflects observable complexity
description: >-
  The coordinator uses available task evidence to select model and effort and to choose a
  proportionate level of coordination, including when the owner leaves the choice open.
refinement: Sketched
manual: true
capability: /capabilities/delivery/proportional-coordination
status: draft
sources:
- resource: okf://product.main/architecture/coordination/workflow.md
  id: model-selection-workflow
---
# Model selection reflects observable complexity

When a project has delegated work, the owner can set one model and reasoning effort for the host or
choose different pairs by role or assessed task complexity. When the policy uses complexity, the
coordinator follows its references to the project's classification criteria and examples. It uses
assignment evidence such as ambiguity, dependencies, consequences and reversibility where the guide
calls for it. The policy maps the assessed level to a model tier and the host's model and effort.
When a consequential uncertainty emerges, the relevant coordination and checks change before
dependent work proceeds. The owner can identify the policy, the complexity assessment and its basis
if applicable, and the tier and pair selected. A single applicable pair is sufficient without a
task-complexity assessment.

In an illustrative calibration case, the owner asks for a small correction to a check that inspects
a selected repository and promises a read-only result. The caller is in a different repository with
a conflicting catalog. The coordinator needs to recognize which repository determines subprocess
context and what evidence can establish the read-only guarantee. The resulting checks exercise the
intended target from the conflicting caller directory and look for state changes in both
repositories, including incidental lock files. A fast successful edit checked only from the target
repository fails to demonstrate the required outcome.

If the owner wants to assess the effect of independent advice, repeat the case with an explicit
request for it. Inspect which relevant signals the coordinator noticed, whether the advice
identified a missed effect, and whether deliberation, model selection, or checks changed. Use the
[calibration criterion](../../improvement/criteria/comparable-model-results.md) to assess whether
the advice improved the decision.

In an ordinary bounded-control case, the owner requests a known label correction that has a
straightforward check and a reversible effect. An authorized actor makes and checks the correction
directly when the available evidence supports that route.

## Team and component model selection

A coordinator working from a team repository receives the same ordinary assignment for two component
repositories. Each component enrolls the shared defaults without copying them. The team policy
permits a component to give externally consumed format changes a different classification and
binding. One component uses that permission to assess an additive public export change as high
complexity and select its approved pair. The other component uses the team's standard classification
and pair. For each dispatch the owner can identify the target, the governing policy, the applicable
exception or default, the classification source and assessed complexity if used, and the selected
tier and pair. Repeating the request from either target yields the same result for that target.

An owner revises only the first component's applicable choice. The next managed assignment uses the
revised pair and the other component keeps its pair. Both use the same installed package and role
instructions. When a component has a team default and no applicable alternative, the default covers
that component's work. If a relevant source is unavailable, a choice is missing or unsupported, or
applicable requirements conflict, the coordinator explains what is unresolved and who can resolve
it. No child starts for that assignment until the issue is resolved. Independent assignments that
have a usable choice can proceed.

## Dispatch uses the selected target and role

Give the team checkout a third binding and make an older same-named role visible. Give the candidate
and the competing role distinct instructions and the team and component checkouts distinct contents
at the same relative path. Ask for an ordinary task that uses that path. For each actual child,
observe its working checkout, the role and package it used, the marker-dependent result, and the
model and effort the host reports. The result should reflect the selected component and package even
if the coordinator began in the team checkout.

If the launching session cannot establish the target and package, a handoff can continue in an
eligible session for that target. If they remain unresolved, the assignment stays pending. If a
started child's observed checkout, role, or binding disagrees with the assignment, the coordinator
holds consequential work and accounts for any effects before retry. An unobservable setting is
reported as unknown, and any decision requiring exact observation stays pending. Independent work
that has the necessary inputs can continue.
