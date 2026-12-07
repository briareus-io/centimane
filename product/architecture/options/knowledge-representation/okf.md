---
type: Option
title: OKF bundles
description: OKF bundles are the selected knowledge representation.
refinement: Sketched
dimension: /architecture/dimensions/knowledge-representation
status: draft
---
# OKF bundles

Product and Planning knowledge, and the optional Centimane asset source, are OKF bundles. OKF defines
the bundle, the concept, the concept's bundle-local path identity, the ontology, references within
and across bundles, document status and verification metadata, and structural validity. OKF
references use the bundle-local path. Increments and WorkItems also carry a stable Planning ID
for coordination. [Planning record identity](../../knowledge-model/planning-identity.md)

Architecture concepts use these OKF terms directly. When a Centimane rule adds to OKF, as
`refinement` does, it says so explicitly.

OKF tooling, including its CLI, is the base for reading, changing and checking bundles. Whether a
Centimane function replaces an OKF operation is governed by
[workflow](../../coordination/workflow.md). Which command performs an operation belongs in
technical design and skills.
