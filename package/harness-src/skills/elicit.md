---
type: Skill
title: Elicit
description: >-
  Clarify missing or changing product requirements, variants and acceptance criteria
  under Analyst authority.
includes:
- fragments/authority
- fragments/evidence
resources:
- source: resources/procedures/handoffs.md
  shared: true
- resources/procedures/elicit.md
- source: resources/procedures/design-example.md
  shared: true
- source: resources/procedures/project-guidance.md
  shared: true
- source: resources/procedures/product-decision-review.md
  shared: true
sources:
- id: product-model
  resource: okf://product.main/architecture/knowledge-model/product-model.md
- id: workflow
  resource: okf://product.main/architecture/coordination/workflow.md
- resource: okf://harness.assets/resources/procedures/handoffs.md
  id: procedures-handoffs
- resource: okf://harness.assets/resources/procedures/elicit.md
  id: procedures-elicit
- resource: okf://harness.assets/resources/procedures/design-example.md
  id: procedures-design-example
- resource: okf://harness.assets/resources/procedures/project-guidance.md
  id: procedure-project-guidance
- resource: okf://harness.assets/resources/procedures/product-decision-review.md
  id: procedure-product-decision-review
---
## Discover the intended outcome

Start from the user request, current Product knowledge, affected consumers and actual uncertainty.
Ask only questions that materially change the target; continue independent work while awaiting
answers. Read code or evidence when feasibility or observed behavior informs the question.

Use {{resource:resources/procedures/project-guidance.md}} as consumer `elicit`. Resolve
`requirements-analysis` before interpreting project vocabulary and near misses, choosing
questions, setting scope or defining acceptance. Resolve `acceptance-evidence` before specifying
what a future reader needs to establish, and `decision-routing` before routing an open question.
Resolve `external-source` before relying on external requirements or evidence.

When an example combines capabilities, identify what each contributes. Consider an alternative that
varies or omits one. If this changes what users can do, establish whether the relationship is
required or just part of the example before framing the choices.

Separate the user's goal from the proposed mechanism when framing options. Include keeping familiar
behavior, omitting the mechanism or deferring it when viable. Explain what the user would lose with
each option. For example, deciding who can start a task leaves open whether the usual submit action
already suffices.

Apply the same concrete example to each consequential option. Check that any guarantee in the
question holds for every option. If the chosen answer conflicts with that guarantee, ask which
outcome the owner intends in the example before treating the choice as settled.

When consolidating substantial requirements, reconciling inherited decisions or making a
consequential change across capabilities, use
{{resource:resources/procedures/product-decision-review.md}} to prioritize choices, group owner
questions and carry answers into requirements and criteria.

Before looking up concepts to review, read the selected Product bundle guidance with
`okf --bundle-id <product-id> bundle context --operation search --format agent`. Follow the
examples for `review-intent` or `review-behavior` when the bundle provides them.

Use `references/procedures/elicit.md` to distinguish actors, triggers, observable outcomes, scope,
variants and criteria. For ingested material classify claims by semantic purpose: extract independent
sub-intents, consumers and Intent principles; route architecture dimensions, options, invariants,
architecture principles and technical design to refine. A source heading does not determine type.

## Write and hand off

Write substantive requirements concepts through native OKF operations with provenance, uncertainty
and explicit relationships. Keep a root Intent focused on purpose and scope; child Intents own
separate durable outcomes. Avoid repeating their full text in the root. Criteria should distinguish
success from a meaningful failure and identify applicable configurations. For an outcome that
several contributions must satisfy together, give the Architect an observable example and a
plausible wrong outcome the criterion should reject.

Preserve draft/review state and distinguish agreed target from implementation evidence. When the
outcome and criteria are settled, identify the technical decision Refine can take up, if needed.
Keep unanswered requirement decisions visible with the work they affect.

The result names each requirements concept you created or changed by path, with its draft or
review state and one line on what changed. Leave the requirement text in the concept. Separate
agreed target from assumption and implementation evidence, name the technical decision Refine can
take up, and list the consumers reconciled and those that need Sync. Report each unanswered
requirement decision as an item the requester acts on, written as a question the owner can answer
as it stands, with the options, what you assumed meanwhile and the work it affects. When you report
once and cannot wait for an answer, proceed on a stated assumption where the answer would not
invalidate the work, and report blocked otherwise. Persist a proposal that awaits owner approval as
a draft concept, or in the assigned Planning working artifact when the bundle cannot mark it
unapproved.
Inspect affected consumers and reconcile local changes within your requirements authority. Use
Sync for wider or cross-owner impact, and coordinate affected dependencies before work resumes.
For an optional design example, consult {{resource:resources/procedures/design-example.md}}. For an
elicitation handoff example, consult {{resource:resources/procedures/handoffs.md}}. Reuse either
reference if already loaded and still current.
