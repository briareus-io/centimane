---
type: TechnicalDesign
title: Planning creation and dependency commands
description: Add, identity reservation, Depend and their regression checks.
refinement: Sketched
implementation: Implemented
realizes:
- /architecture/knowledge-model/planning-lifecycle
- /architecture/knowledge-model/planning-identity
status: draft
---
# Planning creation and dependency commands

## Add

```text
centimane plan add --bundle-id <bundle> --kind <work-item|increment> --title <title>
  --slug <slug> --body-file <file> [--parent <increment>] [--planning-id <id>]
  [--specification <qualified-ref>]... [--depends-on <record>]... [--wave <positive-int>]
  [--write-resource <resource>]... [--read-only] [--reading-file <file>]
  [--outcome <text> --integration-check <text>] [--expect <base>] [--dry-run] [--json]
```

In `input`, the flag form supplies `kind`, `title`, `slug`, `body` (the UTF-8 file's
contents), possible `parent` and `planning_id`, `specifications` and `depends_on` lists,
and optional `wave`. Each Specification selector is a qualified OKF reference in flag form
and a qualified concept identity in JSON. The operation resolves and validates the typed
Specification endpoints named on the new record. Repeat `--write-resource` to populate
`input.write_resources`, or use `--read-only` to set it to `[]`. Reject combining these flags or
duplicating resource values. When neither flag is present, leave writes unassessed. Read
`--reading-file` as one UTF-8 JSON array of reading entries for `input.reading`. Preserve its
order and distinguish an omitted file from a file containing `[]`. Validate entry shape at add
time. Context resolves the requested text when the WorkItem is read. The full request can
also carry `complexity`. For a WorkItem, require a parent and preserve each dependency.
For an Increment, require `planning_id` and `checkpoint: {outcome, integration_check}`.
A parent is optional. An Increment can declare `depends_on`, which its members inherit. Reject
the WorkItem-only `wave`, `complexity`, `write_resources` and `reading` inputs for Increments
and checkpoints for WorkItems. Report `planning-cycle` when the record's own or inherited
prerequisites would close an execution or containment cycle, such as an Increment that depends on
its owner. Apply the identity and filename rules at the selected parent's current location.
For an Increment, the issued ID follows the selected type and creation owner rules.

For a WorkItem preview without an ID, use one plus the retained issuance bound for the exact
creation prefix. Start at one for an established unused or released prefix. Explicit new counters
must also exceed that bound. An actual write requires the selected ID and `input.base` (`--expect`).
Refuse to recompute the ID on a retry. Check issuance history and current identities before
publishing a new ID. If an existing record under that ID has the same creation
fields and Planned state, including owner and brief, report its current path as
`already-recorded`. If relevant fields differ, report the collision. Path or slug changes
alone may reflect a rename. A reparented item has a different owner and requires review.
Report `identity-conflict`, `destination-conflict`, or `owner-terminal` when those
conditions prevent creation. For WorkItems, compare the authored reading list as part of the
creation fields when checking a retry.
[WorkItem reading declaration](../../architecture/knowledge-model/work-item-context.md)

### Preserve issued IDs

Add uses one durable metadata concept in the selected Planning bundle at
`/identity-reservations`, of type `PlanningIdentityReservations`. The `increment_ids` array
contains each reserved Increment ID once. The `work_item_counters` array has one row per
retained creation prefix with issued WorkItems, with `owner` (the originally issued Increment ID)
and `last_issued` (a positive signed 64-bit integer). Keep both arrays explicit, including `[]`
for an established empty collection. Every counter up to and including the retained bound is
reserved. Exhaustion prevents another issue for that prefix while that bound is retained.

The Planning ontology checks field types and row shape. Native OKF treats a required list with
`[]` as missing, so the allocator checks array presence and enforces uniqueness and consistency
against the selected bundle's live records. Missing or unrecognized reservation data produces
`issuance-history-unavailable` when the required history cannot be established. An initialized
reservation with no row for a prefix and no live WorkItem issued with it makes all counters for
that prefix available for new issuance.

