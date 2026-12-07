---
type: Option
title: Guidance-selected bindings
description: >-
  Resolve the model and effort for a fixed role from the assignment target's model
  selection policy.
refinement: Sketched
dimension: /architecture/dimensions/model-selection
invariants:
- /architecture/invariants/fixed-role-instances
- /architecture/invariants/bounded-command-effects
status: draft
---

# Guidance-selected bindings

Centimane composes each fixed role's instructions, authority and skill dependencies into one native
definition per supported host. The package leaves model and effort unset. An owner-selected
model selection policy supplies both values for managed dispatch. One pair can cover a whole host.
Projects can also select by role or use a task-complexity assessment. The model selection policy
owns how that assessment maps to a model tier and which host binding each tier supplies. Its
governing references lead to the project guidance that owns the complexity criteria and examples.
Centimane leaves the classification boundaries to the project. Changing the policy or its applicable classification
guidance can change the next dispatch and leaves the installed package intact.
[Source composition](../../assets/composition.md) ·
[Model selection behavior](../../../capabilities/delivery/proportional-coordination.md#delegation-and-model-selection) ·
[Team and component model selection](../../../capabilities/delivery/criteria/complexity-aware-model-selection.md#team-and-component-model-selection)

## Resolve the target policy

The actor authorized to launch a managed assignment identifies the child's target before selecting
model and effort. This applies to both Orchestrate dispatch and an authorized nested launch. Use the
child's task, role and target policy to resolve its binding. The existing assignment and host
capabilities determine who may delegate and the permitted depth.

The target's enrolled sources supply its applicable project and team policies, even when
coordination starts in another checkout. Each component can enroll the same team bundle and use
its shared defaults where applicable. A component rule can replace the classification criteria,
binding or both within an expressly permitted scope. Consult the governing default to establish
the alternative and its authority.
Catalog order and the launch checkout have no bearing on precedence.
[Project guidance selection](../../coordination/skill-composition.md#select-project-guidance)

Once policy and applicability are resolved, use the linked classification guidance if the policy
uses task complexity. Then use the policy to select the model tier and complete pair on the intended
host. A policy with one applicable pair can make that selection without a classification source.
Keep a complete pair from an authorized policy or scoped owner selection. If applicable rules
conflict, a potentially governing source is unavailable, or the decision has no authorized pair,
leave that dispatch pending and identify the missing input or decision-maker. Other assignments can
continue when their own inputs and authority are established. Adopt can help the owner enroll
existing policy or establish a pair for the host they use.

## Establish the native execution context

The host launch must use the assigned target checkout and the intended native role from the selected
package. Pass the child's selected model and effort explicitly on every managed launch. A launcher
who cannot establish the target, role or complete explicit binding hands off the launch to an
eligible session rooted in the target or leaves the dispatch pending. The receiving session
checks the governing sources and launch inputs before starting dependent work. A handoff conveys
the selected target, expected role and origin, governing rules, assessed complexity and its
basis and model tier when applicable, and the requested binding.
[Assignment handoffs](../../coordination/workflow.md#assignments-and-handoffs)

Observe the actual target, role origin and binding where the host supplies the observation. The
requested pair and the role name alone leave effective settings and origin unestablished. Hold
consequential work on a known mismatch and reconcile any effects before retrying. Where an exact
observation is required, leave the dependent acceptance pending if the setting is unobservable.
Direct native invocation follows the host's own selection rules.
[Model selection](../../dimensions/model-selection.md) ·
[Evidence agreement](../../coordination/evidence.md) ·
[Model selection technical design](../../../technical-design/runtime/guidance-selected-model-selection.md)
