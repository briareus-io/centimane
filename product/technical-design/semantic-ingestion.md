---
type: TechnicalDesign
title: Semantic ingestion through OKF
description: Classify source material by meaning and edit the selected Product bundle.
refinement: Sketched
status: draft
---
# Semantic ingestion through OKF

Load the target Product bundle's guidance and start with the intent. Ingest loads
`knowledge-organization` to classify each useful claim by purpose, preserve qualifications and
propose concept boundaries and relationships. The [Product model](../architecture/knowledge-model/product-model.md#semantic-layout)
defines the available concept types and their meaning. The assigned authors use that organization
to materialize the concepts with native OKF. See [role and skill composition](../architecture/coordination/skill-composition.md#role-dependencies-and-loading).
