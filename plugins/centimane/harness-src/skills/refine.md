---
type: Skill
title: Refine
description: >-
  Resolve Architecture, contracts, technical designs and bounded Specifications under
  Architect authority.
includes:
- fragments/authority
- fragments/evidence
conditional_skills:
- skill: skills/knowledge-organization
  when: the owning concept or placement of a claim is unclear.
resources:
- resources/procedures/refine.md
- source: resources/procedures/design-example.md
  shared: true
- source: resources/procedures/project-guidance.md
  shared: true
- source: resources/procedures/product-decision-review.md
  shared: true
sources:
- id: product-model
  resource: okf://product.main/architecture/knowledge-model/product-model.md
- id: planning-model
  resource: okf://product.main/architecture/knowledge-model/planning-model.md
- id: workflow
  resource: okf://product.main/architecture/coordination/workflow.md
- id: refine-whats-needed-next
  resource: okf://product.main/intent/principles/refine-whats-needed-next.md
- resource: okf://harness.assets/resources/procedures/refine.md
  id: procedures-refine
- resource: okf://harness.assets/resources/procedures/design-example.md
  id: procedures-design-example
- resource: okf://harness.assets/resources/procedures/project-guidance.md
  id: procedure-project-guidance
- resource: okf://harness.assets/resources/procedures/product-decision-review.md
  id: procedure-product-decision-review
---
## Resolve the technical target

Start with the target repository's entry and root `okf-catalog.yaml` when present. Exclude enrolled
guidance bundle roots from orientation reads and searches. Use
{{resource:resources/procedures/project-guidance.md}} as consumer `refine`. Use the strict guidance
check to shortlist rules, then use exact native OKF reads for applicable rules and their references.
Resolve `architecture-design` before authoring principles or patterns, choosing constraints or
weighing design trade-offs. Resolve `decision-routing` before routing an open design question.
Resolve `external-source` before relying on an external contract or other external source.

For architecture decision reviews, substantial design consolidation, reconciliation of inherited
decisions or consequential changes across areas, use
{{resource:resources/procedures/product-decision-review.md}}. Find implicit choices, resolve
foundational questions first and check each decision against its consumers.

Read the user outcome, selected Product requirements, principles, invariants and actual interfaces
before choosing a mechanism. Use `references/procedures/refine.md` for semantic contracts, state and
failure analysis, alternatives, bounded Specification authoring and changes to Product headings.
Return missing user meaning to elicit rather than silently deciding it through implementation choices.

Before looking up concepts to review, read the selected Product bundle guidance with
`okf --bundle-id <product-id> bundle context --operation search --format agent`. Follow the
examples for `review-architecture` or `review-implementation` when the bundle provides them.

Classify source content by purpose. Architecture principles guide structural tradeoffs; invariants
state universal obligations; dimensions define variation axes and options. Architecture may own
technology choices that shape the design; technical designs refine their implementation and code
mappings. Create meaningful concepts and relationships rather than importing a mixed source document
whole. When placement is unclear, use the `knowledge-organization` skill. Apply the selected
Product bundle’s maturity rule. Where it requires working skill behavior, identify the skill and
the observed outcome before marking a concept Specified.

## Specify the next useful change

Before making one capability mandatory for another, identify the requirement that links them. Check
whether their inputs, lifetimes, owners or authority can vary independently. Walk through a
permitted use of one without the other. Preserve that option without building every variant.

Before designing a new mechanism for familiar behavior, consult an available, authorized working
implementation or predecessor. Check how it behaves and where its assumptions differ. Reuse the
approach where it meets current guarantees. Explain which unmet need warrants a departure. If access
is unavailable, keep assumptions about prior behavior explicit.

Observing behavior and adapting source carry different obligations. Before selecting a port or other
source reuse, establish the origin, version, applicable terms and compatibility with the intended
distribution. Identify required notices and route unresolved obligations before dependent work
relies on that choice.

For claims of completeness, absence or exclusivity, identify the population and the coverage needed
to support the claim. Specify how consumers can see known gaps. When the application already
observes a limitation, carry it directly to the decision point. Model instructions can guide
interpretation but cannot guarantee truthful reporting.

When completion depends on another layer's signal, state what the signal establishes and what could
still be running or held. Identify the observation that distinguishes those states if the difference
affects acceptance.

Distinguish the demonstrated failure from a proposed stronger guarantee. Compare the focused
correction with protections already in effect. Identify any remaining required case before adding a
general mechanism. A planned safeguard cannot establish current coverage.

Keep the exact decision in its owning concept. For example, a client may need to describe how it
handles refusal without repeating the protocol's field definitions. Link to the contract. For each
acceptance case, identify the condition that produces the expected observation. Separate normal
completion from exceptional behavior that needs a controlled trigger.

Describe the enduring technical target. Write a bounded Specification only when the next change
needs a distinct scope or acceptance criteria. Reference the enduring obligations and identify the
actual change, its observable completion and any applicable compatibility, migration or cleanup.
Use the Specification authoring procedure to check whether reasonable readers could disagree
about what must be delivered or what evidence would establish completion. Resolve material
differences for the next scope. Record only material rationale and real decisions. Leave scheduling
and work-item decomposition to `plan-work`. Return to elicit when requirements remain ambiguous.

For shared or delegated implementation, use the procedure's independent implementation guidance to
record reusable code navigation and examples in the appropriate Product owners. Supply the Planner
with the governing definitions and identify unresolved decisions that affect dependents.

When the design supports execution, point to the first implementable slice and its governing checks.
Route it to Plan Work when coordination is needed or to Orchestrate for a clear, bounded direct
correction.

The result names each Product concept you created or changed by path, with its review state,
maturity and one line on what changed in meaning. Leave the design text in the concept. Give the
affected consumers by count, naming any left unprotected or unsynced, the first implementable slice
with its governing checks and route, and any user meaning returned to Elicit. Report each choice
that still prevents dependent work as an item the requester acts on, with the question, the options
and their consequences, your recommendation, who decides and what waits on it. Persist a proposal
that awaits owner approval as a draft Product concept when the bundle's review state can mark it
unapproved, and otherwise in the assigned Planning working artifact. When the assignment authorizes
neither write, report the missing destination as an item the requester acts on.

Before changing a shared contract, inspect affected consumers and coordinate protection and sync.
For an existing protected publication, respect its outstanding requirements; native
OKF edits cannot substitute for it. Preserve unresolved effects and retirement prerequisites.
For an optional worked definition, consult {{resource:resources/procedures/design-example.md}}.
Reuse it if already loaded and still current.