The Planner initializes or reconciles the reservation in a guarded native change. Establish an
empty plan as new or reconcile the plan's live records with its complete issuance and release
history. That history includes prior locations, moved and retired records, branches that issued
work in the same canonical root, import evidence and earlier allocator state. A full current Git
checkout cannot account by itself for an uncommitted or imported issuance. Resolve those gaps
before issuing an affected ID. When restoring a record, reconcile the applicable reservation and
any later release or reissuance before restoring its live identity.
[Native establishment and issuance](./workflow.md#establish-the-reservation-and-issue-through-native-okf)

Publish the reservation update and new record in one guarded native change, including when issuing
through native OKF. Reject an already reserved Increment ID or a counter at or below its recorded
maximum for a new record. A retry of an equivalent live record can return `already-recorded`.
Close keeps reservations through individual removals and releases eligible entries when a
milestone fully retires. Add reads the resulting arrays, so a released Increment ID can be issued
again and a released counter prefix starts at one when its Increment is reissued. Git supplies
exact historical record content.
[Issued ID contract](../../architecture/knowledge-model/planning-identity.md#preserve-issued-ids)

## Depend

```text
centimane plan depend --bundle-id <bundle> --record <record> [--json]
centimane plan depend --bundle-id <bundle> --record <record> [--add <record>]...
  [--remove <record>]... [--expect <base>] [--dry-run] [--json]
```

Select one WorkItem or Increment. In `input`, supply `record` and optional `add` and `remove`
lists of selectors in the selected plan. Repeat `--add` and `--remove` in the flag form. Reject a
repeated selector, the same selector in both lists and a selector for another bundle.

Without `add` or `remove`, the command inspects the record and writes nothing. It takes no base and
rejects `--dry-run` and `--expect`. The result carries `selection`, and for a resolved record a
`record` row with `record`, `planning_id`, `kind` and `state`. `prerequisites` lists the record's
own declarations and `inherited` lists those of its owning Increments, nearest owner first, each
with `inherited_from`. `dependents` lists records whose own `depends_on` names the record, then
records that wait on it through an owning Increment's declaration, each with `through`. A row for
an unestablished relationship carries its `reason`. Graph findings and an `unresolved-owner`
finding for an incomplete ownership chain appear in `findings`. An unresolved selection is a
delivered read with an incomplete scope, as in the other assessments.

```sh
centimane plan depend --bundle-id planning.main --record CATALOG-2
```

```text
Plan depend · inspection
Scope · complete
  requested planning.main
  examined planning.main · working tree
Record planning.main:/increments/catalog/tasks/CATALOG-2-pricing (CATALOG-2) · WorkItem · Done
Prerequisites
  none
Inherited prerequisites
  none
Dependents
  planning.main:/increments/catalog/tasks/CATALOG-3-reconcile (CATALOG-3) · WorkItem · Planned
```

With `add` or `remove`, the command previews or applies one change to the record's own
`depends_on`. Keep existing entries in order, drop removed ones and append new ones as exact
concept paths. A removal can name a stored entry's exact path after its target is gone. Report the
selected record with its unchanged `before` and `after` state and `depends_on.before` and
`depends_on.after`. Report each requested edge in `changes` with `change` (`add` or `remove`) and
`outcome` (`added`, `removed`, `already-present` or `already-absent`). A preview or committed
change reports `effect`: one row per affected Planned WorkItem, with `work_item`, `planning_id` and
the `prerequisites` disposition and `reason` from the availability assessment `before` and
`after`. The affected WorkItems are the record itself or every WorkItem under a selected Increment.
`effect` excludes other dependents of the record. It uses recorded states without supplied
prerequisite dispositions. Use `centimane plan available --request` with
`input.prerequisite_dispositions` for those. When the request changes nothing, the status is
`already-recorded` and nothing is published. When a requested removal is `already-absent` and the
record stores entries whose relationship is unresolved, a `stale-prerequisite-entry` warning lists
them in `entries`. Remove such an entry by its exact stored path.

Report `unresolved-record`, `unresolved-prerequisite`, `invalid-prerequisite-type` for a target
that is not a WorkItem or Increment, `self-dependency`, `duplicate-prerequisite` for two selectors
of the same target, `conflicting-change` for a target both added and removed, `record-terminal` for
a Done or Cancelled record and `planning-incomplete` when the required identities, relationships,
state or stored list cannot be established. With an addition, an unknown relationship among the
affected records is also `planning-incomplete`. Build the changed execution graph from the same
structural edges and inherited steps that Add and Check use. Each added step is the record's new
`depends-on` edge or the inherited step through which a member gains it. When the step's target
reaches its source, report `planning-cycle` with the `cycle` path: the added step followed by the
shortest return path. Each cycle path that
[Check](./structure.md#check-plan-structure) reports for the affected closure without the
added steps is an `existing-cycle` warning, so a removal can repair a cycle in steps. Warnings
appear in `warnings` and leave the change allowed. `record-active` warns that an Active record's
change affects work in progress.

```sh
centimane plan depend --bundle-id planning.main --record CATALOG-3 \
  --add CATALOG-REST --remove CATALOG-2 --dry-run --json > depend-preview.json
```

The equivalent request uses selector objects and carries the checked base on apply.

```json
{
  "operation": "depend",
  "scope": [{"bundle": "planning.main"}],
  "input": {
    "record": {"bundle": "planning.main", "planning_id": "CATALOG-3"},
    "add": [{"bundle": "planning.main", "planning_id": "CATALOG-REST"}],
    "remove": [{"bundle": "planning.main", "planning_id": "CATALOG-2"}],
    "base": "<result.base from the preview>"
  }
}
```

Apply with `--expect` set to the preview's `result.base`. Publication uses one native `edit` of the
record with a `replace` or `add` patch at `/depends_on`, or `remove` when no entry remains, and
leaves the body and other fields intact. On `changed-baseline`, inspect the record and preview
again. Resolve any refusal under the command's preconditions before preparing another write.
If Depend is unavailable, restore access before publishing changed edges. Native OKF editing
does not provide the execution-graph check required for the change. The calculation is in
`cli/src/plan_depend.rs`. Its public tests are in `cli/tests/plan_depend.rs`.

### Check guarded creation

- Preview a WorkItem after retiring the highest issued counter. Expect a higher proposed ID, a
  usable baseline and no write. Apply the chosen ID and guard, then read the record and reservation
  back together. Check the exact brief, current parent, prerequisites, Product scope, assessed
  writes and the order and purpose of two reading entries with flags and equivalent JSON.
- Create a nested Increment and inspect its checkpoint. Reject WorkItem reading on an Increment,
  wrong Specification type, a duplicate ID with different content and a racing edit. Keep another
  registered plan with the same WorkItem ID intact and resolve Product targets by qualified links.
- Keep an individually retired WorkItem ID unavailable to new work. With incomplete issuance
  history, reject automatic and explicit new issuance. An individually retired child Increment
  stays reserved while its milestone continues. After eligible milestone retirement releases a bound
  and Increment ID, verify reissuance of that Increment and a first WorkItem counter of one. If a
  surviving WorkItem still uses the original prefix after reparenting, preserve the ID and bound.
- Retry with equivalent creation input after a path-only move. Expect the current identity without
  allocating another ID or recreating the old path. Reconcile a changed creation field.

### Check prerequisite changes

- Inspect a WorkItem and an Increment with flags, a request file and standard input. Compare own
  and inherited prerequisites, nearest owner first, and dependents that wait directly or through an
  owning Increment. Expect an unresolved record to be a delivered read and nothing to change.
- Repoint a dependent by adding and removing in one request. Compare the flag and JSON previews,
  confirm the stored order, the unchanged body and the single changed file, and retry for
  `already-recorded`. Refuse a stale base after an intervening Planning edit.
- Refuse unresolved and wrong-type targets, a self-dependency, duplicate and conflicting selectors
  and Done and Cancelled records without writing. Refuse an Increment depending on its member,
  nested Increment or owner, two Increments depending on each other and cycles across Increments
  through a member's own or inherited edge, with the witness. Refuse a new cycle through records of
  an existing cycle and a chord that shortens one. Accept an unrelated addition beside an existing
  cycle with an `existing-cycle` warning, and repair that cycle by a removal. Warn for an Active
  record. Remove a stored entry whose target is gone, and name stale stored entries when a removal
  by Planning ID is absent. After each change, `plan check` reports no cycle and native validation
  passes.
