---
type: Contract
title: Planning record identity
description: Planning IDs, file layout and reference reconciliation.
refinement: Sketched
depends_on:
- /architecture/knowledge-model/principles
- /architecture/knowledge-model/retention
- /architecture/coordination/knowledge-lifecycle
status: draft
---
# Planning record identity

Planning records use bundle-local paths as OKF identities. A reference from another bundle also
names the bundle. [OKF option](../options/knowledge-representation/okf.md) ·
[Knowledge identity and relationship agreement](principles.md#bundles-and-identity)

## Planning IDs

An Increment or WorkItem also has a required `planning_id`. People and agents use it to identify the
same current record in a handoff, directory listing or Git diff. The ID stays with the work when
a record moves or changes owners. Independent Planning bundles can issue the same value. Within
one bundle, an eligible ID can be issued again after its reservation is released. The ID prefix
identifies the owner at creation. The `parent` reference identifies the current owner.

| Record | ID at creation | Example |
| --- | --- | --- |
| Root Increment | An uppercase mnemonic | `EXPORT` |
| Child Increment | `<parent-increment-id>-<mnemonic>` | `EXPORT-API` |
| WorkItem | `<increment-id>-<counter>` | `EXPORT-API-3` |

A mnemonic consists of one or more hyphen-separated segments. Each segment starts with an uppercase
ASCII letter and continues with uppercase ASCII letters or digits. A counter is a positive decimal
integer without leading zeros. Choose a WorkItem counter above the retained issuance bound for its
owner's creation prefix, starting at one for an established unused or released prefix. The bound
covers moves, reparenting and individual removals. An Increment's prefix for future assignments
remains its issued ID after relocation or reparenting.

### Preserve issued IDs

Before issuing an ID, establish the selected bundle's reservation coverage for the requested ID
or prefix. In a bundle using Add, publish the updated reservation with the new record, including
when issuing through native OKF.
Reconcile missing or inconsistent issuance evidence before issuing an affected ID. Before
removing a record, confirm the reservation covers its ID when the bundle uses the allocator.
Keep reservations through moves and individual record removal. At full milestone retirement,
Close releases the exact Increment ID and its matching WorkItem counter bound, if present, for the
milestone and eligible child Increments already retired or retiring with it. Use the current or
recoverable final records to establish membership and issued IDs. Preserve both entries if an
Increment with that exact ID survives or any surviving WorkItem in the bundle uses the creation
prefix, including a WorkItem that changed owners. Keep unrelated entries and entries whose
retirement or coverage remains unresolved. Use the released reservation state for new issuance.
[Retirement evidence](retention.md#removal-and-recovery) ·
[Reservation storage](../../technical-design/knowledge/planning-commands.md#preserve-issued-ids)

### Selection by Planning ID

A Planning ID selects a current WorkItem or Increment within the selected canonical Planning bundle.
Resolve the exact issued value against both types across that bundle before following the current
concept path or narrowing the assessment. A successful lookup needs complete coverage and one
matching record of the required type. An incomplete lookup cannot establish absence or a unique
match. Report any observed collisions even when coverage is incomplete. A uniquely matched record of
a different type fails the requested selection. A reserved ID without a current record cannot select
new work.

Use the current bundle-qualified concept path to read the record or follow its typed
relationships. A caller that needs a specific OKF concept can supply its exact path instead. A
move or reparenting preserves selection by Planning ID while the old path identifies only the
previous location. Use the exact Git revision and path at that revision to refer to retired work.
A current lookup may resolve the same ID or path to later work after release and reissuance.
[CLI selectors](../coordination/cli-assessments.md#planning-record-selectors) ·
[Record baselines](retention.md#exact-revisions)

## File layout

Keep root Increments under `increments/`. Put an Increment's children and `tasks/` directory
under the directory with the same stem as its record. Name Increment files with a short
lowercase slug. Name WorkItem files `<work-item-id>-<short-slug>.md`, using the exact case of the
issued ID and a short lowercase, hyphen-separated description.

```text
increments/
  export.md
  export/
    api.md
    api/
      tasks/
        EXPORT-API-3-add-pagination.md
```

In the example, the WorkItem's `parent` is `/increments/export/api`. The directory tree organizes
the files. `parent` establishes ownership and supplies the reverse membership view.

If you move or rename a record, update the references that still depend on it, following
[change reconciliation](../coordination/knowledge-lifecycle.md). Move its directory with it when
the record has nested material. When reparenting, update `parent` as well as the layout and
affected references. Use the record path and revision when a reference depends on exact content.
[Record baselines and recoverable retention](retention.md)
