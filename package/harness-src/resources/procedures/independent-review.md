---
type: Guidance
title: Independent multidimensional review
description: >-
  Select and coordinate proportionate independent perspectives and synthesize their
  findings.
sources:
- resource: okf://product.main/capabilities/coordination/independent-assessments.md
  id: independent-assessments
---
# Independent multidimensional review

Use this procedure for an independent review of a candidate or question, including a single selected
perspective or several perspectives when multiple dimensions could materially change the conclusion.
Scale the number and depth of assessments to the decision, consequences, uncertainty and cost; a
simple change may need only its existing checks. This procedure adds no mandatory review trigger and
does not replace required independent verification or applicable human decisions.

## Select perspectives

Identify the exact candidate or question, its layer, the decision to be made and the decision-maker.
Cover requested dimensions; otherwise select the perspectives likely to change that decision. Use
appropriate dimensions for the actual work, not a fixed checklist:

- Intent: purpose, outcomes, users and boundaries.
- Capabilities: behavior, variants and acceptance criteria.
- Architecture: structure, simplicity, tradeoffs and performance.
- Technical design or specification: contracts, feasibility, compatibility and failure behavior.
- Planning: dependencies, sequencing, ownership and readiness.
- Implementation: correctness, security, quality and relevant operational behavior.
- Integration or acceptance: interactions, end-to-end outcomes and evidence against acceptance criteria.

Choose eligible roles from their actual authority and the assessment requested. One eligible
reviewer may cover related dimensions when separate first judgments are not requested; use distinct
reviewers where requested or warranted by the decision. For example, an architecture review might
assign separate Advisors to simplicity and performance and a Surveyor to alignment with original
intent. An implementation review might assign distinct Verifiers to security and quality. Check
independence from the work under review for each chosen reviewer. Assign a Verifier when the
assessment requires one.

## Dispatch and synthesize

Give each assessor the same identified baseline: exact candidate or question, applicable complete
sources, constraints, relevant evidence and decision context. State their dimensions, scope, method,
expected evidence, binding and independence requirement. Select distinct eligible assessors who are
independent of the candidate's producer and of the proposer of any option under review. Share other
findings with each assessor only after they submit their first findings. Launch a fresh assessor for
each candidate, and reuse one only to re-check corrections to the same candidate. Leave the
producer's narrative and earlier reviews out of the baseline, and route producer questions through
the coordinator until first findings are submitted. If an eligible assessor or necessary evidence is
unavailable, report the missing perspective and its consequence.

For a changed extension or workflow consultation, give the reviewer the upstream capability and
criteria with the candidate. Ask which plausible wrong result would still pass the candidate's
checks. In the synthesis, bound claims to the evidence collected, distinguishing the maintainer's
authoring path, native lookup and the observed workflow action in the exercised configuration.

When assessing delivery or an end-to-end claim, start from the original requested outcomes and
applicable acceptance. An agreed example establishes its own observed scope. Check each material
transition and final outcome against attributable evidence. Distinguish a system action, a human
decision, a manual intervention and the resulting effect. If a manual action supplied a missing
transition, record the outcome it established and hold any dependent claim about autonomous
execution. Identify the original outcomes that remain unresolved.

After receiving first findings, combine duplicates while retaining consequential individual
findings, and prioritize findings by consequence. Attribute each dimension and finding, identify
evidence, assumptions, disagreements, limitations and any independence constraint. Explain what the
observations support, what remains unresolved, what would settle disagreements and the next action.
Give the decision-maker one synthesis; keep review, acceptance and publication decisions distinct.
Return corrections to the authorized owner.

When the candidate or relevant input changes, identify which findings and observations remain
applicable and repeat the affected review with eligible independent assessors. Preserve prior
evidence and state what the renewed assessment covers.

## Reusable dispatch prompt

Adapt this prompt to each actual assignment; replace placeholders with real values and omit anything
not applicable:

> Assess [exact candidate or question] for [decision and decision-maker], focusing on [dimensions]
> within [scope]. Use [same baseline, complete sources, constraints and evidence] and [method or
> checks]. You are [actual role and binding]. Identify the candidate's producer and any option's
> proposer as applicable, and explain your independence. Form your first findings independently
> before seeing other assessments. Return attributable findings with evidence, assumptions,
> uncertainty, impact, and any unassessed scope or limitation.
> Do not implement fixes or make decisions outside your authority.
