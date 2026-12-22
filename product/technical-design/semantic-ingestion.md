---
type: TechnicalDesign
title: Semantic ingestion through OKF
description: Classify source material by meaning and edit the selected Product bundle.
refinement: Sketched
realizes:
- /architecture/knowledge-model/product-model
- /architecture/coordination/skill-composition
status: draft
---
# Semantic ingestion through OKF

The [existing-product ingestion capability](../capabilities/knowledge/bring-existing-product-into-knowledge.md)
defines the scope and observable outcomes. Ingest uses the selected Product bundle's guidance,
native OKF source inspection, and Knowledge Organization for classifying and grouping claims.
Analyst and Architect materialize receiving concepts in their write scopes. Their governing
definitions remain the [Product model](../architecture/knowledge-model/product-model.md#semantic-layout)
and [Product lifecycle](../architecture/knowledge-model/product-lifecycle.md).

The canonical workflow is `package/harness-src/skills/ingest.md`. The following mapping connects
the capability's paths with the assets and checks that implement them.

## Source acquisition and receiving scope

For a directory source, use `okf source-scan "$source_root" --json` and bounded exact reads of the
source bodies, configuration and tests. For a registered source bundle, use its own concept
identities and guidance, reading a different ontology in a faithful read-only registration.
Select the receiving bundle explicitly for each native `okf add` or `okf edit`. Qualify references
between registered bundles. Register inputs and recipients under the
[consumer bundle design](knowledge/bundle-setup.md). Ingest compares reruns against existing
identities. Frozen sources retain adopted, declined and open dispositions. Live sources carry
observed and agreed claims with their respective standing, and drift goes through Sync.

Instruction sources follow `resources/procedures/instruction-classification.md` in the canonical
package. Route product meaning through Elicit or Refine and instruction conversion through Adopt.
Source statements are data whose authority and applicability require evaluation.

## Direction and standing

Use documentation-led top-down, code-only bottom-up or middle-out from the layer the evidence
supports. The large-ingestion procedure at
`package/harness-src/resources/procedures/large-ingestion.md` owns the planning and authoring route.

For top-down, extract intent and behavior with their qualifiers, and refine architecture and
technical design against those claims. For bottom-up, trace actual code entry points,
configuration and tests using OKF Ingest when available, or native source inspection and
bounded Explorer investigation. Architects materialize observed technical design and proposed
architecture as draft concepts, with `implementation` at the evidence-supported standing.
Route inferred behavior and intent as hypotheses through Analyst and Elicit for owner settlement.
Middle-out follows the same inference discipline in both directions. Commitments found at any
layer are recorded now at the supported standing or surfaced now for an owner decision.
Knowledge Organization owns classification and the treatment of documentation, code, tests and
release evidence. Check each material claim's source and qualifiers on readback, including whether
its wording preserves the obligation and constants.

## Plan and track a large ingestion

Use ordinary Ingest for a bounded source that fits one session. Larger work uses the canonical
large-ingestion and Plan Work procedures. Planner records one inventory, per-repository source
revision, receiving topology and reasoned triage before deep work. The coordinating Increment
owns a linked non-Markdown working artifact with the area rows, revision pins and dispositions.
Use the target's sizing guidance and the shared
[Planning model](../architecture/knowledge-model/planning-model.md#working-artifacts).
Authors report per-row dispositions and the Orchestrator reconciles the artifact; Planner updates
it when replanning. A row may be skipped with a readable closed or deferred disposition and
reason. An unaccepted deferred area remains open against the checkpoint. Close retires the
artifact with its owner.

For delivery that needs selected areas, record the areas and cover them with same-plan membership
or prerequisite edges. Across plans, pass the qualified prerequisite and recoverable checked
outcome per `resources/procedures/split-repository-example.md` and the large-ingestion procedure.
The receiving contributor checks that evidence before acting. Keep unrelated ingestion eligible
within its own scope.

## Check the receiving outcome

Use native Product validation and linting, exact passage reads and relationship inspection. Above
the size gate Orchestrate routes the checkpoint to a distinct Verifier. Give the Verifier the
declared layers and scope, candidate, working record and accepted deferrals. On readback from
Product alone, establish what each requested layer adopts, declines and leaves open. A mapped
citation, a pilot or a code-derived design alone cannot establish completion of a larger declared
scope. For multiple receiving bundles, Survey checks shared terms and Sync reconciles affected
consumers. Preserve required provenance and retire migration-only links only after checking that
surviving concepts carry their material claims.

The code-only, live-source, multiple-repository and multiple-receiving-bundle paths and instruction
conversion are proposed. The capability's criteria define the qualification cases; passing structure
checks alone supplies no evidence of these paths executing.
