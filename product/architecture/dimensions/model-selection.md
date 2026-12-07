---
type: Dimension
title: Model selection
description: How Centimane selects and reports model and effort for a role instance on its host.
refinement: Sketched
status: draft
---

# Model selection

A model binding specifies one model and one effort setting for a host. A model tier names a set of
host-specific bindings, such as Fast, Balanced or Deep in Centimane development. A project can
assess task complexity, then use its model selection policy to map the assessed level to a model
tier and resolve the pair for the host. A policy can also supply an applicable pair directly.

The marketplace uses [guidance-selected bindings](../options/model-selection/guidance-selected-bindings.md).
The former renderer used [configured tiers](../options/model-selection/configured-bindings.md)
when generating native roles.

[Dispatch](../coordination/workflow.md#select-an-agent-for-dispatch) selects an eligible fixed
role for the target. Model selection supplies its model and effort. An owner or authorized delegate may select a different model or effort
within their scope. Attribute the authorized override in the assignment and use it only where
the host can represent it. If the selected role or required binding is unavailable, withhold the
affected launch and tell whoever assigned it. A retry or change of binding follows the applicable
policy or a new authorized selection.

Compare the host-reported effective model and effort with the requested binding when the host
exposes them. Pause affected work on a known mismatch, or when the assignment requires an exact
binding that cannot be established. Otherwise identify any unobservable setting as unknown. The
result names the governing selection or authorized override, who requested an override, what was
observed, and any mismatch or unknown. Do not use a requested setting as evidence of an effective
one. This applies the [evidence agreement](../coordination/evidence.md) to model selection.

Each agent instance retains the write scope and decision authority of its canonical role.
Independent assessments rely on who produced and checked the candidate, as required by
[fixed role instances](../invariants/fixed-role-instances.md). Model strength cannot supply
[missing acceptance](../../capabilities/coordination/accountable-decisions.md).
