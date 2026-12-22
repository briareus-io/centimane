---
type: TechnicalDesign
title: Assess Planning prerequisites
description: >-
  Availability reports, inherited prerequisites, placeholder signals and regression
  checks.
refinement: Sketched
implementation: In progress
realizes:
- /architecture/knowledge-model/planning-checks
status: draft
---
# Assess Planning prerequisites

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
The current CLI computes an advisory `due` or `later` signal across the whole plan, so selecting the
placeholder or another Increment does not change it. A placeholder with an effective prerequisite
that has not started (a Planned record, another placeholder, unresolved edge or Cancelled record
without a met disposition) stays `later`. With any prerequisites still Active, the signal is
`due` only when its parent has no other ready work. The Planner uses this heuristic alongside
actual upcoming work and settled inputs. Detailing is appropriate whenever it advances readiness,
including before another prerequisite completes. Execution still waits on all inherited
prerequisites.
[Planning agreement](../../architecture/knowledge-model/planning-model.md#inferred-blockers-and-next-available-work)

The list is omitted when there is no placeholder, and Prepare Dispatch omits it.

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
[Planning graph](./graph.md#planning-graph-for-assessments)

```sh
okf --bundle-id invoice.planning search --facet-filter 'type in ["WorkItem", "Increment"]' \
  --project type --project planning_id --project state --project depends_on --project parent \
  --project wave --project write_resources --expand dependencies --expand membership \
  --target-field planning_id --target-field state --full-scan --json
```

The command automates joins and traversal of the recorded prerequisites while preserving the
supporting paths. Actual starts also need current execution evidence.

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
Contradictory observations for those states likewise require reconciliation. Use the applicable
supplied disposition for a resolved `Cancelled` prerequisite. Without it, return unknown and direct
the skill to the outcome record. Missing records or unresolved cycles also produce unknown edges.
End a satisfied chain at the established outcome. For an unmet prerequisite, follow its unresolved
prerequisites when explaining what must happen before the original WorkItem can start. Follow each
pending record's prerequisites once per row. A later path to the same record reports the outcome
already established for it without following them again, and a cycle found below it still makes the
records above it `unknown` when no known blocker applies. A record on a prerequisite cycle is
followed again when a later path reaches it with different records of that cycle above it, because
its outcome can depend on them.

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
[Plan Work delivery evidence](./workflow.md#validate-planning-record-shapes)
