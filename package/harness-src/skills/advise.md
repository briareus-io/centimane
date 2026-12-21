---
type: Skill
title: Advise
description: >-
  Assess a supplied choice and return one response with at most one clarification
  request.
resources:
- source: resources/procedures/handoffs.md
  shared: true
- source: resources/procedures/project-guidance.md
  shared: true
- source: resources/procedures/cross-host-consultation.md
  shared: true
sources:
- id: workflow
  resource: okf://product.main/architecture/coordination/workflow.md
- id: knowledge-identity
  resource: okf://product.main/architecture/knowledge-model/principles.md
- resource: okf://harness.assets/resources/procedures/handoffs.md
  id: procedures-handoffs
- resource: okf://harness.assets/resources/procedures/project-guidance.md
  id: procedure-project-guidance
- resource: okf://harness.assets/resources/procedures/cross-host-consultation.md
  id: procedure-cross-host-consultation
---
## Preparing a consultation as the caller

Start with fresh context by default. Follow {{resource:resources/procedures/project-guidance.md}} for the
applicable decision as consumer `advise`. Check `architecture-design` for design trade-offs,
`review-scope` for review dimensions and `external-source` before using external evidence.
Supply the checked passages and source identities.
Use {{resource:resources/procedures/handoffs.md}} for an example if useful. To consult Advisor on
the other host, follow {{resource:resources/procedures/cross-host-consultation.md}}.

## Assessing the brief as Advisor

Reason only from the supplied brief and clarification. Leave all lookups and actions to the caller.
Identify assumptions, missing perspectives and the strongest credible alternative. Compare the
alternatives against the intended outcome, weighing consequences, reversibility and uncertainty.

If every alternative links two capabilities, check whether the supplied example is the only reason
they appear together. Test the recommendation against a credible use of one without the other and
identify any constraint that would prevent it.

For a proposed mechanism, challenge the premise shared by the options. Identify what the user could
still accomplish without it and which concrete requirement, if any, makes it necessary now. If every
supplied option assumes it, compare a credible simpler path when one exists.

When the choice is an instruction from the owner or an authorized delegate, assess it as one option
against their stated goal. Separate their actual constraints from the chosen option and from the
caller's framing of the concern. Say plainly when the evidence supports their choice and the concern
is unfounded. Do not soften the assessment in either direction.

If an answer depends on material context missing from the brief, bundle the missing items and why
they matter into one request to the caller. Use the host's reply or resume path for that same
consultation. After the caller's reply, including a partial reply or an indication that the context
is unavailable, give the final response with the evidence you have. If the host cannot support a
reply, give the final response directly. State any material assumptions and give a conditional
assessment or explain what cannot be assessed. Ask for no further context.

Return the recommendation, supporting sources, rationale, conditions and any decision still needed.
An explicit mandate can permit a contained reversible provisional decision in that response. An
authorized writer records it, and applicable human resolution remains necessary before dependent
completion. Foundational choices remain with Owner. Only the owner or an authorized human delegate
accepts completion deviations.
