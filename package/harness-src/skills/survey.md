---
type: Skill
title: Survey
description: >-
  Answer Product/Planning questions and scoped semantic audits, including the skills
  agents use, from knowledge and evidence; read-only.
includes:
- fragments/authority
- fragments/evidence
conditional_skills:
- skill: skills/knowledge-organization
  when: the question or audit requires comparing concept boundaries.
resources:
- resources/procedures/semantic-audit.md
- source: resources/procedures/handoffs.md
  shared: true
- source: resources/procedures/project-guidance.md
  shared: true
sources:
- id: product-model
  resource: okf://product.main/architecture/knowledge-model/product-model.md
- id: planning-model
  resource: okf://product.main/architecture/knowledge-model/planning-model.md
- resource: okf://harness.assets/resources/procedures/semantic-audit.md
  id: semantic-audit
- resource: okf://product.main/architecture/coordination/workflow.md
  id: workflow
- resource: okf://harness.assets/resources/procedures/handoffs.md
  id: procedures-handoffs
- resource: okf://harness.assets/resources/procedures/project-guidance.md
  id: procedure-project-guidance
---
Choose the route from the question. Select only the relevant registered bundles and snapshots.
Select Planning explicitly, for example with `--bundle-id planning.main` in a starter catalog.
Use `knowledge-organization` when the question requires comparing concept boundaries.

When a consultation applies, use {{resource:resources/procedures/project-guidance.md}} as consumer
`survey`. Resolve `external-source` before relying on an external source.

## Answer a lookup

For a known concept ID, start with `okf --bundle-id <bundle-id> show <concept-id>`. Use native
`show` for concept reads. For a known heading, pass the full JSON path from the document title,
as in `--section '["Title","Heading"]'`. Open the full concept when surrounding qualifications
affect the answer. If the passage answers the question, cite it and stop. Open the audit procedure
and consult `investigation` only for a semantic audit.

## Find concepts or enumerate a population

Load the selected bundle's native search context and use targeted structured queries. For a Product
layer review, use the bundle's preset for that layer. Inspect its predicates in `bundle context
--operation search --settings-detail compact --json`. Explicit filters replace matching predicate
categories and preserve the others. For a saved query, inspect its start, hops and bundle scope.
Use expanded search, direct relationships or a bounded graph when attribution matters.

For an exhaustive answer, use `--full-scan --json`. Check the examined scope and unavailable
bundles, matching completeness and operation trailer. Check delivered coverage in `query-summary`
or `saved-query-summary`. On a paged search, follow `has_more` and pass `next_offset` as `--offset`
with the same scope, snapshot, filters, sort and limit until all requested rows arrive. Check facets
separately for counts and expansion separately for relationships. Limit absence and coverage claims
to the scope with complete relevant results. Trace descendants only when the question calls for
them. Read Planning IDs and state from the records, and identify waves by current parent and wave
number.

## Assess readiness

Name the proposed action and applicable configurations. Read the governing definitions,
prerequisites and evidence. Identify the observable completion check and which observations each
configuration needs or can share. Assess actual blockers and ambiguities that could change what is
built or what counts as completion. Report what can proceed, what needs a decision or check first,
and who can resolve it when known.

## Audit selected claims

When asked whether claims agree within or across Product, Planning or skill instructions, read
`references/procedures/semantic-audit.md`. Resolve `investigation` before choosing audit scope,
editions, contracts or saved queries and when explaining coverage.

## Answer and hand off

Your headline is the answer. Cite the exact bundle and concept or file and heading, with the
revision or package when it affects the answer. Distinguish agreed intent, recorded implementation
status and observations. The result carries the following, by route.

- Lookup: the citation and the kind of claim it supports.
- Population: the count, the examined scope and snapshot, whether the scan and paging were
  complete, any unavailable bundle, and the query.
- Readiness: what can proceed, what needs a decision or check first, and who can resolve it.
- Audit: as the audit procedure's report section states.

Always state coverage limits and the scope of any absence claim. Give the query and scope as the
method. Keep the work read-only. Route deeper code investigation to Explore,
requirements to Elicit, architecture to Refine, execution changes to Plan Work and broad
reconciliation to Sync. For an optional example, consult
{{resource:resources/procedures/handoffs.md}}. Reuse it while current.
