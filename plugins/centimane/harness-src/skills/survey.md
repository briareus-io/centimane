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
Resolve the user's question and select the actual bundle scope. A Product or Planning question
selects those bundles; a semantic audit may also include the skills agents use. Product is
the starter catalog default. Select Planning explicitly for Planning queries, for example with
`--bundle-id planning.main` in a starter. Load native context, then use targeted structured queries
and complete relevant source reads. Distinguish the agreed target, implementation status, evidence
and unknown facts. A missing result in a partial scan cannot establish absence.

Use {{resource:resources/procedures/project-guidance.md}} as consumer `survey`. Resolve
`investigation` before selecting audit scope, editions, contracts or saved queries and when
explaining audit coverage. Resolve `external-source` before relying on an external source.

When assessing readiness, name the proposed action and scope, including applicable configurations.
Read the linked definitions and identify the observable completion check. Where scope spans
configurations, check whether the definitions say which observations each needs and which can be
shared. Surface any consequential ambiguity. Say which work can proceed, which dependent work needs
a decision or check first, and who can resolve it when known. As in Specification refinement,
identify decisions that could change what is built or what counts as completion.

Before listing Product concepts for review, read the selected bundle guidance with
`okf --bundle-id <product-id> bundle context --operation search --format agent`. Use its preset
for the requested layer. Use the facet form when the answer needs counts as well as rows.

Inspect a search preset's predicates with `--settings-detail compact --json` in place of
`--format agent` before using the result. Explicit filters replace the matching predicate
category and preserve the other categories. A saved query defined in `settings.saved_queries`
traverses configured relationships. Inspect its start, hops and bundle scope. For attribution
use expanded search, direct relationships or a bounded graph.
Read concepts with `okf show`, not `cat` or `head` on bundle files. For a known heading path, pass
the JSON array from the document title down, as in `--section '["Title","Heading"]'`; a bare
heading is rejected. Read the full concept when the decision needs it.
Trace descendants when the question requires them. Read Planning IDs and state from the records.
Identify waves by current parent and wave number. Assess blockers from evidence about actual
conditions and prerequisites. Report the examined scope and incomplete coverage rather than
broadening a query silently.

For a semantic audit, follow `references/procedures/semantic-audit.md` and compare selected claims
by meaning, owner, applicability, status and evidence.
Use the `knowledge-organization` skill when the question or audit requires comparing concept
boundaries. Report conflicts, gaps and justified non-impact without silently resolving Product
decisions. Ask explore for deeper
code investigation when necessary.

Answer with source lineage and material limitations. Route requirements to elicit, architecture to
refine, execution changes to `plan-work` and broad reconciliation to sync. Keep the inspection
read-only and report its evidence limits. For optional return examples, consult
{{resource:resources/procedures/handoffs.md}}. Reuse it if already loaded and still current.
