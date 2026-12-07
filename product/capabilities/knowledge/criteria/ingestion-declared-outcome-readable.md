---
type: Criterion
title: The declared ingestion outcome can be read from Product alone
description: >-
  A checkpoint judges the whole declared scope, and a reader with only the receiving
  Product can state what each in-scope layer adopts, declines and leaves open.
refinement: Sketched
capability: /capabilities/knowledge/bring-existing-product-into-knowledge
status: draft
---
# Declared outcome readable from Product

A checkpoint for a declared scope passes only when every layer the owner asked for in that scope has
written Product concepts and every area in scope has a closed disposition, an owner-accepted
deferral or a recorded owner decision to leave it open. For each such layer, a reader with only the
receiving Product, and no access to the sources, can state what it adopts, declines and leaves open.
The claims are in concept bodies; source references preserve provenance and do not replace them.

Passing example: the owner declared intent, behavior, architecture and technical design for a scope.
Each layer has concepts a reader can use, each area is closed or consciously deferred by the owner,
and the reader finds each carried-over behavior written in its body with its qualifications and
status.

Failing examples, each rejected:

- All sources are archived, four passages are mapped, and architecture is missing, yet the
  checkpoint passes.
- A pilot slice ingests one area well and the scope is reported as done, or smaller batches quietly
  shrink the deliverable.
- A concept is a title and a link to a source document, or it narrates the source's structure
  and never states its own claim and standing.
- A code-only ingestion produces technical design concepts and the architecture and behavior layers
  the owner asked for do not exist.
- Two services' concepts are in separate bundles with no qualified reference, so a reader of one
  bundle cannot tell what depends on the other.
- The reduced scope is the agent's choice and not the owner's recorded decision.
