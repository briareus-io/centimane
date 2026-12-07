---
type: TechnicalDesign
title: Planning with native OKF and Git
description: >-
  Create, hand off, resume and close Planning records with native OKF commands and Git
  checks.
refinement: Sketched
implementation: In progress
realizes:
- /architecture/knowledge-model/planning-model
- /architecture/coordination/workflow
- /architecture/knowledge-model/planning-identity
- /architecture/knowledge-model/planning-checks
- /architecture/coordination/knowledge-lifecycle
- /architecture/coordination/skill-composition
options:
- /architecture/options/knowledge-representation/okf
- /architecture/options/knowledge-history/git
status: draft
---
# Planning with native OKF and Git

The [Planning contract](../../architecture/knowledge-model/planning-model.md) defines when to keep
records and what they mean. Use `centimane plan context` for a standalone assignment read, `centimane plan add`
to create a WorkItem or Increment, native OKF to inspect and edit records, and Git to inspect changes
and recover exact versions. A Planning record passes information to someone who will use it.
[Role agreement](../../architecture/coordination/role-authority.md)

## Design and artifact mapping

The project owns its Planning manifest and ontology. In the Centimane repository they are
`planning/okf-bundle.yaml` and `planning/ontology.yaml`. The corresponding starter definitions
are under `package/harness-src/resources/distribution/`. The renderer copies those templates
into the adoption resources for the selected host. A consumer can adapt the Product target
qualifiers to its own catalog and types.

The `plan-work` skill prepares the work and the information needed for handoff. Its canonical entry is
`package/harness-src/skills/plan-work.md` and its procedure is
`package/harness-src/resources/procedures/plan-work.md`. The generated Planner role loads it and
the Orchestrator uses it for bounded preparation. Native OKF reads and writes the authored
records. Git identifies the delivered candidate and recovers exact versions.
[Centimane assets and host deployment](../runtime/assets-and-hosts.md)

When assessing `plan-work` delivery on Codex and Claude Code, check the Planner and bounded
Orchestrator routes in installed sessions and observe the applicable planning and handoff behavior
on each host. Identical native OKF versions and bundle definitions allow the isolated record
lifecycle and cancellation checks to supply shared evidence.

### Adopt a Centimane Planning operation

Use `centimane plan context` for a standalone assignment read and `centimane plan available` for recorded
prerequisite assessment. Use `centimane plan check` for structural review and `centimane plan parallel`
to find compatible groups within the available builder capacity. Use `centimane plan scope` to trace
ordered Product paths during reconciliation. Use `centimane plan add` to issue a WorkItem or Increment
ID and publish its reservation with the new record. Use `centimane plan depend` to inspect who waits
on a record and to change its `depends_on` after an execution-graph check. Native OKF and Git cover
reservation setup and reconciliation, guarded native authoring, validation and evidence recovery.

