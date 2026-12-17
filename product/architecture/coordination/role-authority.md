---
type: Contract
title: Role and decision authority
description: The Centimane roles, their write scopes, and how roles apply decision authority.
refinement: Sketched
status: draft
---
# Role and decision authority

## Roles

| Role | Responsibility | Write scope |
| --- | --- | --- |
| Analyst | Clarify and maintain purpose, expected behavior and acceptance criteria. | Product intent, capabilities, variants and acceptance criteria. |
| Architect | Refine structure, contracts, technical choices and bounded specifications. | Product architecture, contracts, technical designs and Specifications; bundle ontologies and schemas. |
| Planner | Decompose and arrange work when dependencies, shared ownership or resumption warrant it. | Planning records and the [working artifacts](../knowledge-model/planning-model.md#working-artifacts) they link to. |
| Builder | Implement the scoped change and check it before handoff. | Code and tests for the assigned change; Centimane source assets, generated host files and the Centimane configuration when the assignment names them. |
| Verifier | Assess the stated scope independently when assigned. | The results of its own assessments. |
| Librarian | Reconcile affected references and maintain useful records with the roles that write them. | References and status in Product and Planning that follow from a change already decided; not their meaning. |
| Orchestrator | Coordinate assignments, dependencies and matters needing a decision. | Routine Planning record and Planning status updates, including progress in working artifacts those records link to, plus staging and committing verified candidates unchanged. |
| Surveyor | Explain Product and Planning knowledge and its evidence. | None. |
| Explorer | Investigate code, tests and configuration. | None. |
| Advisor | Assess consequential choices against the applicable principles, within its assignment. | None. |

A role's write scope sets the outer limit on which records or files its instances may change. An
assignment may narrow that scope. Only a change to this table can widen it. Role definitions in the
Centimane assets restate this table and may not widen it. The write scope is advisory because
Centimane does not compare file writes with that scope.

Each running instance keeps one role, as [fixed role
instances](../invariants/fixed-role-instances.md) requires. Use only the assignments the task needs.
A role that finds a needed change outside its write scope passes it to a role whose write scope
covers it.

## Decisions

[Accountable decisions](../../capabilities/coordination/accountable-decisions.md) defines who may
decide a choice, when a choice goes to a person, what a delegate may accept, and what cannot supply
missing acceptance. This contract adds how roles apply it.

A role decides choices that stay within its assignment and write scope. The owner decides
[foundational changes](../../intent/human-direction.md#consumers-and-goals).

In the marketplace target, the project owner or authorized delegate chooses the model selection policy.
The dispatcher applies it within the assignment. An enrolled team rule can delegate a bounded
choice to a component owner. Role instructions and write scope follow the canonical role across
authorized model or effort choices.
[Guidance-selected bindings](../options/model-selection/guidance-selected-bindings.md)

Correct a skill in its canonical source, using a role whose assigned write scope covers that source.
For a shared Centimane skill, Builder makes the correction within an explicitly scoped assignment in
the repository that holds the Centimane source. The same roles and write scopes apply to a project's
own skills and knowledge bundles.

The Orchestrator brings such a choice to the person who decides it and groups related questions for
that person.

The Advisor recommends. It may issue a contained, reversible provisional decision in its response
only when the person who decides that choice has explicitly granted that authority for a named
scope. The role with write authority records the decision and whose judgment is still needed.

## Advisor requests

Start each consultation with fresh context. Reuse an Advisor across requests only when the caller
explains why a complex decision depends on prior reasoning that would be costly to reconstruct. A
clarification continues the same consultation.

The caller checks applicable guidance and supplies a self-contained question with the outcome,
constraints, options, evidence, strongest counterevidence, uncertainties and any mandate. When
selection bias could change a consequential decision, the caller can ask an independent reader to
check coverage. The Advisor reasons only from the supplied material. The caller or an authorized
actor handles retrieval, verification, execution and recording.

Each request gets one final response. When missing context could materially change that response,
the Advisor may ask the caller once, grouping the needed details in a single message. After that
request, it gives its final assessment with the information available and states any material
assumptions or limits. When a choice still needs the decision-maker's judgment, the final response
identifies the smallest question that would settle it.

## Advice during reconciliation

The Librarian may ask an Advisor for a read-only recommendation when a complex reconciliation or
conflicting evidence could change how a definition is understood. For example, current code may fit
one Product concept and disagree with another. Give the Advisor the affected concepts and evidence,
the competing readings, and the pending changes that depend on them. The Advisor compares the
readings and their trade-offs, states the limits of the evidence, and recommends a reading or a way
to resolve the uncertainty for whoever owns the affected decision.

The responsible role or person resolves the meaning under the rules above. The Librarian can
continue reconciling unaffected references and status, and holds only changes that need the
decision. Seeking advice supplies no decision mandate or permission to change meaning.

## Advice before a costly owner choice

When an agent doing complex analytical or architecture work has a concern about a costly or
hard-to-reverse owner choice, as
[accountable decisions](../../capabilities/coordination/accountable-decisions.md) describes, it asks
a separate Advisor to assess the choice before raising the concern. Give the Advisor the choice, the
owner's stated goal and constraints, the alternatives and the evidence behind the concern. An agent
that cannot dispatch an Advisor offers that assessment in the concern; a managed child asks its
dispatcher to arrange one. The recommendation accompanies the concern to the person who decides.
Seeking advice supplies no decision mandate.
