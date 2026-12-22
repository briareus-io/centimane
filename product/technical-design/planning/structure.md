---
type: TechnicalDesign
title: Check Planning structure and write scopes
description: Cycle and identity checks, waves, declared resource comparisons and regression cases.
refinement: Sketched
implementation: In progress
realizes:
- /architecture/knowledge-model/planning-checks
status: draft
---
# Check Planning structure and write scopes

## Check plan structure

Use `centimane plan check` from the consumer checkout before handing off a candidate plan. Select
the registered Planning bundle. Add the Increment's issued ID or exact current concept path to check
its affected closure. Omit `--increment` to check the selected bundle. To review proposed edits, run
from an isolated consumer snapshot with the same Planning registration and paths as the candidate.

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
[Structural regression checks](structure.md#structural-regression-checks)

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
[full Planning projection](./graph.md#planning-graph-for-assessments) supplies current IDs, owners, waves,
and declared write scopes.

```sh
okf --bundle-id invoice.planning lint --fail-on never --json
okf --bundle-id invoice.planning graph --kind part-of --kind depends-on --json
```

Check the examined scope, scan and delivery summaries, and individual edge statuses. These reads
supply evidence for manual plan review when the installed Centimane lacks `plan check`. To
reconstruct an execution witness, join records by qualified identity, follow explicit prerequisites,
and reverse verified membership as required outcomes. Check closure by matching the last edge's
target to the first edge's source. Compare selected declared write scopes using the same classified
resources and repository namespace.

Check automates identity, graph, wave and pairwise scope joins, retaining supporting identities and
evidence limits for each finding.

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

Use the [write scope examples](structure.md#compare-declared-write-scopes) for exact shared values, normalized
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