When a delivery adopts a Centimane operation, make it the primary path for the covered task in
the same delivery. Update the workflow and examples, change the affected canonical skill
guidance, render the selected hosts, and exercise the public command and its applicable skill
entry paths. Keep individual native reads and writes, validation, and Git evidence and history
workflows where the command leaves those tasks to the base tools.
[Centimane functions and base tooling](../../architecture/coordination/workflow.md#centimane-functions-and-base-tooling) ·
[Proposed command interface](../../architecture/coordination/cli-assessments.md#proposed-command-interface)

Adopt `centimane plan context` for standalone assignment reads. In the invoice comparison, fresh
executors identified the same first edit and exact header-only CSV with either path. Compiled
context reduced model-mediated retrieval rounds and input tokens while making more native calls.
Use `centimane plan prepare-dispatch` for recorded handoffs. It reuses compiled context and reports
individual readiness and batch compatibility. Use `centimane plan complete` to record an established
outcome within its supported scope. It checks the selected record and assembles the guarded
change from the caller's observations.
[Complete command design](planning-commands.md#complete) ·
[WorkItem context design](work-item-context.md) ·
[Dispatch preparation](planning-commands.md#prepare-dispatch)

Keep useful native OKF and Git examples as references to explain current mechanics, inspect the
inputs behind a result, or reproduce what can be established from those inputs. Label each reference
with its purpose and scope, and keep it aligned with the current design. For example, the native
availability query shows recorded prerequisite links and states. Assessing readiness also calls for
current assignment, hold, and resource evidence. Recover obsolete walkthroughs through Git history.

Treat command failures under the command's failure contract and report the limits of incomplete
results. Use a native fallback where the supported setup explicitly defines when to use it.
[Git-backed recovery](git-history.md)

### Plan Work delivery evidence

The repository and starter renders, live planning and WorkItem reconciliation on both hosts, and
shared native OKF 0.6.11 lifecycle checks established delivery of the `plan-work` scope. The
planning and final handoff trials used byte-identical Planner and Plan Work inputs. For the exact
acceptance record and trial limits, read the retired Specification as it stood before removal.

```sh
record=product/specifications/planning-native-authoring.md
retirement=$(git log -1 --diff-filter=D --format=%H -- "$record")
git show "${retirement}^:$record"
```

### Validate Planning record shapes

When changing the Planning ontology, compare the live and starter schema rules and check the
selected host's starter output. In an isolated native OKF catalog, create nested Increments and
WorkItems. Find direct members through `parent`, then move or reparent a WorkItem, reconcile its
references, and find it by its original Planning ID. Check that two children with the same parent
and wave are returned together and a different Increment's same-numbered wave is excluded.

Link an Increment and WorkItem to the same Product Specification and check the `selects` and
`contributes-to` backlinks independently. Repeat with a different Product registration and
change-definition type in the starter ontology. Scoped lint reports a wrong target type and a scoped
changeset with the ontology gate refuses it. Distinguish assessed disjoint and overlapping writes,
an omitted write declaration, and a read-only `write_resources: []` that survives readback.
Check the declared work and Defect states, optional complexity and progress or outcome bodies.
Malformed values, blank resource names and `Blocked` as a stored work state should fail validation.
[Planning record model](../../architecture/knowledge-model/planning-model.md) ·
[Issuance reservation](planning-commands.md#preserve-issued-ids)

A native OKF 0.6.9 isolated catalog exercise observed nested authoring, wave and scope retrieval,
stable identity and a preserved prerequisite after reparenting, distinct Specification backlinks,
and support for an adapted Product target. The ontology gate rejected malformed state, resource,
complexity and target values. Scoped lint also reported the wrong target and the live ontology
matched the starter. These observations cover record storage, retrieval and validation.
[Availability assessment](#assess-available-work)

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
[Planning graph identities](#planning-graph-for-assessments) ·
[Command inputs and reports](../runtime/cli.md#equivalent-inputs-and-reports)

#### Native reference for attributed scope

Use the native saved query when the question only needs distinct terminal Product definitions.
For attribution when the installed Centimane lacks `plan scope`, use native graph inspection on the
same exact record paths. Resolve the WorkItem's current path by its issued ID first.
[Resolve record selectors](#resolve-record-selectors)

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
[Product layer review with native OKF](product-layer-review.md)

The two traversals consolidate repeated command calls and return their terminal concepts in one
response. Both use OKF’s scoped examination strategy. When comparing retrieval cost, report command
count and evidence delivered. Scope each latency observation to the fixture exercised.

Consumer qualification with OKF 0.7.0 found that saved queries and native fallback returned the same
direct WorkItem bodies and identified the same qualified terminal Product concepts. The
complete-empty controls established absence in the examined scope. The limited delivery and omitted
Product scope controls left, respectively, some matching rows undelivered and the presence of
matches unresolved.

On the qualified marketplace candidate, Orchestrate, Sync and Survey chose the applicable read
routes in the saved-query cases on both hosts and the fallback case on Codex. The final review
reused the earlier Claude Code fallback observation after assessing intervening package changes. The
earlier brief named kinds of evidence, which limits what that case shows about unaided route choice.

Survey used the full heading path on both hosts. In the Claude Code case it first found the passage
in a raw file read, then corroborated it through OKF after retrying the section syntax. The package
later made the native read route and JSON heading-path syntax explicit in Survey. Qualification
covers the earlier wording, one synthetic fixture, one run per case, headless sessions and macOS.
Native Codex role binding belongs to release qualification.

## Inspect and choose a delivery path

Run these commands from the Git root that owns the canonical Planning bundle. If implementation
happens in another worktree, run Planning commands in the owning checkout so the contributors see
the same live records. Substitute the actual registered bundle ID where it differs.

```sh
git status --short
okf --bundle-id planning.main bundle context --operation search --format agent
okf --bundle-id planning.main search --preset work-items --full-scan
```

Read the relevant existing records with `okf --bundle-id planning.main show <concept-id>`.
If a [direct correction](../../capabilities/delivery/variants/direct-correction.md) needs no durable
coordination, give the Builder a bounded assignment, make the correction, and check the result with
Git and the applicable outcome check. Use an existing relevant record if someone relies on it.

## Assess available work

Use Plan Work to answer which work can start or to check prerequisites before dispatch. The Planner
and Orchestrator can report availability across the requested scope. That read uses the recorded
plan and current execution evidence. Preparation and assignment follow their own authority.

Run the adopted `centimane plan available` from the consumer checkout with the registered Planning
bundle. Add an Increment's stable Planning ID to assess its Planned WorkItems and those in its
descendants. Omit `--increment` to assess Planned WorkItems across the selected bundle.
Prerequisite paths can cross the selected Increment. Each WorkItem is assessed against its
effective prerequisites: its own and those of every owning Increment up its parent chain.

```sh
centimane plan available --bundle-id invoice.planning --increment EXPORT --compact
centimane plan available --bundle-id invoice.planning --record EXPORT-2
```

Use `--compact` to review dispositions and placeholders across a bundle or Increment. Use
`--record` with a WorkItem's Planning ID or current concept path to explain one row. Omit both
options to see the full report for all selected Planned WorkItems. Check the selected scope,
any selection finding and the prerequisite disposition for each row.
Use the ordered chains to explain blockers and confirm the recorded outcomes that satisfy
prerequisites. A row reports each prerequisite it reaches once for each disposition, through
the first path found, so another path to the same record can exist. Use the listed record reads
to investigate `unknown`. A report can preserve a satisfied path, a known blocker and an
unresolved path in the same assessment. If cancellation leaves the outcome uncertain, read the
cancellation and any replacement outcome. Once the disposition for the current dependency has
evidence, pass it with its locator in the JSON request. A result of `met` establishes the
recorded prerequisite assessment for that row. Before calling an item available, check its
assignment, settled scope, applicable holds and actual competing writers. Cite the record or
current observation that establishes each blocker and name facts that remain unknown.

The report adds a `needs_planning` list when the scope contains placeholder Increments, which are
`Planned`, have no `Planned` or `Active` WorkItems and have no open members other than nested
placeholders. Each entry gives the Increment, `due`, a
reason and `needed_by`, the work that waits on it, each with `waits_only_on_placeholder`. A
`work_item` row is a `Planned` WorkItem whose own or inherited prerequisites include the
placeholder. When it inherits the prerequisite, `inherited_from` lists each declaring Increment
with its `increment` identity and `planning_id`. An `increment` row is a `Planned` or `Active`
Increment that declares the placeholder. `waits_only_on_placeholder` is true when every other
effective prerequisite of that dependent and every effective prerequisite of the placeholder
itself is `Done`, counting a `Cancelled` one with a supplied `met` disposition. Otherwise the
dependent still waits on those prerequisites through the placeholder. The text form prints
`Needs planning <ID>  due|later` lines with their dependents, marking Increment dependents and
the Increments a WorkItem inherits the prerequisite through.
`due` follows the [planning agreement](../../architecture/knowledge-model/planning-model.md#inferred-blockers-and-next-available-work)
and is assessed across the whole plan, so selecting the placeholder or another Increment does not
change it. A placeholder whose own effective prerequisites include one that has not started, such
as a `Planned` record, another placeholder, an unresolved edge or a `Cancelled` record without a
`met` disposition, stays `later`. When some are still `Active`, only an idle parent makes it due,
so the Planner can detail it while the earlier stage finishes. The list is omitted when there is
no placeholder, and Prepare Dispatch omits it.

```sh
centimane plan available --bundle-id invoice.planning --increment EXPORT
# Needs planning EXPORT-ARCHIVE  due  Placeholder Increment without Planned or Active WorkItems; ...
#   Needed by EXPORT-2 (waits only on this placeholder)
#   Needed by Increment EXPORT-RECONCILE (waits only on this placeholder)
#   Needed by EXPORT-RECONCILE-1 through EXPORT-RECONCILE (waits only on this placeholder)
```

Check compatibility for simultaneous assignments separately. Two items can each be eligible on
their own while sharing a resource they cannot write concurrently. Check work across Increment
boundaries when it can affect the choice. For an Increment, read its member outcomes and
checkpoint to identify outstanding integration or verification. Report the Increment blocked only
when every remaining required action has a known blocker.
[Planning agreement](../../architecture/knowledge-model/planning-model.md#inferred-blockers-and-next-available-work)

### Native reference for prerequisite inputs

To inspect the recorded inputs directly, search WorkItems and Increments in the registered Planning
bundle and expand both dependency and membership references. Check search and expansion coverage
separately. Join the results by qualified identity and follow the relevant paths. For an exact path
absent from the projection, check it with native `show`. Read outcome bodies and checkpoint
obligations where needed. If expansion limits the result, use the targeted native reads that supply
the missing evidence.
[Planning graph](#planning-graph-for-assessments)

```sh
okf --bundle-id invoice.planning search --facet-filter 'type in ["WorkItem", "Increment"]' \
  --project type --project planning_id --project state --project depends_on --project parent \
  --project wave --project write_resources --expand dependencies --expand membership \
  --target-field planning_id --target-field state --full-scan --json
```

### Availability comparison

In ten report-export cases, a single batched native search with both expansions supplied the
evidence for the same prerequisite dispositions and selection results as the Centimane prototype. The
native path took one caller and OKF invocation per case, with a second call to verify an exact
old path. The prototype took one caller invocation and six OKF calls, or seven for that old path.
In the integrated rerun, per-case medians were about 11 ms for native OKF and 58 to 60 ms for Centimane.
The old exact path took about 19 and 65 ms respectively. Native output needed up to six manual
record joins and traversal steps per case. The prototype did that work without
manual joins. Adoption removes this repeated interpretation while preserving the supporting paths.
Both workflows still need outcome reads when a disposition is unavailable and current execution
evidence to assess availability.
[Availability regression checks](#availability-regression-checks)

### Availability request and result

The command uses wire operation `available-work`. Its request selects the Planning bundle and
optionally an Increment. Set `input.compact` to `true` for a disposition summary. Set
`input.record` to a qualified WorkItem selector to explain that WorkItem. Record selection
requires omitting the Increment selector and using detailed output. The JSON request can supply
caller-observed prerequisite dispositions in all forms.
This request selects the report-export Increment with no supplied dispositions.

```json
{
  "operation": "available-work",
  "scope": [{ "bundle": "invoice.planning" }],
  "input": {
    "increment": { "bundle": "invoice.planning", "planning_id": "EXPORT" },
    "prerequisite_dispositions": []
  }
}
```

The optional `input.prerequisite_dispositions` array defaults to `[]`. Omission and an empty
array both supply zero observations. The assessment then uses the recorded facts, and can
leave satisfaction unknown. Each supplied disposition has a `dependent` WorkItem or Increment
selector for the record that declares the edge, a `prerequisite` WorkItem or Increment selector,
a `disposition` of `met` or `unmet`, and an `evidence` locator as a nonblank string. For an
inherited prerequisite, select the declaring Increment as the dependent. Its disposition applies
to every member that inherits the edge. A member selected as the dependent of an inherited edge
has no established edge. Associate unresolved selectors or a supplied
observation without an established edge with their findings and continue with the recorded facts.
A resolved `Done` prerequisite counts as a delivered outcome unless a supplied observation
contradicts it. Treat a contradiction as an unresolved fact and give both sources. A resolved
`Planned` or `Active` prerequisite yields an unmet edge while its recorded outcome is pending.
Contradictory observations for those states likewise require reconciliation. Use the applicable supplied disposition for a resolved `Cancelled`
prerequisite. Without it, return unknown and direct the skill to the outcome record. Missing
records or unresolved cycles also produce unknown edges. End a satisfied chain at the
established outcome. For an unmet prerequisite, follow its unresolved prerequisites when
explaining what must happen before the original WorkItem can start. Follow each pending record's
prerequisites once per row. A later path to the same record reports the outcome already
established for it without following them again, and a cycle found below it still makes the
records above it `unknown` when no known blocker applies. A record on a prerequisite cycle is
followed again when a later path reaches it with different records of that cycle above it,
because its outcome can depend on them.

Follow inherited prerequisites the same way. Their chain starts with the `part-of` edges from the
WorkItem up to the declaring Increment, followed by that Increment's `depends-on` edge, and the
reason for that edge ends with `Inherited from <ID>.` When an unmet prerequisite is itself a
WorkItem or Increment, its inherited prerequisites are followed too. Only the assessed WorkItem's
own inherited edges carry that suffix; deeper findings show inheritance in their chains. Members
reached through an Increment's `needs-member-outcome` edges share that Increment's prerequisites,
which are followed once from the Increment. When an ownership relationship is not established and an
unreached owner may declare prerequisites, report the member's prerequisites as unknown and list the
owner to read. A WorkItem without an owner declaration, or one whose owner is absent from a
completely delivered search, inherits nothing. A record without a usable Planning ID elsewhere in
the plan does not change that.

Return `result.work_items` as an array with one row per assessed WorkItem. Include its qualified
`work_item` identity, issued `planning_id` and `prerequisites` disposition.
When the selected bundle or Increment contains placeholders, include `result.needs_planning`.
Set `prerequisites` to `met` when the
relevant edges are all known met, `unmet` when a known unmet edge prevents the start, or
`unknown` when only incomplete evidence prevents a decision.

- The compact report sets `result.view` to `compact` and limits WorkItem rows to their identity,
  Planning ID and disposition. Scope coverage, top-level findings and placeholder rows use the
  same rules as in the full report.
- The single-WorkItem report sets `result.view` to `record` and gives the lookup outcome in
  `result.selection`. When the WorkItem resolves, give its `result.recorded_state`, or null when
  the state is unavailable. A Planned WorkItem receives the same detailed row as in the full
  report. The WorkItem report has no placeholder list.

A detailed row has a `reason` and `read`, an array of qualified record identities for further
investigation. An empty `read` means no additional read. Include structured `findings` for
satisfied paths, multiple path findings or supplied dispositions. Each finding gives `chain`, an
ordered array of edges, with `disposition` and `reason`, and includes `recorded_state`, a `read`
locator or separately attributed `observations` where applicable. A row without `findings`
instead has `chains`, which holds the chain of its only path or is empty when the row has no
reported path. A row carries its paths once, in `findings` or in `chains`.

Preserve paths for met, unmet and unknown dispositions, including when the same row has more than
one. Keep the finding for each of the WorkItem's own declared and inherited prerequisites. Report
each reached edge with supplied observations at least once; another path to it through a record the
row has already explained is dropped. Report every other prerequisite reached while explaining a
blocker once for each disposition and reason, through the first path found in depth-first order of
the recorded declarations. A target that is met through one path and unmet or unknown through
another keeps one path for each disposition. A row therefore grows with the records it reaches, not
with the number of paths between them, except that a record on a cycle is followed again when
different records of its cycle are above it. A delivered replacement has a qualified path and a
recorded `Done` finding. `result.findings` reports acquisition gaps and unusable supplied
dispositions, with a code, reason and the affected record, edge or observation when available. The
skill combines this result with observed assignments, holds, actual overlap and checkpoint
obligations to reach the availability judgment. To assess concurrent assignments, compare the
relevant declared scopes and verify the actual writes and live conflicts.
[Parallel write scopes](../../architecture/knowledge-model/planning-model.md#parallel-write-scopes)

In the shared fixture, naming depends on a draft naming contract. Serialization has no
prerequisite. An unrelated repair can also start. With the contract task `Planned`, naming's
prerequisite is unmet. With the contract task `Cancelled` and its disposition inaccessible, the
report shows unknown. When the disposition confirms that no contract was produced, it shows
unmet. When a replacement has delivered the contract and is named by the reconciled prerequisite
edge, it shows met. The combined check belongs to the parent Increment and waits on both
contributions. After they deliver, a pending combined check is actionable when it can run.
Mapping every terminal state to satisfaction would incorrectly release naming at cancellation.

### Availability regression checks

Use the report-export fixture for known unmet prerequisites and incomplete evidence. Run
`plan available` and the native reference against the same plan, scope, dispositions and checkpoint.
Compare with the expected answers and account for caller invocations, native processes, elapsed time
and remaining manual reads and interpretation.
The public availability tests are in `cli/tests/plan_available.rs`.
[Public interface checks](../runtime/cli.md#equivalent-inputs-and-reports)

- Use a consumer catalog with different bundle IDs and directories. Move the selected Increment
  and reconcile its references. Its issued ID must resolve to the new qualified path. A WorkItem ID
  in the same selector yields a wrong-type finding.
- Start with serialization eligible and naming and the combined check waiting. Cancel the unmet
  prerequisite, inspect how available evidence changes the disposition, then reconcile the edge
  to a `Done` replacement that supplies the needed outcome. Expect naming to be eligible when it
  meets all its prerequisites. Both report modes retain the qualified satisfied path even when
  other edges stay unmet or unknown.
- In Plan Work, check known prerequisite, hold and actual resource blockers alongside unknowns
  from missing records or live observations. Keep unaffected work from other waves or Increments
  visible. Two individually available items can need sequencing when their writes overlap.
- Once the contributions are delivered, identify any actionable integration or verification.
  Keep the Increment's overall result unknown when incomplete evidence prevents a disposition.
  Report it blocked only when every remaining required action has a known blocker.
- Generate single-bundle plans of a few hundred records with chained Increment prerequisites,
  Increment prerequisites that branch and rejoin, and WorkItems that depend on an earlier
  Increment. Expect `plan available`, `plan parallel` and Prepare Dispatch to finish within a
  few seconds in a release build, and each row to report a reached record once per disposition.
  In a plan with one path to each record, expect every path to be reported. Include `Done`,
  `Active` and `Cancelled` records, supplied dispositions, inherited prerequisites and an
  `--increment` run with a placeholder in the plan.
- Check that compact output gives the same dispositions, scope, top-level findings and
  placeholder results as full output on a mix of known, unknown and cyclic prerequisites. Compare
  a selected WorkItem's detail with the same row in the full report. Measure the full, compact
  and selected forms on a long chain. Use compact when assessment needs only dispositions and
  request the relevant WorkItem's detail for its prerequisite paths.

Exercise the user question through Plan Work on each receiving host and verify that Product and
Planning records are unchanged. Use shared native fixture observations for the record and dependency
checks when both hosts use the same definitions and reader.
[Plan Work delivery evidence](#plan-work-delivery-evidence)

## List parallel work

Run `centimane plan parallel` from the consumer checkout with the registered Planning bundle and the
number of free builder slots. Add an Increment's issued ID or exact current concept path to assess
its Planned WorkItems and those in its descendants. Omit `--increment` to assess the entire
Planning bundle. The assessment follows prerequisites and checks current writers across Increment
boundaries. Read the candidate scope in the report heading and examination coverage separately.
Use prerequisite outcomes and explicit scheduling decisions to establish start order.

```sh
centimane plan parallel --bundle-id invoice.planning --increment EXPORT --builders 3 \
  --execution-file ./execution.json
```

Supply current Orchestrator or contributor observations to assess confirmed batches. Omit
`--execution-file` to find conditional possibilities and the facts needed to confirm them. Inspect
candidate findings and reasons for omissions. The primary and each alternative are separate
choices for the same free slots. A declared overlap flags a pair whose actual writes, locations and
timing need to be checked before handoff.
[Parallel work contract](../../architecture/knowledge-model/planning-checks.md#parallel-work) ·
[Parallel regression checks](#parallel-regression-checks)

### Compare current execution evidence

Parallel listing and assignment preparation consume the same execution inputs. Use observations
that apply to the current records and comparison context.
[Current execution evidence contract](../../architecture/knowledge-model/planning-checks.md#current-execution-evidence) ·
[Assignment preparation](planning-commands.md#prepare-dispatch)

| Input | Meaning |
| --- | --- |
| `input.execution` absent | No current execution facts supplied. Report unresolved conditions alongside the recorded assessment. |
| `execution.evidence` | Evidence locator for the inventory and its declared coverage. Rows that come from this same observation can inherit it by omitting their own locator. |
| `execution.active_writers_complete` | Boolean assertion of whether the list covers relevant writers and reservations. Establish complete coverage with `true`, an explicit list and its shared inventory locator. |
| `execution.active_writers` | Array of rows with unique string `identity`, an optional overriding `evidence` locator, and optional `write_resources` array. Omitted writes are unassessed. An empty array records assessed read-only work. A complete empty inventory establishes absence for its evidenced context. |
| `execution.candidates` | Array of rows with a `work_item` selector and an optional overriding `evidence` locator. Optional fields are `assignment` (`unassigned` or `assigned`), `hold` (`clear` or `held`), and `scope` (`settled` or `unsettled`). Missing facts stay unknown. |

Pass `--execution-file` to `plan parallel` with one UTF-8 JSON object shaped as `input.execution`.
Pass the same file to `plan prepare-dispatch` while the observations still apply.
A row-specific locator supplies the source for that row. A row with no supplied locator can
inherit the applicable shared locator.

Resolve candidate selectors against the same Planning population as the batch. Compare active
writers using the [declared write scope comparison](#compare-declared-write-scopes). The default
comparison namespace is the Git root that owns the selected Planning bundle when available.
For a different repository, pass `--repository <path>` from the invocation directory or use
a `repository` scope entry in a compound request. Supply `input.resource_kinds` in that request
when a path classification affects the result. Use the compound request for dispatch preparation
when preserving an explicit repository scope. Pass observations that apply to the selected context.
The Parallel report returns the effective path in `result.comparison_repository`, with `null`
when the comparison repository is unknown.
[Split-repository example](../../../package/harness-src/resources/procedures/split-repository-example.md#compare-writes-in-the-code-repository)

Classify each discovered item as `ready` when all prerequisites and live conditions needed for
it to start are established, `blocked` when an established condition prevents a start, or
`unknown` when required facts are unavailable. Explain each using the source records, resource
matches or observations. An attributed `unsettled` scope blocks a start. An omitted write
declaration leaves the scope unassessed.

The request normalizer in `cli/src/plan_exchange.rs` validates the shared `ExecutionInput`.
`ExecutionEvidence` in `cli/src/plan_parallel.rs` resolves and attributes the observations, then
assesses current start conditions. Reuse both entry points for assignment preparation.

### Request, selection and result

Use wire operation `parallel-work` with the common request envelope. Set `input.builders` to a
positive integer representing the number of free slots. Set `input.alternatives` to a nonnegative
integer, default one. Zero suppresses alternatives. Select an optional Increment through
`input.increment`, use the existing `input.prerequisite_dispositions` and
`input.resource_kinds` shapes, and supply `input.execution` as needed. Derive candidate pairs
from the assessed WorkItems. A request has no `input.pairs`.
[Proposed command invocations](../runtime/cli.md#proposed-command-invocations)

Generate the confirmed group using individually ready items. Compare candidate pairs only as needed
and cache their findings within the invocation. Add an item only if it fits every member already
selected. A known possible overlap or unknown pair comparison excludes that pair. To help resolve
evidence gaps, use the same selection rule for a separate conditional group, allowing individually
unknown items whose recorded prerequisites are met and declared scopes are assessed. Exclude known
blockers and unresolved pair overlaps from that group. Emit a conditional group only when at least
one member still has an unresolved live condition and name the facts each member needs. When
Planning coverage is incomplete, retain established findings and show omissions. Offer a confirmed
group only for members whose prerequisites, identity, scopes and relevant execution evidence have
complete independent checks.

Order candidates by issued Planning ID, using ascending bytewise order and excluding unresolved
identities. The primary group greedily takes the first fitting candidates until it fills the
requested slots or exhausts the list. For alternatives, repeat with each omitted, individually ready
candidate that conflicts with a primary member as the first choice, followed by the same ordered
scan. Deduplicate member sets and stop after the requested alternatives or after visiting each seed
once. Apply the same builder limit to each batch. This enumerates at most one candidate batch per
seed. The conditional search skips groups that contain only ready items. Use its first qualifying
group as the conditional primary and apply the same limit to subsequent alternatives. A candidate
omitted solely for capacity does not seed an alternative. The project decides which work has
priority.

In `result`, include `selection` for an explicit Increment selector, requested `builders`,
`candidates` in Planning ID order, the primary `batch`, and `alternatives`. The `basis` string
explains how to interpret batch choices, wave numbers and declared overlaps. If a conditional group
exists, include `conditional_batch` and `conditional_alternatives`. Each candidate row has its
issued `planning_id`, current qualified `work_item` identity, `status`, and `findings` with
`reason` and any available `evidence` locators. The `prerequisites` finding carries the
WorkItem's [availability row](#availability-request-and-result) as its `detail`, and the text
view lists that row's chains and path findings. A row omitted from the confirmed batch also
has `primary_omission` with `reason` and one `kind` of `individual-status`, `conflict`,
`unresolved-comparison`, or `capacity`. When a conditional batch is present, an omitted eligible
member of the conditional pool also has `conditional_omission` with the relevant pair or capacity
finding. Pair findings name the other WorkItem and any determining resources. Each batch is an
ordered array of qualified identities.
The text heading names the selected Increment and its descendants or the entire registered
Planning bundle. When selection fails, it names the requested selector. The text view displays evidence coverage,
the same findings and basis, and explicit confirmed or conditional labels. Candidate wave numbers
give planning context. The usual report exit status applies to empty batches, blockers and unknowns.
The command neither assigns work nor reserves resources.
[Common request and result](../../architecture/coordination/cli-assessments.md#request-and-result)

### Invoice export example

For an invoice-export fixture in a consumer catalog, use three free slots. Let `EXPORT-1` and
`EXPORT-2` have no unmet prerequisites but both need `src/export/encoder.rs`. Let
`EXPORT-3` write only `src/export/metadata.rs`. All three are observed unassigned with clear
holds and settled scope. The primary group is `EXPORT-1` plus `EXPORT-3`, and the alternative
is `EXPORT-2` plus `EXPORT-3`. An answer that fills all three slots is incorrect. Change
`EXPORT-3` to omit its write scope and check that it is unknown. Give it an explicit empty scope
and check that it can rejoin. Then supply an observed active writer outside the selected Increment
holding the encoder path. Neither encoder item can start, while the read-only contribution stays
independently runnable. Omit the current execution evidence instead and check that the plain flag
form provides declared-scope suggestions and unknowns without claiming a confirmed group.

Save this request as `invoice-parallel.json` in the fixture's Git checkout. The locator names the
observed assignments, holds, settled scopes and writer inventory. Save the same `input.execution`
object by itself as `execution.json` for the flag form.

```json
{
  "operation": "parallel-work",
  "scope": [{ "bundle": "invoice.planning" }],
  "input": {
    "increment": { "bundle": "invoice.planning", "planning_id": "EXPORT" },
    "builders": 3,
    "alternatives": 1,
    "execution": {
      "evidence": "execution-observations.md#export",
      "active_writers_complete": true,
      "active_writers": [],
      "candidates": [
        {
          "work_item": { "bundle": "invoice.planning", "planning_id": "EXPORT-1" },
          "assignment": "unassigned",
          "hold": "clear",
          "scope": "settled"
        },
        {
          "work_item": { "bundle": "invoice.planning", "planning_id": "EXPORT-2" },
          "assignment": "unassigned",
          "hold": "clear",
          "scope": "settled"
        },
        {
          "work_item": { "bundle": "invoice.planning", "planning_id": "EXPORT-3" },
          "assignment": "unassigned",
          "hold": "clear",
          "scope": "settled"
        }
      ]
    }
  }
}
```

Run the saved request in both output modes. The flag form with the observation file supplies the
same inputs.

```sh
centimane plan parallel --request ./invoice-parallel.json
centimane plan parallel --request ./invoice-parallel.json --json
centimane plan parallel --bundle-id invoice.planning --increment EXPORT --builders 3 \
  --execution-file ./execution.json --json
```

The report starts with
`Parallel work for Increment EXPORT and its descendants (3 free slots)` and includes these batch
lines.

```text
Confirmed: EXPORT-1, EXPORT-3
Alternative: EXPORT-2, EXPORT-3
```

Choose between the two batches for the same slots. Read the row for `EXPORT-2` to find the encoder
conflict with `EXPORT-1`. In JSON, the row and
first alternative identify `EXPORT-2` by its current qualified path. For example, a moved record
can have identity
`{ "bundle": "invoice.planning", "id": "/increments/export/tasks/EXPORT-2-preview" }`.

Omit the observation file and pass zero alternatives to see what the recorded evidence supplies.

```sh
centimane plan parallel --bundle-id invoice.planning --increment EXPORT --builders 3 --alternatives 0
```

The report shows no confirmed batch and gives `EXPORT-1` and `EXPORT-3` in the conditional
group. Read the pending live checks on each row and the encoder conflict on the conditional
omission of `EXPORT-2`.

### Native reference and comparison

Use the [native availability reference](#native-reference-for-prerequisite-inputs) and the same
execution observations to inspect the facts behind the batches. Join the recorded results by
qualified identity, follow prerequisites across Increments, and compare the declared writes in
the observed repository context. Keep confirmed findings and unresolved facts visible.

The invoice comparison ran each workflow 15 times against each of twelve isolated snapshots. Both
supported the expected decisions with one caller invocation. Native OKF made one call, with
per-snapshot command medians around 7 ms. Centimane made six OKF calls, with medians around 51 ms.
Centimane integrated the repeated prerequisite, live-observation and pair comparisons into
attributed candidate and batch findings. The comparison did not measure human time. Both paths rely
on the caller for current execution observations and the final assignment decision.

### Parallel regression checks

Replay the [invoice export example](#invoice-export-example) through the public command in a
consumer catalog, both across the whole bundle and with a nested Increment selected by its issued
ID. Include ready candidates in different waves and Increments, a prerequisite outside the selection
and a known hold. Shuffle the input rows and expect the same primary and alternative batches. With
one free slot, every batch has at most one WorkItem. Zero alternatives suppresses that list.

Repeat with the active encoder writer outside the selected scope, incomplete writer coverage, and
the third contribution's scope omitted or explicitly empty. Look for a known conflict, uncertainty,
and independent read-only work respectively where the evidence supports each. Preserve known
conflicts when other acquisition is incomplete. Distinguish a fully examined empty selection from an
unresolved selector. With recorded facts alone, name the observations needed before handoff.

Use equivalent flag and JSON requests and compare text and JSON reports with adequate and incomplete
evidence. Supply the same execution file to Parallel and Prepare dispatch. Check inherited and
row-specific evidence attribution and the applicable readiness limits in both. In Prepare dispatch,
known overlap blocks the joint result and missing pair evidence leaves it unknown. Independently
ready items retain context in both cases. Verify that the commands preserve authored records,
assignments and reservations. Compare the native and Centimane paths with the same inputs, including
preparation, repeated comparisons and missed or incorrect choices.
The public parallel tests are in `cli/tests/plan_parallel.rs`.
[Public interface checks](../runtime/cli.md#equivalent-inputs-and-reports)

## Planning graph for assessments

Build the normalized input once for availability, parallel listing, assignment preparation and
structural checks. These operations consume the same record collection and typed edges. Attribution uses the same
identity and edge shape with an explicitly selected Product scope. Use the
[prototype exchange](../../architecture/coordination/cli-assessments.md#prototype-exchange).

Each record contains its qualified identity and concept type. Preserve its issued Planning ID,
recorded state, wave and declared write scope when available. Represent ownership by the
recorded `part-of` edge from child to parent and explicit execution dependency by the
`depends-on` edge from dependent to prerequisite. Build lookup indexes by qualified identity
and by issued Planning ID. Reconcile projected `parent` and `depends_on` declarations with native
relationship evidence. Verify that the native edge and its typed relationship agree on their
canonical source and target identities. A localized contradiction makes that edge unresolved.
Carry its source, target and evidence limit into the response and keep independently verified
relationships. If the contradiction makes the affected source unverifiable, report that scope
as incomplete. The assessor derives completion edges
from Increment to members as needed and retains native edge orientation for evidence. Defer prose-dependent outcomes and checkpoint interpretation to the skill.

Use these reads to start the report-export fixture. Read relevant bodies separately where an outcome
or disposition affects interpretation.

```sh
okf --bundle-id planning.main search --facet-filter 'type in ["WorkItem", "Increment"]' \
  --project '$id' --project '$bundle' --project type --project planning_id --project state \
  --project wave --project write_resources --project parent --project depends_on --full-scan --json
okf --bundle-id planning.main graph --kind part-of --kind depends-on --json
```

Check the selected scope and completion for both responses. Inspect the status of individual
relationship edges as well. Native OKF 0.6.11 can return a typed `depends-on` edge with a
`missing-target` status while reporting a complete relationship scan and delivery. The declaration
was observed, and the prerequisite outcome remains unknown. Use a stable fixture or pinned revision
in a comparison. If multiple working-tree reads cannot establish one coherent snapshot, mark the
affected scope incomplete. Keep retrieval, normalization and assessment separate. One owner supplies
the shared reader to the operation implementers, who can exercise their computations first with the
same normalized records and edge fixtures.

### Resolve record selectors

Resolve caller-supplied Planning IDs in the selected canonical Planning bundle after acquiring its
WorkItem and Increment identities. Search both types before restricting the result to the type or
Increment scope the operation requires. Native reads continue to use the resolved current concept
path. For a direct OKF comparison, look up the requested value in the selected catalog.

```sh
okf --bundle-id "$planning_bundle" search --facet-filter 'type in ["WorkItem", "Increment"]' \
  --field "planning_id=$planning_id" --project '$id' --project '$bundle' --project type \
  --project planning_id --full-scan --json
```

For a Planning ID selector, check examination, matching and delivery completeness before choosing
a single WorkItem or Increment. For an exact path, a verified projection or native exact read
can establish the record and type independently of incomplete population enumeration. Report
traversal coverage separately. Use the current `parent` for membership after reparenting. Keep known duplicate
matches, a complete absence, a wrong type and an unresolved lookup distinguishable. For an
unresolved root, return the selection finding without traversing guessed paths. For unresolved
pair or disposition selectors, attach the finding to the affected input and preserve independent
results. Use qualified concept paths in graph edges and evidence findings. Include the issued
Planning ID where the operation reports a selected record.
[Planning record identity](../../architecture/knowledge-model/planning-identity.md#selection-by-planning-id) ·
[CLI selectors](../../architecture/coordination/cli-assessments.md#planning-record-selectors)

For a human lookup in a bundle with the `planning-review` view, use the same filter and the
view to display the stable ID, current path, type, state and parent alongside the title.

```sh
okf --bundle-id "$planning_bundle" search --facet-filter 'type in ["WorkItem", "Increment"]' \
  --field "planning_id=$planning_id" --view planning-review --full-scan
```

Use the consumer project's registered bundle IDs from its OKF catalog. An isolated consumer catalog
can use different Planning and Product IDs and directory names. These Planning reads need the
selected catalog and any requested Git inputs. Host discovery and a Centimane render configuration
play no part in Planning selection.

### Native reader and identity ownership

One shared reader owns Planning ID resolution, native OKF subprocesses, scope verification and
normalization in `cli/src/plan_read.rs`. The availability path starts at `read_graph` and passes
the normalized graph and its coverage to `cli/src/plan_available.rs`. Follow the framing checks in
`Catalog::run` in `cli/src/assets.rs` for UTF-8 NDJSON, operation name, stream
version, terminal record and process status. That renderer method assumes complete content and
uses renderer scratch and catalog setup. The Planning adapter can use the same framing practices
with operation-specific coverage rules and the consumer's catalog as selected by native OKF from
the invocation directory. There is no harness configuration prerequisite.

Pass native OKF options, selectors and JSON through `Command` argument values. For a registered
bundle ID beginning with a hyphen, pass `--bundle-id=<bundle>` as one argument so OKF treats
the ID as the option value. Apply this to both Planning and reading bundles.
For working-tree acquisitions keep each bundle's `bundle-selection.token` and
guarded `baseline.base_digest` request-local. Bind reads and both digest calls to that selection.
Verified identity, body and Product payloads feed the operation. A native search must report the
selected bundle in its scope, verified examination, matching and delivery, complete scan and all
requested matches delivered before it can establish uniqueness or absence. Check both the query
summary and trailer. A visible collision survives incomplete coverage if its read baseline
verifies. Otherwise distinguish one or zero matches under incomplete scope from a known unique
or absent ID. Later operations use the same reader and selector behavior.
[Resolve record selectors](#resolve-record-selectors) ·
[Read baseline and immutable sources](work-item-context.md#verify-the-read-baseline)

Validate a supported Planning selection with its declared `WorkItem` and `Increment` types
and the values the operation consumes. Native `ontology list --json` supplies type presence.
Use the canonical field and relationship meanings for consumed data. Display views, saved queries,
local directories and reusable type aliases are project choices. An unsupported bundle or meaning
limits the affected result. Use a complete exact-ID query across both types or an index built
from the complete selected Planning population. Resolve an exact path through native lookup and
check its observed type. Read the selected WorkItem's frontmatter projection and body under
the same baseline because native `show` selects `--project` or `--body` per invocation.
Use the typed prerequisite references and observe their state in the same Planning baseline.
Keep references to governing Specifications in the brief. Acquire textual passages from the exact
qualified reading locators, with a separate source bracket for each new working-tree bundle.

Native OKF 0.6.11 reports a successful exact heading through a `section` payload with `id`,
`path`, and `text`, complete examination and delivery, and partial overall content with the
sole reason `section-only`. Accept that exact observed payload after checking its identity,
path and baseline. For a whole body require a matching `body` payload and complete content.
A truncated stream, unexpected payload identity, or mismatched scope cannot substantiate
the affected selection. When a successful report is possible, qualify the gap at its source.
An invocation or protocol failure that prevents the operation from establishing any bounded
report uses the shared execution-failure path.
[Context acquisition and report](work-item-context.md#request-and-retrieval)

Use the temporary tree, binary invocation and OKF interposition patterns in
`cli/tests/render.rs` in the unit tests at `cli/src/plan_read/tests.rs`. Test exact lookup from a
nested invocation directory inside an isolated consumer, with two plans using one ID and at least
two knowledge bundles. Rename one WorkItem and confirm its ID reports the new current path.
Inject incomplete search coverage with one apparent match and confirm selection stays
unresolved. Change selected bytes between opening and closing baselines. The affected
working-tree contents must be withheld, and a separately verified Product bundle can still supply
its passage when the Planning baseline holds. A successful native process exit or two identical
bundle IDs alone cannot establish any of these observations. The renderer's tests remain
the reference for a fake OKF executable and exit handling, and the planning fixture exercises
native report shapes under the Planning contract.

## Check plan structure

Use `centimane plan check` from the consumer checkout before handing off a candidate plan. Select the
registered Planning bundle. Add the Increment's issued ID or exact current concept path to check
its affected closure. Omit `--increment` to check the selected bundle. To review proposed edits,
run from an isolated consumer snapshot with the same Planning registration and paths as the
candidate.

```sh
centimane plan check --bundle-id invoice.planning --increment EXPORT
```

Read the selection and coverage before relying on an empty result. The Increment selection follows
verified member outcomes and explicit prerequisites, including those outside the selected Increment,
and retains owning Increments for context. The duplicate ID check uses the full selected Planning
population even when the closure is narrower. Wave groups identify the current owning Increment.
Resolve reported gaps before relying on the affected part of the plan.

In the invoice fixture, `EXPORT-2` has moved under `EXPORT-API`. It waits on `SETTLEMENT`,
which needs `SETTLEMENT-1`'s outcome. `SETTLEMENT-1` waits on `EXPORT-API`, which needs
`EXPORT-2`'s outcome. The report gives a closed execution path with the current qualified
identities. Read by Planning ID, the witness is as follows.

```text
EXPORT-2      depends-on             SETTLEMENT
SETTLEMENT    needs-member-outcome   SETTLEMENT-1
SETTLEMENT-1  depends-on             EXPORT-API
EXPORT-API    needs-member-outcome   EXPORT-2
```

An Increment's prerequisites gate every member under it, so the check also follows each
inherited prerequisite as a step from the member: its `part-of` path to the declaring Increment
followed by that Increment's `depends-on` edge. If `EXPORT-API` declared `EXPORT-2` as a
prerequisite, its own member would wait on itself.

```text
EXPORT-2      part-of                EXPORT-API
EXPORT-API    depends-on             EXPORT-2
```

Cycle paths cover every step that lies on a cycle among the examined records. The check groups
the records into strongly connected components of these steps, so a step lies on a cycle when its
source and target share a component, or when it leads from a record to itself. It takes those steps
by the length of the shortest cycle through them, then by record order and step order. Direct
steps follow record order, and inherited steps follow the order of the declaring `depends_on`.
Each step that no earlier path contains adds a path: the step followed by the shortest return path
to its source, the first that a breadth-first search in that order finds. Each path is a simple
cycle of steps, although an inherited step's `part-of` edges can pass a record that the path also
visits. A component that forms one simple cycle gives exactly that cycle. Which cycles are listed
and how many can still depend on record order when several equally short cycles cover the same
steps. The steps covered do not. Ordering the steps costs a breadth-first search per record of a
cycle component, which is negligible below a few thousand records in one component. A path starts
at the step that leaves the least record through a `depends-on` edge, or at the least record when
no step ends in one, and paths are sorted. For example, when two WorkItems wait on each other and
the first also waits on a third WorkItem that waits on the second, the report gives both the
two-record and the three-record cycle. Add reports the same paths in its `planning-cycle` findings
and Depend in its `existing-cycle` warnings.

The `needs-member-outcome` edges reverse verified parent relationships for the completion
analysis. Check the owning checkpoints, required outcomes, and authorized dispositions behind
these edges. For example, the structural cycle is visible even when `SETTLEMENT-1` is Cancelled
and its outcome disposition still needs review. A separate unresolved prerequisite may make the
report incomplete while this closed path remains established.
[Structural checks contract](../../architecture/knowledge-model/planning-checks.md#structural-checks) ·
[Structural regression checks](#structural-regression-checks)

### Structural check request and result

The wire operation is `plan-structure`. The flag example above has the same input as this JSON
request.

```sh
centimane plan check --request - --json <<'JSON'
{
  "operation": "plan-structure",
  "scope": [{ "bundle": "invoice.planning" }],
  "input": {
    "increment": { "bundle": "invoice.planning", "planning_id": "EXPORT" }
  }
}
JSON
```

Either input form accepts `--json`. The report gives selection, coverage, cycle paths, collisions,
wave groups, selected overlap rows and any acquisition findings. It reports the effective path
in `result.comparison_repository`, with `null` when the comparison repository is unspecified.
Cycle rows identify `containment` or `execution`. Each `path` is a list of edges with qualified
`from` and `to`
identities and a `kind`. For an execution finding, check the reported `assumptions` before making
a readiness decision. The assessment leaves candidate and authored records intact.
The structural assessment and write comparison are in `cli/src/plan_check.rs`.
[Command inputs and reports](../runtime/cli.md#equivalent-inputs-and-reports)

### Compare declared write scopes

For structural pair checks, supply `input.pairs` as a list of objects with `left` and `right`
WorkItem selectors. Omit the list to skip overlap assessment. For Check, `--repository <path>`
selects the repository in the flag form. Use the compound request for pair comparisons, with a
`repository` scope entry for the common repository-relative namespace and `input.resource_kinds`
for the relevant resources. The command interprets relative repository paths from the invocation
directory. Omit the repository to leave the comparison namespace unspecified. Each classification
gives the declared resource, a kind of `file`, `directory`, or `shared`, and an evidence locator.
An assignment can classify an output
directory that will be created later. The same declared overlap rule covers component-equivalent
paths and strict containment.

Save this request as `structure-pair.json` to check the selected Increment and compare the
assigned scopes of `EXPORT-2` and `SETTLEMENT-1` in the invoice fixture.

```json
{
  "operation": "plan-structure",
  "scope": [{ "bundle": "invoice.planning" }, { "repository": "./invoice-app" }],
  "input": {
    "increment": { "bundle": "invoice.planning", "planning_id": "EXPORT" },
    "pairs": [
      {
        "left": { "bundle": "invoice.planning", "planning_id": "EXPORT-2" },
        "right": { "bundle": "invoice.planning", "planning_id": "SETTLEMENT-1" }
      }
    ],
    "resource_kinds": [
      { "resource": "src/export", "kind": "directory", "evidence": "fixture write-scope observation" },
      {
        "resource": "src/export/serialize.rs",
        "kind": "file",
        "evidence": "fixture write-scope observation"
      },
      { "resource": "queue", "kind": "shared", "evidence": "fixture write-scope observation" }
    ]
  }
}
```

```sh
centimane plan check --request ./structure-pair.json
centimane plan check --request ./structure-pair.json --json
```

In `result.overlaps`, each pair has its `left` and `right` selection findings and a `status`.
For a resolved WorkItem, the selection's `write_scope` includes its status. A `declared` scope
includes the original `resources` array, including `[]` for an explicit empty declaration.
An `omitted` or `unavailable` scope gives a reason for the absent or unusable field. A selection
that could not resolve to a WorkItem has no `write_scope`. The other side still reports any
observed scope.

`possible-overlap` identifies at least one known match. `unknown` identifies a comparison that
cannot be resolved. `no-declared-overlap` gives a reason distinguishing a complete comparison
with no match from an explicitly empty declaration. The report retains unknowns that could
affect a pair even when another match already establishes possible overlap. The `matches`,
`unknowns`, and `exclusions` arrays give reasons and the available evidence. An exclusion can
show why a plausible path comparison found no overlap, such as a consistent shared
classification or a potential ancestor classified as a file.

The report's `basis` describes its limits. Confirm actual writes, applicable outcomes, and
current execution evidence before making start or compatibility decisions.
[Declared write overlap contract](../../architecture/knowledge-model/planning-checks.md#declared-write-overlap)

In the fixture, the two scopes share the resource `queue` and the classified directory
`src/export` contains `src/export/serialize.rs`. Comparing the directory with `src/exporter.rs`
shows no declared overlap. Add a second classification of `src/export/serialize.rs` as a
directory while keeping the file observation. The report retains the containment match and
attributes the descendant kind conflict to both observations. Withholding the ancestor
directory classification leaves containment unknown and preserves the known `queue` match.
A nonempty declaration paired with an omitted scope is unknown. With both WorkItems selected,
an explicit empty declaration establishes no declared overlap even when the other scope
is unassessed.

A complete zero-match ID lookup yields `not-found` in the affected pair selection. An incomplete
lookup without enough evidence to select a unique record can yield `unresolved`. If another
`EXPORT-2` appears outside `EXPORT`, the command reports both records in collision and that ID
selector is ambiguous. When either selection cannot identify the requested WorkItem, the pair
comparison is unknown.

| Evidence for `outputs/csv` and `./outputs/csv/` | Pair result |
| --- | --- |
| Both are directories in the same repository namespace. | `possible-overlap` with the two original values and the shared path basis. |
| Both are paths, with conflicting file and directory observations in the same namespace. | `possible-overlap` with the kind conflict also reported. |
| The namespace or a needed classification is absent. | `unknown` with the missing evidence. |
| One spelling has contradictory shared and path classifications. | `unknown` with the conflicting evidence, unless the other is consistently shared. |
| One spelling is consistently shared. | `no-declared-overlap` for these distinct values. |

The same exact declared value on both sides yields `possible-overlap` independently of these
path comparisons. Exercise Check with an explicit `input.pairs` selection, Parallel with two free
slots, and Prepare dispatch with the same independently ready WorkItems. When both declare
`okf://product.main/specifications/report-export`, all three commands report a possible overlap
without supplied path classifications or a repository namespace. The overlapping pair cannot form
a confirmed parallel batch or jointly ready dispatch. Use
`okf://product.main/specifications/report-export/format` in the second WorkItem to check that
concept ID prefixes do not produce containment. Include an agreed shared resource with the same
name on both sides to exercise exact comparison for that declaration too.

### Native reference for structural inputs

Use native OKF to inspect authoring findings and the typed relationships behind a result.
Run these from the same candidate snapshot and select the same Planning bundle. The
[full Planning projection](#planning-graph-for-assessments) supplies current IDs, owners, waves,
and declared write scopes.

```sh
okf --bundle-id invoice.planning lint --fail-on never --json
okf --bundle-id invoice.planning graph --kind part-of --kind depends-on --json
```

Check the examined scope, scan and delivery summaries, and individual edge statuses. These reads
supply evidence for manual plan review when the installed Centimane lacks `plan check`. To reconstruct
an execution witness, join records by qualified identity, follow explicit prerequisites, and
reverse verified membership as required outcomes. Check closure by matching the last edge's
target to the first edge's source. Compare selected declared write scopes using the same
classified resources and repository namespace.

### Structural comparison

The invoice comparison used six isolated candidate snapshots and ran each path 15 times per
snapshot. Native lint with a projected search and typed expansions took two caller invocations and
two OKF calls per case. Per-case medians ranged from 16.22 to 17.32 ms. Using separate lint, search,
and graph calls took three invocations and three OKF calls, with medians from 23.10 to 24.25 ms. The
Centimane prototype used one caller invocation and six OKF calls, with medians from 44.88 to 46.58
ms.

Both paths supplied attributable evidence for the same structural decisions. Native review required
joining projections to relationships, reversing membership to reconstruct closed witnesses,
separating bundle-wide identities from closure membership, grouping waves by current parent, and
joining selected pairs to their write scopes and classifications. The command automates those
repeated steps and reports the underlying identities and evidence limits.

### Structural regression checks

Check a valid nested plan and a WorkItem that waits on an Increment that needs its outcome. Use the
cross-Increment witness above to check that both output modes report a closed path and distinguish
explicit prerequisites from derived completion edges. Give a WorkItem an unresolved parent or
prerequisite and check that incomplete coverage remains visible alongside established findings.
Check that every cycle step is reported for a cycle through records of another cycle, a chord that
closes a shorter cycle, two disjoint cycles and overlapping cycles through membership and inherited
Increment prerequisites. For these shapes, permuting the record IDs gives the same paths apart from
names, and repeated runs give identical output.

Move a WorkItem and select it for a pair by its issued ID. Expect its current qualified path and
wave under its current `parent`, even when another Increment has the same wave number. Introduce a
duplicate ID elsewhere in the bundle. An Increment closure containing only one of the two matches
still yields an ambiguous ID lookup. Distinguish a complete zero-match lookup from zero or one
observed matches without complete coverage.

Use the [write scope examples](#compare-declared-write-scopes) for exact shared values, normalized
same-directory paths, classified containment, a similarly named sibling, omitted and empty scopes,
missing namespace and conflicting classifications. Check that withholding ancestor classification
leaves containment unknown. When the ancestor is a directory, conflicting file and directory
evidence for the descendant preserves the match and attributes the kind conflict. Compare native
lint and graph review with the command using the same proposed snapshot and normalized record
inputs. Check both paths for correctness, evidence attribution and repeated effort through a plan
review. Confirm the assessment did not change the records.
The public structural tests are in `cli/tests/plan_structure.rs` and
`cli/tests/plan_check_cycles.rs`.
[Public interface checks](../runtime/cli.md#equivalent-inputs-and-reports)

## Create records for dependent work

The Planner authors work in the selected canonical Planning bundle. Preview with `centimane plan add`,
then apply the selected ID and the original preview base. Read back the new record and its
reservation through native OKF. Inspect both changes before Git publication. Establish the
reservation first if the bundle has never used this allocator.
[Native establishment and issuance](planning-workflow.md#establish-the-reservation-and-issue-through-native-okf) ·
[Add flag and JSON examples](planning-commands.md#preview-and-add-the-contributions)

In this example, one Builder prepares a candidate for a skill correction and another Builder checks
the selected host outputs and prepares their changes. Both contributions serve one combined
checkpoint. The Planner can reuse a suitable existing Increment or create one for this outcome.
The Builders use the selected host output walkthrough for the render, comparison and application.
[Host output command walkthrough](../runtime/selected-host-output-updates.md#command-walkthrough)

These commands use illustrative names and paths in a plan with an established reservation and
unused `SKILL-REFRESH` ID. Save the three authorized briefs as `increment-brief.md`,
`prepare-brief.md` and `check-brief.md`. The Increment brief describes the two contributions and
their integration handoff. The preparation brief names the skill source and render check.
The checking brief asks the second Builder to compare the candidate with the selected
repository destinations and inspect the resulting diff.

Check the supplied checkpoint and inspect the Increment preview for its proposed identity, path,
state and guard. Apply the same inputs with the preview's unmodified guard. If both contributions
must wait on the same earlier outcome, add `--depends-on` with that record to the Increment
instead of to each WorkItem. Its members, including ones added later, inherit it.

```sh
centimane plan add --bundle-id planning.main --kind increment --planning-id SKILL-REFRESH \
  --title 'Deliver corrected host skill outputs' --slug host-skill-refresh \
  --outcome 'Deliver the correction and selected host outputs in the local diff' \
  --integration-check 'Compare the selected outputs to a fresh render' \
  --body-file increment-brief.md --dry-run --json > increment-preview.json
record_base=$(jq -er '.result.base | strings' increment-preview.json)
centimane plan add --bundle-id planning.main --kind increment --planning-id SKILL-REFRESH \
  --title 'Deliver corrected host skill outputs' --slug host-skill-refresh \
  --outcome 'Deliver the correction and selected host outputs in the local diff' \
  --integration-check 'Compare the selected outputs to a fresh render' \
  --body-file increment-brief.md --expect "$record_base"
okf --bundle-id planning.main show increments/host-skill-refresh
okf --bundle-id planning.main show identity-reservations
```

After the Increment is established, preview the first WorkItem. On this unused prefix its
proposed ID is `SKILL-REFRESH-1`. Inspect the preview before applying.

```sh
centimane plan add --bundle-id planning.main --kind work-item --parent SKILL-REFRESH \
  --title 'Prepare host skill candidate' --slug prepare-host-skill-candidate \
  --write-resource package/harness-src/skills/survey.md --body-file prepare-brief.md \
  --dry-run --json > prepare-preview.json
record_base=$(jq -er '.result.base | strings' prepare-preview.json)
centimane plan add --bundle-id planning.main --kind work-item --parent SKILL-REFRESH \
  --planning-id SKILL-REFRESH-1 --title 'Prepare host skill candidate' \
  --slug prepare-host-skill-candidate --write-resource package/harness-src/skills/survey.md \
  --body-file prepare-brief.md --expect "$record_base"
okf --bundle-id planning.main show \
  increments/host-skill-refresh/tasks/SKILL-REFRESH-1-prepare-host-skill-candidate
okf --bundle-id planning.main show identity-reservations
```

Preview the checking WorkItem the same way with slug `check-host-skill-candidate`, its own title
and brief, `--depends-on SKILL-REFRESH-1` and a `--write-resource` for each of
`.agents/skills/survey/` and `.claude/skills/survey/`. Apply the proposed ID with that preview's
guard. Read the result and the advanced counter, then discover the two WorkItems by their owning
Increment.

```sh
increment=increments/host-skill-refresh
prepare="$increment/tasks/SKILL-REFRESH-1-prepare-host-skill-candidate"
check="$increment/tasks/SKILL-REFRESH-2-check-host-skill-candidate"
okf --bundle-id planning.main backlinks "$increment" \
  --kind part-of --related-type WorkItem --full-scan
```

`parent` determines membership. The backlinks query lists the Increment's WorkItems. Omit the
`--related-type WorkItem` filter to include child Increments. Those direct members supply the
contributions assessed by the checkpoint. The checking item's `depends_on` names the work it
needs before starting. Update `state` as work progresses and describe assignments, progress and
outcomes in the body.
[Planning record identity](../../architecture/knowledge-model/planning-identity.md)

For work planned in parallel, set the same numeric `wave` on WorkItems with the same current
parent. Use `--wave 1` or JSON `input.wave` set to `1` when creating a WorkItem with Add. For an
existing record, use native `okf edit --set-yaml 'wave=1'`. Query the parent and wave together to
distinguish it from wave 1 of another Increment.

```sh
okf --bundle-id planning.main search --preset work-items --full-scan \
  --field "parent=/$increment" --field wave=1
```

When the Planner assesses a contribution as `Medium`, set JSON `input.complexity` to `Medium`
when creating it with Add. For an existing record, use native `okf edit --set complexity=Medium`.
Use `--field complexity=Medium` with the `work-items` preset to find those assessed records.
[WorkItem complexity](../../architecture/knowledge-model/planning-model.md#workitem-complexity)

The two items in this walkthrough are sequential because the checker needs the prepared
candidate. Their `write_resources` record the expected writes. When planning simultaneous work
also check expected writes of items from other Increments. Omitted write scopes are unassessed.
Use `write_resources: []` for read-only work.
[Parallel write scopes](../../architecture/knowledge-model/planning-model.md#parallel-write-scopes)

Update the affected navigation indexes when creating files. Use the native directory view to see
current or synthesized entries. Preserve existing index prose and entries when adding new links.

```sh
okf --bundle-id planning.main browse
okf --bundle-id planning.main browse --directory /increments
okf --bundle-id planning.main browse --directory "/$increment/tasks"
```

### Establish the reservation and issue through native OKF

For a genuinely new empty Planning bundle, create `/identity-reservations` with both
`increment_ids: []` and `work_item_counters: []`. An existing bundle needs an inventory of
Increment IDs and original WorkItem prefix bounds that still require reservation. Start with a
complete native read across the selected bundle. Reconcile live records, prior paths, retired
records and branches that issued IDs in the same canonical bundle with established releases.
Check recoverable Git revisions, prior allocator state and provenance for imported or
uncommitted issues. Resolve unknown coverage and pending native changes before creating or
replacing a reservation. An older snapshot alone cannot establish current reservation coverage.
Both arrays can become empty through eligible milestone retirement.
[Reservation requirements](planning-commands.md#preserve-issued-ids)

For example, preview a native version 1 changeset like this one for a new empty plan.

```json
{
  "version": 1,
  "operations": [
    {
      "op": "create",
      "path": "identity-reservations.md",
      "frontmatter": {
        "type": "PlanningIdentityReservations",
        "title": "Planning identity reservations",
        "description": "Keep issued Planning IDs and counter bounds until eligible milestone retirement.",
        "increment_ids": [],
        "work_item_counters": []
      },
      "body": "# Planning identity reservations\n"
    }
  ]
}
```

Use the same checked native preview and apply for initialization, reconciliation and issuance.
Start by acquiring the scoped native digest before reading Planning inputs. Include every
registered bundle required by existing and proposed typed references using `--scope-bundle`
for digest, plan and apply. The following commands show a plan with no cross-bundle typed
references. Keep the document in `proposed.json` and inspect the complete preview. Apply after
checking that its base matches the digest used to prepare the document.

```sh
okf --bundle-id planning.main changeset digest --json > planning-digest.ndjson
# Read Planning and prepare proposed.json for this baseline.
okf --bundle-id planning.main changeset plan --require-ontology-gate \
  --from @proposed.json --json > planning-preview.ndjson
expected=$(jq -er 'select(.kind == "baseline") | .base_digest' planning-digest.ndjson)
preview=$(jq -er 'select(.kind == "changeset-summary") | .base_digest' planning-preview.ndjson)
test "$expected" = "$preview" &&
  okf --bundle-id planning.main changeset apply --require-ontology-gate \
    --expect "$preview" --from @proposed.json --json
okf --bundle-id planning.main show identity-reservations
```

For issuance, put a `create` for the new WorkItem or Increment and an `edit` for the existing
`/identity-reservations` concept in one document. Add the new Increment ID to `increment_ids`
or advance the relevant `work_item_counters` row. Keep prior entries and check the parent,
prerequisites and typed references. Read both records after publication. On stale rejection,
reconcile actual records before obtaining another guard. On unresolved publication, inspect
and recover the selected bundle's native transaction before repeating an effect.
[Storage and native reference](planning-commands.md#storage-and-native-reference)

### Record enough detail to implement and reproduce

The following hypothetical records use the shared mode-only comparison fixture. Use the actual
paths, invocation, observations and owners when recording real work.
[Selected host output comparison design](../runtime/selected-host-output-updates.md#proposed-read-only-comparison)

| Record | Detail the next reader needs |
| --- | --- |
| WorkItem for the comparison | Own the disposition check. Start at the selected-output comparison of the live file, prior candidate and intended candidate. Consume the two renders from the fixture contribution. Compare `.agents/skills/project-test/scripts/check.dat` with identical bytes in all three inputs. Live and prior are `0644` and intended is `0755`. Expect `matches-baseline`. A byte-only comparison incorrectly returns `already-current`. Link the governing comparison contract and the fixture. Record this contribution's implementation and test scope. |
| Increment for the joined comparison | Supply both renders and run the comparison against the isolated checkout through the agreed entry. For the selected path, the checkpoint expects `matches-baseline` initially and `already-current` only after setting the fixture's live mode to `0755`. Verify that each assessment leaves the fixture state unchanged. Identify who combines the contributions when the integrator needs a handoff. Report the observed results in the Increment body. |
| Defect if the check fails | Record which candidate and environment produced `already-current` for the initial `0644` live file, the expected `matches-baseline` and its Contract section, and the input paths, modes and invocation that reproduce it. Keep any proposed cause separate from the evidence. Link this observation from a follow-up WorkItem if the correction needs coordination. For a verified resolution, record the candidate and the rerun that distinguishes the corrected result from the original failure. |

[Selected host output comparison contract](../../architecture/assets/inspection.md#selected-output-comparison) ·
[Defects](../../architecture/knowledge-model/feedback.md#defects)

The check, fixture and disposition rule remain useful after these records are removed. Keep the
rule in the Contract and maintain the actual reusable code and test entry points in the Technical
Design. The implementer reports discoveries and supporting observations at handoff. The Architect
reconciles technical meaning and reusable implementation anchors. When user-facing behavior
changes, the Analyst owns that definition. Keep the observed delivery and resolution in the
Planning records and use the existing reconciliation rules before their removal.
[Change reconciliation](../../architecture/coordination/knowledge-lifecycle.md#reconciling-a-workitem-outcome)

## Link existing Product scope

When there is a Product Specification for the change, use a qualified reference. For example,
with an existing `specifications/host-skill-refresh` in the registered Product bundle, the Planner
can select it for the Increment and link the preparation WorkItem's contribution.

```sh
specification=okf://product.main/specifications/host-skill-refresh
okf --bundle-id planning.main edit "$increment" --add "specifications=$specification"
okf --bundle-id planning.main edit "$prepare" --add "specifications=$specification"
okf --bundle-id planning.main lint --scope-bundle product.main
```

The WorkItem body identifies the assigned portion and its checks. The Increment's checkpoint gives
the intended combined outcome and integration check. Use the registered IDs and current paths from
the actual catalog. When the ontology write gate applies, use `okf changeset plan` and
`okf changeset apply` with `--scope-bundle` for the Product bundle.

## Assign, hand off and resume

From the consumer project, use `centimane plan prepare-dispatch` with the selected WorkItem IDs and
current execution observations before a recorded handoff. Inspect the individual readiness and
context, the batch result and any unresolved evidence. Keep the checked preparation base for
recording confirmed starts. Establish the allowed paths and current conditions for the assignment.
[Dispatch walkthrough](planning-commands.md#prepare-the-two-assignments) ·
[Parallel delivery with Git and OKF](parallel-delivery.md)

For a standalone assignment read, the Orchestrator or Builder can retrieve the current WorkItem
brief, recorded prerequisite dispositions and declared passages in one call. Use the registered
Planning bundle and its stable WorkItem ID. Once the sample WorkItems above exist, read Builder A's
assignment as follows.

```sh
centimane plan context --bundle-id planning.main --record SKILL-REFRESH-1
```

Check the selected WorkItem, examined scope, and unresolved findings in the report. An omitted
reading list appears as undeclared. A delivered report can be incomplete. Resolve missing
information that affects dependent work with the responsible owner. Use the
[native fallback](work-item-context.md#native-fallback-and-locator-inspection) when the installed
Centimane lacks `plan context`. The Orchestrator separately checks live prerequisites, holds and
ownership of each affected path and writes the assignment if the recipient needs it later. The
assignment gives the expected outcome, relevant Product definitions, allowed paths, checks and
delivery limit. Establish exclusive ownership with the affected contributors as part of the
handoff. When Builder A confirms work has begun, record the start with the actual actor, evidence,
progress and preparation base. Read the WorkItem and owning Increment to check the recorded
state and progress.
[Confirmed start walkthrough](planning-commands.md#record-the-confirmed-starts)

```sh
okf --bundle-id planning.main show "$prepare"
okf --bundle-id planning.main show "$increment"
```

The Builder sends the Orchestrator the actual candidate, selected paths, configuration, self-checks
and limits. The Orchestrator can record the handoff as a routine Planning update. It verifies that
the downstream assignee can recover the candidate and knows what remains. In this illustrative
handoff, the Builders share a checkout and hand over exclusive access to the remaining paths. Record
Builder A's checked outcome using the [completion procedure](#record-the-outcome-and-inspect-the-change)
with `SKILL-REFRESH-1` and the evidence of Builder A's checks and handoff. Then prepare Builder B
with current evidence and record the start after confirmation using that preparation base.

```sh
okf --bundle-id planning.main show "$check"
centimane plan prepare-dispatch --bundle-id planning.main --record SKILL-REFRESH-2 \
  --execution-file execution-b.json --json
git status --short
git diff -- .
```

For an actual handoff, supply the candidate and observations the receiver needs under the
[evidence agreement](../../architecture/coordination/evidence.md). When relying on exact Git
content, retain the full revision and repository-relative scope with the evidence, and use
[Git-backed knowledge recovery](git-history.md) to inspect it. An uncommitted diff is sufficient
when both participants can inspect the same bounded candidate during the handoff.

On resumption in a fresh shell, rerun `centimane plan context` by Planning ID to retrieve the current
assignment and its readings after a record move. Use the resolved path for later record edits.
Use native Planning ID lookups for the Increment and any other records needed for those edits.
Set `increment`, `prepare` and `check` to the current bundle-relative concept paths where used.
Inspect the actual candidate and destination before acting. For a separate implementation
worktree, run candidate Git checks there and Planning commands in the owning checkout. Preserve
partial work and establish whether the earlier writer stopped. If an interrupted native OKF
changeset needs recovery, the authorized operator runs
`okf --bundle-id planning.main changeset recover`, then re-reads the affected records and checks
the Git diff. When the candidate, ownership or prerequisites remain uncertain, resolve the
uncertainty before continuing dependent work.

### Replay resumption after contract drift

Use a disposable room-reservation fixture with matched arms and exact candidate recovery. Observe
Planning, actual managed handoffs and normal application behavior through their own paths.

1. Start with checked single-response adapter behavior, a separate check of rendering a supplied
   room identifier and integration in progress. Under the owner's suspension, preserve the
   partial Git candidate and the original scoped checks and confirm that the affected writer
   stopped. In a separately authorized increment, change the lookup to return up to two room
   identifiers per response and a continuation token. Migrate and check its supported clients.
   The side increment can complete its checked scope while the suspended branch tip stays fixed
   and the reservation integration result remains pending.
2. Keep both original WorkItems `Done`. Retain the adapter's first-response check for its original
   scope and keep the complete lookup pending under the revised contract. Reuse the renderer
   result for the unchanged identifier format with its applicability assessment and original
   candidate. Read back the continuation contribution and confirm its verified result is required
   by both the integration assignment and the Increment checkpoint.
3. Exercise both orders of owner release and drift reconciliation with
   `centimane plan prepare-dispatch` from matched suspended states. Verify the outstanding
   blocker remains visible and no affected handoff is issued in either order. Drift-first
   isolated the owner hold in the recorded run. Release-first showed unsettled scope alongside
   an already Active recorded-state blocker. Once both conditions resolve, recheck ownership,
   current inputs and the recoverable partial candidate. Check the adapter's fresh assignment
   against the revised Contract and confirm integration waits for its verified result. Observe
   independently eligible work proceed within its own authority.
4. After adapter verification, run the combined flow check and the first-response control on
   the exact resulting candidates. Exercise the normal list and reserve path with three matching
   identifiers across two responses. Expect each identifier exactly once and successful selection
   from the second response. The first-response-only control omits the third room and cannot
   reserve it. Confirm the control leaves the combined check pending and that guarded completion
   follows the positive combined check. Keep earlier observations recoverable with their scope.

[Change reconciliation during a suspension](../../architecture/coordination/knowledge-lifecycle.md#reconcile-contract-drift-during-a-suspension) ·
[Evidence applicability](../../architecture/knowledge-model/product-assurance.md#verification-evidence-and-validity) ·
[Combined check and publication](parallel-delivery.md#assemble-check-and-publish)

## Record the outcome and inspect the change

Each assignee reports the checks actually performed. A downstream Builder checking outputs for their
own contribution supplies delivery evidence. When independent review applies, obtain a separately
attributable result from the assigned Verifier and preserve its scope and limits. Complete the
Increment when both members' outcomes are known, the required contributions were delivered, and the
integration check establishes the intended outcome. If required checks, review or delivery remain
pending, record the outstanding work.

After Builder B establishes the checked local outcome, save the observations in
`check-outcome.md` and their evidence in `evidence/host-output-check.txt`. Supply the actual
candidate and scope, checks and results, and limits. Preview and inspect the transition before
applying it against the checked base.

```sh
centimane plan complete --bundle-id planning.main --record SKILL-REFRESH-2 \
  --outcome-file check-outcome.md --evidence evidence/host-output-check.txt \
  --dry-run --json > check-preview.json
complete_base=$(jq -er '.result.base | strings' check-preview.json)
centimane plan complete --bundle-id planning.main --record SKILL-REFRESH-2 \
  --outcome-file check-outcome.md --evidence evidence/host-output-check.txt --expect "$complete_base"
okf --bundle-id planning.main show "$check"
okf --bundle-id planning.main query increment-work-items "$increment" --body --full-scan --json
```

Check that the WorkItem is Done, the owner is Active, and the owner's integration check
remains open. Read the two direct WorkItem bodies and inspect the examined scope, saved-query
summary and operation trailer. With a Planning manifest that lacks the saved definition,
use `backlinks --kind part-of --related-type WorkItem --full-scan` for membership and `okf show`
for each member. Include applicable child Increment outcomes when checking direct membership.

Read the separate combined observation before preparing the Increment request. If a receipt
covers only a member's local check, keep the Increment Active even if the receipt is readable.
After checking the actual member outcomes and joined result, record the checkpoint outcome in
`integration-outcome.md`. The local checkpoint in this example requires a fresh render
to match the selected installed bytes at the checked diff. Save that combined observation
in `evidence/host-output-integration.txt` and obtain a new preview of the Increment transition.

```sh
centimane plan complete --bundle-id planning.main --record SKILL-REFRESH \
  --outcome-file integration-outcome.md --evidence evidence/host-output-integration.txt \
  --dry-run --json > integration-preview.json
complete_base=$(jq -er '.result.base | strings' integration-preview.json)
centimane plan complete --bundle-id planning.main --record SKILL-REFRESH \
  --outcome-file integration-outcome.md --evidence evidence/host-output-integration.txt \
  --expect "$complete_base"
okf --bundle-id planning.main show "$increment"
```

Use [guarded native recording](planning-commands.md#storage-and-native-reference) on a setup
without Complete or when the command cannot express an applicable authorized prerequisite
disposition. Read the current records and check the evidence, actual ownership and required
review. Build one native edit of the selected record with the state change and the original body
plus the checked outcome and recoverable evidence. Preview and apply with the same checked native
baseline and validation scope. For a stale or repeated request, inspect what was actually recorded
and reconcile the evidence before preparing another write. For an unresolved publication, inspect
the native transaction and recover it before reconciling and retrying.
[Flag and JSON examples](planning-commands.md#record-the-checked-outcomes)

```sh
okf --bundle-id planning.main bundle validate
okf --bundle-id planning.main validate --profile bundle
okf --bundle-id planning.main lint --scope-bundle product.main
git status --short -- planning/
git diff --check
git diff -- planning/
```

For new untracked records, inspect the returned WorkItem bodies and use `okf show` to read the
Increment. Git's ordinary
working-tree diff does not show untracked file contents. Commit or publish only within the agreed
delivery scope. Use the observed output comparison and any separately required host discovery or
review evidence to decide what the work achieved. Local Planning updates alone do not verify
delivery.

## Convert an oversized WorkItem in place

This example applies the [replan contract](../../architecture/knowledge-model/planning-model.md#replan-in-place).
Increment `CATALOG` owns `CATALOG-1`, `CATALOG-2` and `CATALOG-3`, and `CATALOG-3` depends on
`CATALOG-2`. `CATALOG-2` is Active. Its session reached rollover after delivering one checked
cluster, and the remainder needs several sessions. The checkpoint is unchanged, so the Planner
converts the remainder without an owner decision. Confirm that no writer is still active on
`CATALOG-2` and that its delivered work is committed before editing Planning. Hold dispatch of
`CATALOG-3` until the replan is checked. `plan depend` accepts Planning IDs and stores exact
concept paths. Set `catalog_2` to the exact concept path for the native edit.

```sh
catalog_2=/increments/catalog/tasks/CATALOG-2-pricing
```

Create the child Increment for the remainder and its first detailed WorkItem with Add, as in
[Create records for dependent work](#create-records-for-dependent-work). Preview each request,
inspect the proposed ID and path, then apply it against the previewed base.

```sh
centimane plan add --bundle-id planning.main --kind increment --parent CATALOG \
  --planning-id CATALOG-REST --title 'Finish catalog import' --slug rest \
  --outcome 'Every remaining catalog cluster is imported with readback.' \
  --integration-check 'Each remaining ledger row has a disposition and a readback.' \
  --body-file rest.md --dry-run --json > rest-preview.json
```

Narrow the delivered WorkItem's assignment to the checked cluster in its body, naming the
replacement, and complete it with the checked evidence.

```sh
okf --bundle-id planning.main edit "$catalog_2" --set-section 'Assignment' \
  'Import the pricing cluster. The remaining clusters moved to CATALOG-REST.'
centimane plan complete --bundle-id planning.main --record CATALOG-2 \
  --outcome-file pricing-outcome.md --evidence evidence/pricing-readback.txt \
  --dry-run --json > complete-preview.json
```

Apply the completion with `--expect` set to the previewed base. Inspect who waits on `CATALOG-2`,
including members that wait through an owning Increment, then point each dependent at the
replacement while keeping the delivered prerequisite it still uses. If `CATALOG-2` had declared
prerequisites the remainder still needs, pass them to the child Increment with `--depends-on` so
its members inherit them.

```sh
centimane plan depend --bundle-id planning.main --record CATALOG-2
centimane plan depend --bundle-id planning.main --record CATALOG-3 --add CATALOG-REST \
  --dry-run --json > depend-preview.json
```

The preview refuses an edge that would close an execution cycle and reports the witness. Its
`effect` shows `CATALOG-3` changing from met to unmet: without the added edge, `CATALOG-3` would be
available as soon as the narrowed `CATALOG-2` is Done, before the remainder exists. Apply the same
request with `--expect` set to the preview's `result.base`, then check the owner.

```sh
centimane plan check --bundle-id planning.main --increment CATALOG --json
centimane plan available --bundle-id planning.main --increment CATALOG
```

Expect `CATALOG-3` to be blocked by the Planned `CATALOG-REST` and its first member, with
`CATALOG-2` reported as met. `--set-section` replaces an existing heading only; use
`--append-body` to add a new section.

When the replaced WorkItem delivered nothing usable, cancel it with a disposition that names the
replacement, then move each dependent's edge in one change.

```sh
okf --bundle-id planning.main edit "$catalog_2" --set state=Cancelled \
  --append-body $'## Disposition\n\nNothing usable delivered. Remainder transferred to CATALOG-REST.'
centimane plan depend --bundle-id planning.main --record CATALOG-3 --add CATALOG-REST \
  --remove CATALOG-2 --dry-run --json > depend-preview.json
```

Inspect the effect of the combined addition and removal. Apply that exact request with its
previewed `--expect` base. A Cancelled prerequisite left in place makes availability report
`Unknown` until someone supplies a disposition for that edge. When Depend refuses a change,
resolve the reported issue before previewing again. If Depend is unavailable, restore access to
it before publishing changed edges. Native OKF edits cannot perform the execution-graph check.

Check structure and availability for the affected scope, and check issuance against the reservation
separately. Validate the bundle, inspect the diff and commit the replan as one Planning change.
Release the dispatch hold for each eligible dependent after these checks.

## Cancel or remove a record

To cancel, record the reason and the disposition of every unfinished contribution in the affected
bodies. Identify who will take over any remaining obligation before ending the prior assignment.
Cancellation does not establish completion. For removal, the Librarian uses Close to reconcile live
references and outstanding obligations, and checks that the final version remains recoverable. The
role whose write scope covers the record performs the authorized removal. For full milestone
retirement, Close coordinates release of eligible Increment IDs and original WorkItem counter
bounds under the [identity agreement](../../architecture/knowledge-model/planning-identity.md#preserve-issued-ids).
The individual WorkItem removal below keeps its reservation.

For an Increment that supplied a satisfied prerequisite, use the Close procedure to preserve
evidence in each affected dependent and any surviving parent checkpoint before reconciling the
live references. Review its member WorkItems separately from the Increment's eligibility.
[Retention agreement](../../architecture/knowledge-model/retention.md#satisfied-planning-prerequisites)

For the alternative outcome where the request is withdrawn before a candidate exists, confirm with
the assignees what remains. The following assumes neither member has a remaining obligation.

```sh
okf --bundle-id planning.main edit "$prepare" --set state=Cancelled --set-section 'Progress' \
  'Candidate work stopped before rendering. The owner confirmed there is no follow-up.'
okf --bundle-id planning.main edit "$check" --set state=Cancelled --set-section 'Progress' \
  'Output work never began because no candidate was produced. No follow-up is needed.'
okf --bundle-id planning.main edit "$increment" --set state=Cancelled --set-section 'Outcome' \
  'Cancelled because the requested skill correction was withdrawn.'
```

Check retention separately from the delivery or cancellation decision.

```sh
okf --bundle-id planning.main search --full-scan
okf --bundle-id planning.main backlinks "$check" --catalog-scope --full-scan
record="planning/$check.md"
final_revision=$(git log -1 --format=%H -- "$record")
git show "$final_revision:$record"
git diff --exit-code "$final_revision" -- "$record"
```

Run the removal below only when the final revision check succeeded and live references and
obligations are reconciled. Review the query's examined scope and any unavailable bundles. Read
the owning Increment named in the WorkItem's `parent` and check the remaining contribution and
integration obligations. If the Increment still needs the live record, keep it. Otherwise preserve
the disposition and any needed outcome and exact revision before removing it. Update navigation
and other affected references as part of removal.

```sh
okf --bundle-id planning.main rm "$check" --catalog-scope
okf --bundle-id planning.main bundle validate
okf --bundle-id planning.main validate --profile bundle
okf --bundle-id planning.main lint --scope-bundle product.main
git diff --check
git diff -- planning/
```
