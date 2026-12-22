---
type: TechnicalDesign
title: Initialize and check consumer bundles
description: Native OKF setup and workflow compatibility checks for registered consumer bundles.
refinement: Sketched
realizes:
- /architecture/knowledge-model/bundle-setup
status: draft
---
# Initialize and check consumer bundles

Adopt uses native OKF and the packaged starter files to prepare the selected consumer bundle.
Work from the target repository and check its existing catalog, registration, default and bundle
root. For a fresh Product or Planning bundle, use native `okf init` and install the matching
manifest and ontology from the selected installed Adopt skill. Preserve existing content,
unrelated registrations and the catalog default unless the owner explicitly selects a new one.
The scaffold supplies a root index, ontology and bundle guidance. The project adds its own
concepts and records when needed.
[Native starter setup](../../../package/harness-src/resources/distribution/README.md#prepare-the-repository) ·
[Bundle setup contract](../../architecture/knowledge-model/bundle-setup.md)

## Check the selected workflow

Confirm the resolved registration with native `okf catalog`. Use `okf bundle validate`,
`okf validate --profile bundle` and scoped `okf lint` with the selected registered identity.
Read the bundle's guidance and exercise the native read or existing command used by the workflow.
For Product review, check that each required layer can be read. A missing optional display view
is advisory when a supported plain read supplies the same data. For Planning, inspect the
selected workflow's record fields, relationships and any declared assignment readings. Check
typed links against the selected Product definitions and report unavailable readings and the
limits of the examination separately from known incompatibilities. An empty scaffold can be
structurally compatible and still provide no authored records on which to exercise a workflow.

For Planning setup, adapt the ontology's WorkItem and Increment `specifications` targets to the
exact registered Product bundle and concept type pairs the plan uses. Resolve those definitions
within the authorized catalog scope. Read Planning IDs from the selected Planning bundle, and
qualify cross-bundle concept references.
[Product starter](../../../package/harness-src/resources/distribution/README.md#define-the-product) ·
[Planning starter](../../../package/harness-src/resources/distribution/README.md#prepare-planning)

Inspect existing paths and registrations before editing. If setup is interrupted, inspect the
installed scaffold and effective catalog entry separately. Preserve verifiable files, reconcile a
conflicting registration or concurrent catalog change before retrying, and verify the effective
registration again before reporting completion.

## Deferred automation

Standalone bundle initialization and compatibility commands are deferred. Reconsider a specific
operation when repeated setup or diagnosis shows a concrete gap in the starter guide and native
workflow. Compare both paths in the same consumer fixture for correctness, preservation of project
content and extensions, diagnosis effort and recoverability.

## Select the repository catalog

Use native OKF discovery from the target checkout for routine reads. When coordinating from
another checkout, run each native command from its target root and pass that target's catalog
explicitly. Directory registrations inside the catalog resolve relative to that file. The
working directory and effective OKF settings can still change the resolved roots. Verify any
override affecting the selected sources. Select the registered identity with `--bundle-id`
when reading a dependency directly. Use qualified references across bundles.

Exercise this arrangement with two isolated consumer checkouts. Register a Product bundle in
each and also register the first checkout's bundle in the second catalog, using its owning
identity. Check that an unqualified read from each checkout selects its own default. From the
second checkout, read the first Product by ID and resolve a qualified reference with both bundles
in scope. The first catalog should report the unregistered second bundle ID as unknown. Select the
second catalog explicitly from the first checkout and check its default under the tested settings.
Repeat with competing launch-local OKF configuration. Verify the effective root and report a
divergence from the intended root before relying on the read. These checks establish native
catalog and source selection in the exercised settings; managed host lookup requires its own
qualification.
[Effective target lookup](../runtime/project-guidance-cli.md#native-lookup-and-bounded-reads)
[Repository catalog arrangement](../../architecture/knowledge-model/bundle-setup.md#repository-catalogs-and-cross-repository-assignments)
