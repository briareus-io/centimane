---
type: Criterion
title: Ingestion is planned before it goes deep
description: >-
  Above the size gate, a reader can see the inventory at named revisions and a reasoned
  disposition and receiving bundle for each area before deep ingestion begins.
refinement: Sketched
capability: /capabilities/knowledge/bring-existing-product-into-knowledge
status: draft
---
# Plan before depth

Above the size gate, before deep ingestion the project has one inventory that names each source, the
revision it is read at, its scope and its authority relative to the other sources. It also has a
triage that gives each area or component a triage disposition, a reason stated in terms of the
product being documented, a receiving Product bundle, and the ingestion direction chosen from what
the sources can establish. The owner can read and change all of it. Ledger rows default to areas,
components or topics and are split only where the work needs it. Below the gate, ordinary ingestion
needs none of this.

Passing example: a two-service product with documentation for one service and only code for the
other. The plan pins each repository, ingests the documented service top-down, ingests the other
bottom-up as observed implementation, marks the deployment tooling historical only with a reason,
and names the receiving bundle for each area. The owner reads and accepts it.

Failing examples, each rejected:

- Deep ingestion starts on a few documents while the remaining areas have no disposition.
- A rebuild from two earlier generations marks an area historical only with no reason, or with a
  reason that narrates the old product and not the new one.
- A code-only repository is ingested top-down by guessing intent first, because the plan never
  chose a direction.
- The same concept is written in two receiving bundles, so it has no single canonical home.
- Product concepts repeat a revision identifier beside each citation instead of citing a document
  and section.
- A ledger has one row per file, and the number of rows becomes the cost of the work.
- A knowledge bundle with a different ontology is rewritten in place, so the original can no longer
  be read as it was.
