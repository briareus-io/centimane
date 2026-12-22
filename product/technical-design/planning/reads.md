---
type: TechnicalDesign
title: Planning scope and checkpoint reads
description: Saved queries, attributed scope traversal and exact section retrieval.
refinement: Sketched
implementation: In progress
realizes:
- /architecture/knowledge-model/planning-checks
- /architecture/knowledge-model/planning-model
status: draft
---
# Planning scope and checkpoint reads

## Saved queries for Planning reads

The Orchestrator needs the bodies of an Increment’s direct WorkItems for its checkpoint. Sync needs
the Product definitions referred to by the Specifications linked from a WorkItem. Save these
relationship traversals under `settings.saved_queries` in the Planning manifest. The Planning
bundle owns both definitions because their starting records are in Planning. Use the canonical
Planning bundle and the registered Product identity for the project. In this checkout, select
the `increment-checkpoint` or `work-item-scope` workflow to load its guidance and the query it
uses. Select operation `query` to inspect the full saved-query inventory.

| Query | Starting record | Traversal | Intended read |
| --- | --- | --- | --- |
| `increment-work-items` | Increment | Backlinks with kind `part-of` and related type `WorkItem` | Direct member bodies for the checkpoint, or metadata for coordination |
| `work-item-product-scope` | WorkItem | Outgoing `contributes-to` links to Specifications, then outgoing `changes`, `affects`, or `addresses` links | Distinct Product definitions to inspect during outcome reconciliation |

