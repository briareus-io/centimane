---
type: TechnicalDesign
title: Assess parallel Planning work
description: Live execution evidence, compatible batches, capacity and pairwise compatibility.
refinement: Sketched
implementation: In progress
realizes:
- /architecture/knowledge-model/planning-checks
status: draft
---
# Assess parallel Planning work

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
[Parallel regression checks](parallel-assessment.md#parallel-regression-checks)

### Compare current execution evidence

Parallel listing and assignment preparation consume the same execution inputs. Use observations
that apply to the current records and comparison context.
[Current execution evidence contract](../../architecture/knowledge-model/planning-checks.md#current-execution-evidence) ·
[Assignment preparation](./dispatch-commands.md#prepare-dispatch)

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
writers using the [declared write scope comparison](./structure.md#compare-declared-write-scopes). The default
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
[Planning command invocations](../runtime/cli.md#planning-command-invocations)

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
WorkItem's [availability row](./availability.md#availability-request-and-result) as its `detail`, and the text
view lists that row's chains and path findings. A row omitted from the confirmed batch also
has `primary_omission` with `reason` and one `kind` of `individual-status`, `conflict`,
`unresolved-comparison`, or `capacity`. When a conditional batch is present, an omitted eligible
member of the conditional pool also has `conditional_omission` with the relevant pair or capacity
finding. Pair findings name the other WorkItem and any determining resources. Each batch is an
ordered array of qualified identities.
The text heading names the selected Increment and its descendants or the entire registered
Planning bundle. When selection fails, it names the requested selector. The text view displays
evidence coverage, the same findings and basis, and explicit confirmed or conditional labels.
Candidate wave numbers give planning context. The usual report exit status applies to empty batches,
blockers and unknowns. The command neither assigns work nor reserves resources.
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

Use the [native availability reference](./availability.md#native-reference-for-prerequisite-inputs) and the same
execution observations to inspect the facts behind the batches. Join the recorded results by
qualified identity, follow prerequisites across Increments, and compare the declared writes in
the observed repository context. Keep confirmed findings and unresolved facts visible.

Parallel combines prerequisite and live-observation checks with pair comparisons. The caller
continues to supply current execution observations and decide assignments.

### Parallel regression checks

Replay the [invoice export example](parallel-assessment.md#invoice-export-example) through the public command in a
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
