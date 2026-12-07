---
type: Invariant
title: Separate knowledge ownership
description: Product and Planning are separate knowledge bundles; Product never references Planning.
refinement: Sketched
status: draft
---
# Separate knowledge ownership

Product knowledge and Planning records are held in separate OKF bundles, each with its own ontology.
Product knowledge contains no references to Planning bundles or records. This rule is advisory
because `okf validate` checks typed metadata and the rule also covers references in prose. Planning
records may reference Product concepts. An inbound view of planned work for a Product concept
derives from forward references in the selected Planning bundle. Record exact historical execution
evidence in Planning where the evidence agreement calls for it.
[Evidence and retention](../knowledge-model/retention.md#exact-revisions)
