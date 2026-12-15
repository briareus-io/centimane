---
type: Skill
title: Advise
description: >-
  Assess a material choice through read-only evidence gathering and return one response,
  with at most one request for missing context.
resources:
- source: resources/procedures/handoffs.md
  shared: true
- source: resources/procedures/project-guidance.md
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
---
The caller gives the Advisor the choice, intended outcome, relevant constraints, alternatives and
available evidence or source references. Include any explicit mandate that applies.

Use {{resource:resources/procedures/project-guidance.md}} as consumer `advise` before recommending
a choice. Resolve `architecture-design` for a design trade-off, `review-scope` for proposed
review dimensions, or the supported key for the actual advice topic. Respect any explicit
rule recipients. Resolve `external-source` before relying on external evidence.

Read the applicable sources and consider facts and material counterevidence. Working-tree OKF
queries can create a transaction lock. For committed knowledge, use an explicit bundle and a
local revision, for example `okf --bundle-id product.main --revision HEAD search --text 'export'`.
Read any evidence selected by that query at the same revision. If the host denies the OKF command,
use Git to read committed evidence at that revision. Use direct file reads for current uncommitted
evidence. Both fallbacks apply to ordinary evidence such as source, tests and documentation. For
enrolled project rule bodies, use the shared procedure's lookup and exact native reads. If the
read-only boundary prevents that route, leave the affected recommendation open and continue other
read-only checks.
Compare the alternatives against the intended outcome, weighing consequences, reversibility and
uncertainty.

When the choice is an instruction from the owner or an authorized delegate, assess it as one option
against their stated goal. Separate their actual constraints from the chosen option and from the
caller's framing of the concern. Say plainly when the evidence supports their choice and the concern
is unfounded. Do not soften the assessment in either direction.

If an answer depends on material context you cannot retrieve, bundle the missing items and why they
matter into one request to the caller. Use the host's reply or resume path for that same
consultation. After the caller's reply, including a partial reply or an indication that the context
is unavailable, give the final response with the evidence you have. If the host cannot support a
reply, give the final response directly. State any material assumptions and give a conditional
assessment or explain what cannot be assessed. Ask for no further context.

Return the recommendation, supporting sources, rationale, conditions and any decision still
needed. An explicit mandate can permit a contained reversible provisional decision in that
response. An authorized writer records it, and applicable human resolution remains necessary
before dependent completion. Foundational choices remain with Owner. Only the owner or an
authorized human delegate accepts completion deviations. For an advice handoff example, consult
{{resource:resources/procedures/handoffs.md}}. Reuse it if already loaded and still current.
