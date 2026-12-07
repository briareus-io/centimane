---
type: Contract
title: Consumer bundle setup and compatibility
description: Scaffold contents, operation-specific compatibility, and catalog ownership.
refinement: Sketched
status: draft
---
# Consumer bundle setup and compatibility

Centimane supplies reusable ontologies and bundle guidance for Product and Planning. A new
bundle contains the selected ontology, its manifest and a root index. Product starts with the
four-layer vocabulary and review guidance. Planning starts with the execution record types,
identity rules and Planning guidance. The project supplies its own concepts and records after
initialization. Product authors can ingest existing project material or author their own Intent.
[Product model](product-model.md) · [Planning model](planning-model.md)

## Registration and scope

Use the repository's OKF catalog to select bundles by registered ID. New IDs conventionally use
`product.<name>` or `planning.<name>`. The caller selects the role, and the ontology and
workflow requirements determine compatibility. Existing IDs can follow other conventions.
Projects can register several bundles of each kind. Each Planning bundle has its own issued ID
scope and uses qualified references to the Product bundles it depends on.
[Knowledge identity](principles.md#bundles-and-identity)

Initialization selects one directory and one registration. It preserves existing authored content,
unrelated registrations and the catalog default unless the caller selects a new default explicitly.
The caller selects the permitted Product bundle and concept type pairs for Planning. Setup can
verify that a type is supported before any records use it. An interrupted setup reports observed
effects and preserves a verifiable scaffold for retry.

A repository opts into a guidance bundle through a `guidance.<name>` registration in its root
OKF catalog. A target can register several participating guidance bundles. Use a stable ID for
the owning bundle across catalogs and resolve its location for each checkout layout. Product and
Planning keep their own registrations and defaults. The host installation supplies the Centimane
procedures used to resolve guidance.
[Select project guidance](../coordination/skill-composition.md#select-project-guidance)

### Repository catalogs and cross-repository assignments

Keep an `okf-catalog.yaml` at each target repository root that declares project bundles. Enroll
guidance through the target's own catalog. A checkout coordinating work on another target uses
that target's catalog for the target decision. Registration in the coordinating checkout would
enroll a `guidance.*` source for the coordinator's own work.

A repository can use its own Product bundle as the default. When a second repository consumes a
Product contract from the first, its catalog can register both its own Product and the first
repository's Product. The first repository adds the second only if its own work needs it. Both
registrations of the first Product use the same bundle ID and point to the owning bundle. The
catalogs describe local dependency scope while the bundle has one canonical home. Each configured
checkout resolves its registration paths for its own layout.

Launch routine work from the repository where the work takes place. A cross-repository assignment
identifies the coordinating checkout, the repositories it affects, and the bundles and local
guidance that govern each part. An agent can coordinate from its launch checkout and run an
authorized native read from the target checkout with that target's catalog and effective
configuration. When a delegated assignment relies on a target repository's native role, skill, or
repository entry discovery, establish a host session rooted in that repository and check effective
discovery there. If the current host cannot establish that context, arrange a handoff for the
affected assignment. The process working directory and applicable native overrides still affect
bundle resolution when a command selects a catalog. Verify relevant effective roots and
configuration. Host selection and applicable repository instructions have their own boundaries.

Apply each repository's project guidance to the decisions it governs. For example, a client
repository can select its own validation fixtures while the server repository owns the shared API
contract they exercise. A cross-repository decision identifies the applicable sources and follows
the existing handling for a missing source or conflicting obligations. Catalog defaults select a
starting bundle for unqualified reads. They confer no precedence or write authority.

A repository can register both its local guidance bundle and a shared team guidance bundle. Another
repository can register that team bundle and a different local bundle. Register the shared owning
bundle under the same stable ID in both catalogs. Target-specific lookup can use the other
repository's explicit catalog in a process rooted in that target while the agent continues
coordinating from its original checkout. The handoff carries the target repository, catalog and
applicable guidance sources. A coordinated decision across repositories considers the obligations
that govern each affected part and surfaces any unresolved conflict.

Use qualified concept references across bundle boundaries. Specify the applicable Product bundle
for reads that could otherwise use a different checkout's default. Every checkout or worktree
coordinating the same recorded work resolves its selected Planning bundle ID to the same
canonical writable root. Select the code repository separately when work compares or changes
repository-relative paths.
[Applicable project guidance](../../capabilities/knowledge/criteria/applicable-project-guidance.md) ·
[Role and decision authority](../coordination/role-authority.md) ·
[Split-repository example](../../../package/harness-src/resources/procedures/split-repository-example.md)

## Compatibility

Assess the selected role and workflow against the supported native reader. Check the manifest,
ontology and relevant data and references. A compatible project extension can add types, fields,
views and guidance while preserving the contract consumed by the workflow. Report missing
requirements and unavailable evidence separately. A missing optional view is advisory when a
supported plain read supplies the same data. A compatibility check describes the inputs it
examined. Product meaning and work readiness require their own assessment.
[Native setup and compatibility checks](../../technical-design/knowledge/bundle-setup.md)

## Listing and evolution

Use native `okf catalog` to list registrations. Evaluate a Centimane-specific listing when callers
need a report of checked roles or workflow capabilities alongside the inventory.

A shared starter change applies to newly initialized bundles. Existing consumer ontologies are
project-owned. A future migration targets one bundle, identifies exact source and destination
starter versions, and previews the changes while preserving project extensions. The Centimane
starter version, OKF reader and document format, and a catalog's upstream revision describe separate
facts.