An Increment can also contain child Increments. For those contributions, read their outcomes using
the existing membership and checkpoint rules. For a WorkItem outcome, read the WorkItem’s assigned
portion and its linked Specification prose, then use the query to discover the declared Product
targets. Follow any additional definitions affected by the actual change. Use `centimane plan scope`
when the review needs Specification-to-target attribution. Read direct links or backlinks when the
review needs individual reference occurrences. Read cross-bundle results by qualified identity.
[Planning scope and completion](../../architecture/knowledge-model/planning-model.md#scope-and-completion) ·
[Change reconciliation](../../architecture/coordination/knowledge-lifecycle.md#reconciling-a-workitem-outcome)

These calls load the checkout's workflow context with the external native reader. Use OKF 0.7.0
or later and record the version used for release qualification.
[Release qualification](../runtime/harness-distribution.md#release-qualification)

```sh
okf --bundle-id planning.main bundle context --workflow increment-checkpoint --format agent
okf --bundle-id planning.main bundle context --workflow work-item-scope --format agent
```

Run the saved queries separately when the active manifest defines them.

```sh
okf --bundle-id planning.main query increment-work-items "$increment" --body --full-scan --json
okf --bundle-id planning.main --scope-bundle product.main \
  query work-item-product-scope "$work_item" \
  --project '$bundle' --project '$id' --project title --full-scan --json
```

For a complete result, check the examined bundles, saved-query summary, and operation trailer.
Run the saved queries with `--json`: OKF 0.7.0 text output omits the trailer and delivery fields. A
`--limit` result can print `matching complete: true` while delivery is partial, and an omitted
Product scope prints `matching complete: false` with no reason. Do not conclude coverage from text.
An unexamined bundle, unresolved endpoint, scan budget or delivery limit can leave scope or
coverage incomplete even when the process exits successfully. A complete empty result establishes
absence within the examined scope. When matching is incomplete, zero observed rows leave presence
unresolved. When delivery is partial, the summary can establish the match count while some
matching rows or bodies remain unavailable. If the saved definition is absent, use the existing
native sequence of links or backlinks and show. A manifest containing `saved_queries` needs a
compatible reader even when a command does not use a saved query.

### Trace the intermediate relationships

From the consumer checkout, use `centimane plan scope` to reconcile a WorkItem against its declared
Product scope or to find where a Technical Design appears in one plan. Supply the plan's registered
bundle. For a WorkItem use its issued Planning ID or exact current concept path. For a design use
its exact bundle-qualified reference.

```sh
centimane plan scope --bundle-id invoice.planning --direction work-item-to-product --root EXPORT-2
centimane plan scope --bundle-id invoice.planning --direction design-to-planning \
  --root okf://invoice.product/technical-design/export
```

The outgoing report resolves `EXPORT-2` to its current invoice WorkItem and traces
`contributes-to` from that WorkItem to each Specification. From each Specification it follows
`changes`, `affects`, and `addresses`. In the invoice fixture, `EXPORT-2` contributes to
Specifications A and B. Both change Technical Design D, and A also affects Component C. The report
retains three paths, with two separate paths to D. `EXPORT-3`'s contribution to A is an incoming
edge at A and is ineligible as the outgoing second step. After moving `EXPORT-2`, the same ID
selects the current path and the report uses that qualified identity in its edges.

The reverse report for D traces `changes` at the Specification and then distinct `selects` and
`contributes-to` relationships from the chosen plan. The result contains four paths in the
invoice fixture. Two reach `EXPORT-2`, one reaches `EXPORT-3`, and one reaches the `EXPORT`
Increment, which selects A. Each path keeps its intermediate Specification. The edge list follows
the traversal, so the Specification's `changes` edge appears first and the Planning record's
authored edge follows. Both edges retain their authored orientation. A second registered plan with
an `EXPORT-2` ID and a contribution to A only affects results when it is the selected plan.

Read the selection, examination and unresolved findings before relying on a result. A complete
empty result establishes absence within the selected scope. An unreadable or missing link endpoint
can make the report incomplete while established paths remain available. The design filter alone
grants no additional read scope. Read the authoritative WorkItem and Specification bodies before
judging the assigned portion, and use the actual change to identify additional consumers.
[Attributed scope contract](../../architecture/knowledge-model/planning-checks.md#attributed-scope) ·
[Change reconciliation](../../architecture/coordination/knowledge-lifecycle.md#reconciling-a-workitem-outcome)

#### Attributed scope request and result

Either flag form accepts `--json`. The wire operation is `attributed-scope`. Supply the selected
Planning bundle as the sole request scope entry. The outgoing flag example has the same input as
this JSON request.

```sh
centimane plan scope --request - --json <<'JSON'
{
  "operation": "attributed-scope",
  "scope": [{ "bundle": "invoice.planning" }],
  "input": {
    "direction": "work-item-to-product",
    "root": { "bundle": "invoice.planning", "planning_id": "EXPORT-2" }
  }
}
JSON
```

For a design query, set `direction` to `design-to-planning` and supply the exact qualified
identity in `input.root`, for example
`{ "bundle": "invoice.product", "id": "/technical-design/export" }`.
`result.root` reports the submitted selector or filter. The outgoing `result.selection` reports
the resolved record or why it could not be selected. Each row of `result.paths` reports the
Specification and ordered `edges`. Each edge carries qualified `from` and `to` identities and
its kind. The reverse rows identify the Planning record type and its issued ID when available.
The report identifies requested, examined and unavailable sources. Read `result.findings` for
gaps attributed to the affected sources or paths. Both output modes deliver the same observations.

The assessment and text report live in `cli/src/plan_read/scope.rs`. They use the shared Planning
selection and baseline reader in `cli/src/plan_read.rs`. Read the declaring type from native
ontology output under that type's source baseline. Match the edge's rule, field and authored kind
to the ontology and use the rule's targets to bound acquisition. A native declaration can be
out of scope even when the relationship read reports complete coverage. Verify the applicable
target qualifier before opening its bundle and project the target's actual type within the same
read bracket. The consumer fixture in `cli/tests/plan_scope.rs` exercises the public command across
distinct Planning and Product bundles.
[Planning graph identities](./graph.md#planning-graph-for-assessments) ·
[Command inputs and reports](../runtime/cli.md#equivalent-inputs-and-reports)

#### Native reference for attributed scope

Use the native saved query when the question only needs distinct terminal Product definitions.
For attribution when the installed Centimane lacks `plan scope`, use native graph inspection on the
same exact record paths. Resolve the WorkItem's current path by its issued ID first.
[Resolve record selectors](./graph.md#resolve-record-selectors)

```sh
okf --bundle-id invoice.planning --scope-bundle invoice.product graph \
  --root "$work_item" --direction outgoing --depth 2 \
  --kind contributes-to --kind changes --kind affects --kind addresses --json

okf --bundle-id invoice.product --scope-bundle invoice.planning graph \
  --root "$design" --direction incoming --depth 2 \
  --kind changes --kind contributes-to --kind selects --json
```

Graph predicates constrain the whole traversal. Join edges using the bundle-qualified intermediate
Specification and verify the kind and authored direction of each step. Keep distinct paths to the
same target. Check the examined bundles, unresolved edges, relationship summary, and operation
trailer before claiming complete coverage. The inbound view depends on examining the selected
Planning bundle. Read direct links or backlinks with details when a reconciliation depends on
individual reference occurrences.

### Read known sections

For a known heading in a concept, use its full heading path as a JSON array. Use the outline to find
that path if needed. For example, read the coordination guidance for adding a Centimane function.

```sh
okf --bundle-id product.main show architecture/coordination/workflow \
  --section '["Centimane coordination model","Centimane functions and base tooling"]'
```

Keep the body read for WorkItems with varied headings. Read complete authoritative sources when the
decision needs them. Product layer review continues to use its search presets, which select a
population without traversing relationships.
[Product layer review with native OKF](../knowledge/product-layer-review.md)

The traversals consolidate repeated relationship reads while retaining scoped examination evidence.
