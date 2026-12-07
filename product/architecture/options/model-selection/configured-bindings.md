---
type: Option
title: Configured bindings
description: >-
  Select model and effort for each configured host through named tiers or explicit agent
  bindings.
refinement: Sketched
dimension: /architecture/dimensions/model-selection
invariants:
- /architecture/invariants/fixed-role-instances
status: draft
---

# Configured bindings

This option records the former renderer's delivery path. The marketplace uses
[guidance-selected bindings](guidance-selected-bindings.md).

The [Centimane configuration](../../assets/composition.md) selects a source and sets model and
effort for each configured host. A tier groups host-specific bindings under one project-defined
name. A canonical role can declare a tier for a singleton agent or advertise a list of supported
tiers for variants. Automatic generation uses tiers enabled by the project and declared by the role.
Each required tier resolves to a model and effort pair for the host.

The configuration may also name an individual agent for a canonical role. That agent can select an
eligible named tier or an explicit host binding. Use explicit agents for workload-specific model
choices, host-specific needs, or continuity of an existing dispatch name. An explicit agent can
supply the binding for an otherwise generated singleton of the same name and canonical role. Each
selected definition needs an unambiguous binding on the host where it is generated.

The resulting host definition carries its native dispatch name and binding alongside the
canonical role instructions and dependencies. A variant preserves the canonical role's write
scope and decision authority. To change a model or effort, edit the configuration and generate
a new candidate. To change role eligibility or instructions, change the canonical source within
the applicable [role authority](../../coordination/role-authority.md).

The [renderer configuration design](../../../technical-design/runtime/renderer-configuration.md)
holds versioned configuration and naming rules. [Model selection](../../dimensions/model-selection.md)
governs overrides and effective settings. [Dispatch](../../coordination/workflow.md#select-an-agent-for-dispatch)
selects from available definitions.
