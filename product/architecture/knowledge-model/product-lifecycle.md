---
type: Contract
title: Product refinement and implementation lifecycle
description: Definition maturity, implementation state and retirement.
refinement: Sketched
depends_on:
- /architecture/knowledge-model/product-model
status: draft
---
# Product refinement and implementation lifecycle

## Status applicability

`implementation` applies to concepts with a realization and describes how much of the declared
target has been delivered. The document's own review status and verification record describe the
document, not the definition's maturity or its realization. The [Product model](product-model.md)
defines the concept types.

## Refinement status

| Status | Meaning |
| --- | --- |
| Idea | A candidate outside the agreed scope. |
| Anticipated | Intended scope with detail deferred. |
| Sketched | A definition outlined enough to guide work, with known decisions still open. |
| Specified | A clear definition at its layer: the decisions that could change what gets built or how its result is judged are resolved. |

A project may set a stricter rule for Specified in its bundle guidance. Moving an Idea into the
agreed scope is a scope decision under [role and decision
authority](../coordination/role-authority.md#decisions). The role responsible for the definition
assesses the other states. Choose the maturity supported by the current scope and
evidence.

For changes where interruption or recovery could affect users, settle the observable failure
outcome before detailing dependent implementation. For each material failure, agree what may stop,
what must survive, when retry is safe, and what the user sees if the effect is unknown. Record
the outcome where its behavior is defined. If an expensive guarantee depends on an unproven
mechanism, exercise its hardest boundary through a small representative slice before expanding
dependent work. Use the observation to assess feasibility or return the guarantee to its
[decision-maker](../coordination/role-authority.md#decisions).

## Implementation status

For concepts with a realization, assess the declared scope as it actually is. Unstarted work is
`Not started`, or `Planned` once the work has been agreed and scoped. Use `In progress` for work
underway or a scope with known outstanding gaps, including an accepted deviation. Use `Implemented`
when the declared scope is present and evidence meeting the [assurance
agreement](product-assurance.md) establishes the behavior it declares.

A scope made of members — a parent Capability or Component, or an Edition — is Implemented only when
each required member is Implemented and the members have been observed working together. Its state
follows from those facts and is not recorded independently.

## Deprecation and removal conditions

Mark a retained definition as deprecated once the decision to retire it has been made, and record
its reason, remaining support, replacement and removal conditions. Keep the old behavior and its
guarantees in the supported scope while those conditions are open. Reconcile any change to support
commitments under the [decision authority](../coordination/role-authority.md#decisions).

When retirement entails a runtime change, establish the selected release or installation and the
consumers and configurations it still supports. Assess applicable future invocations, pending or
retained data, and supported restart and restore paths. Verify migration against the guarantees that
remain applicable. Preserve the affected behavior while a required path still relies on it or
evidence for that path is unavailable. A completed replacement or migration slice can finish while
removal remains pending.

Verify the removal through the applicable release and operating paths before treating it as delivered.
Keep guarantees needed by the surviving behavior. Before removing the written definition, reconcile
live consumers and retain the evidence and history on which current decisions rely. Record cleanup
follows the [retention agreement](retention.md#removal-and-recovery).
