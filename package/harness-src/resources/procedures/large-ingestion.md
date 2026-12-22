---
type: Guidance
title: Large ingestion
description: >-
  Plan, track and judge an ingestion too large for one session: inventory, triage,
  direction, working record, pull by need and whole-outcome checkpoint.
sources:
- resource: okf://product.main/capabilities/knowledge/bring-existing-product-into-knowledge.md
  id: bring-existing-product-into-knowledge
---
# Large ingestion

Use this procedure when Ingest finds that the selected material will not fit one session. Below that
gate, ordinary ingestion needs no inventory, triage or working record. Ask the owner for the
declared scope and the layers it covers, and for depth, triage acceptance and the receiving bundles
when they matter and are unsettled; do not decide them.

## Inventory and triage

- Inventory each source at a named revision per repository with `okf source-scan`. Record each
  source's in-scope parts and its age and authority relative to the others. Keep a knowledge bundle
  with a different ontology as a faithful read-only registered snapshot.
- For code, use the OKF Ingest skill when available. With only the CLI, use
  `okf source-scan "$source_root" --json` on the checkout at the recorded revision, then trace the
  selected entry points through code, configuration and tests. Record the source paths and passages
  that establish each material claim. Group the claims by what they explain so related source files
  inform the same receiving concept. Use the standing and authoring rules below.
- Triage per area, component or topic, not per file by default. Each area gets a reason stated in
  terms of the product being documented, a receiving bundle and a triage disposition: ingest
  deeply now, deferred (pull on demand), evidence only, historical only or needs a decision. Give
  each concept one canonical home. For multiple bundles, follow
  [Register and check the bundles](split-repository-example.md#register-and-check-the-bundles).
- Triage is a proposal the owner can read and change. Deep work on areas the owner has not yet
  judged may start. Deferred areas count as open at the checkpoint until the owner accepts the
  triage.

## Direction

Choose the order of layers from what the sources can establish, and record it in the plan.

- Top-down for documentation-led sources: intent, behavior, architecture, technical design.
- Bottom-up for code only: technical design, architecture, behavior, intent.
- Middle-out from the layer the sources establish best, extending both ways.

A commitment found at any layer is never deferred: write it now at the standing its sources
support, or surface it now for the owner's decision. A layer inferred upward is a hypothesis for
the receiving owner: the Architect for architecture inferred from code, and the owner through
Elicit for behavior agreement and intent. Code-derived architecture and technical design enter as
draft concepts as `knowledge-organization` describes. Never write intent from code as fact.

Bottom-up, multi-repository, live-source and instruction-conversion ingestion have not yet been
exercised in practice; treat their steps here as proposed. For a live source that keeps changing,
concepts record the observed state, and later drift is reconciled through `sync`.

## Working record

Keep the working record in Planning as a non-Markdown file such as CSV or YAML in the Planning
bundle by default (a Markdown table fails validation), linked from the ingestion Increment. With
several Planning bundles, it lives in the bundle of the coordinating ingestion Increment. When that
Increment is superseded, the Planner relinks the artifact to its replacement. The Planner creates it
with the Increment: the inventory, per-repository revision pins and the triage, with one row per
area. Rows use a second vocabulary from triage: queued, partial, needs a decision, deferred with a
reason, ingested, consolidated, evidence only and historical only. Closed rows are ingested,
consolidated, evidence only and historical only. Name the Product concept that carries an ingested
or consolidated row and what remains for a partial row.

Authors do not write it; they return row dispositions in their handoff. The Orchestrator records
row status from those handoffs as a routine Planning update, and the Planner updates the record
when replanning. Skip a row only when it is closed or deferred and
its reason is readable. Never skip queued, partial or undecided rows. Carry no revisions in
Product, which cites readable documents and sections. Retire the record when the ingestion closes
by routing the Increment to `close`; the artifact follows its owning Increment, keeps no history
archive and is removed with it.

## Plan the work

Use `plan-work` for sizing, placeholder Increments and the Increment `Method`. Size WorkItems to fit
one executor session and any applicable target size unit, each naming the rows it covers.
Give parallel authors disjoint write scopes.
Route intent and behavior to the Analyst through `elicit`, architecture and technical design to
the Architect through `refine`, and code questions to the Explorer.

## Pull by need

Dependent work names the areas it pulls. Within one Planning bundle, its Increment includes the
covering ingestion WorkItems, or its WorkItems depend on them through `depends_on`, as Plan Work
describes. Across Planning bundles, use a handoff with the qualified Planning bundle and record,
the exact revision, the checked result and any pending decision. The receiving session confirms
the prerequisite from that evidence and current state before it proceeds. Areas no work pulls keep
their triage disposition. Unrelated ingestion does not block other work unless the owner decides
it should.

## Standing and strength

Follow `knowledge-organization` for what each source kind establishes, hypotheses and commitment
strength. Do not restate them in the record.

## Whole-outcome checkpoint

Orchestrate assigns a distinct Verifier through Verify before closing the ingestion Increment.
Supply the owner's declared scope and layers, the exact receiving Product candidate, the working
record and the owner's accepted deferrals or other scope decisions. Keep this assessment distinct
from each author's check of their contribution.

Read the receiving Product by itself to establish what each requested layer adopts, declines and
leaves open. Confirm every area has a closed disposition, an accepted deferral or a recorded owner
decision to leave it open. Missing requested architecture, a pilot that covers only a slice, or a
concept that supplies only a title and source link leave the checkpoint open. Report findings
against the declared scope and cite the candidate passages or missing coverage. Return authoring
corrections to the responsible Analyst or Architect and route scope changes to the owner through
Orchestrate.

## Reconcile across bundles and repositories

Record a conflict with both claims and the sources' authority, and route it to the owner while
independent work continues. Before completion, ask Survey for a read-only semantic audit over the
shared terms across the receiving bundles. Use Sync for affected consumers.
