---
type: TechnicalDesign
title: Planning lifecycle commands
description: >-
  Candidate command interfaces for creating Planning work, preparing a handoff and
  recording lifecycle events through native OKF.
refinement: Sketched
implementation: Implemented
realizes:
- /architecture/knowledge-model/planning-lifecycle
status: draft
---
# Planning lifecycle commands

These lifecycle operations cover a consumer project's canonical Planning bundle. Add creates and
reserves a Planning identity. Depend inspects and changes recorded prerequisites. Prepare dispatch
and Start handle assignment preparation and confirmed starts. Complete records checked outcomes.
Authorized people and agents make planning decisions, execute work and reconcile outcomes.
[Planning lifecycle contract](../../architecture/knowledge-model/planning-lifecycle.md) ·
[Native Planning workflow](planning-workflow.md)

## Common interface

Use `centimane plan <operation> <flags> [--json]` for the regular flag form, or
`centimane plan <operation> --request <file|-> [--json]` for the full request. With `--request -`,
read one UTF-8 JSON object from standard input. The object contains `operation` matching
the subcommand, `scope` with exactly one bundle entry selecting the canonical Planning bundle,
and `input` containing the operation fields below. Flags use `--bundle-id <bundle>` for that
selection. Follow exact qualified references to the governing knowledge the operation needs.
Report those reads in the response. Writes affect the selected plan alone. In the flag form,
selectors use stable Planning IDs or exact bundle-local paths starting with `/`. JSON uses
the corresponding qualified selector objects.
Apply the same parser rules and output selection to both forms. Reject mixing a request file
with input flags, conflicting fields, duplicate scalar options, or duplicate set members.
`--dry-run` is available for writes in either form. It controls publication.
[CLI selectors](../../architecture/coordination/cli-assessments.md#planning-record-selectors) ·
[CLI command conventions](../runtime/cli.md#command-syntax)

The default output is a concise text report. The `--json` flag emits one JSON document on
stdout. The document contains `operation`, observed `scope` (`requested`, `examined`,
`unavailable`, and `complete`), and `result`. Identify records by their qualified OKF
identity and Planning ID, when present. A write result contains `status`
(`preview`, `committed`, `already-recorded`, or `rejected`), a `records` array with
the affected records and their observed or proposed `before` and `after` states, and any
`findings` with stable reason codes and explanatory text. Report a proposed new record with
the candidate path and proposed Planning ID. A preview includes `base`, the opaque write guard
for the selected plan and its reference-validation scope. Report a `changed-baseline` finding on
guarded rejection and identify the selected scope. The text form gives the same status, scope, record
states and reasons. Keep diagnostics on stderr.

Exit `0` after delivering a read, preview, known publication or confirmed same-effect retry.
Read results can carry blocked or unknown findings. Exit `2` for malformed requests and known
precondition rejections before effects. A well-formed request with a known precondition
rejection can return a `rejected` report, including the evidence for the reason. Exit `1`
on execution failures or when publication or report delivery cannot be established. Treat
a truncated report as unusable. Inspect the native transaction and observed Planning state
before retrying when the publication outcome is unknown.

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
[Native establishment and issuance](planning-workflow.md#establish-the-reservation-and-issue-through-native-okf)

Publish the reservation update and new record in one guarded native change, including when issuing
through native OKF. Reject an already reserved Increment ID or a counter at or below its recorded
maximum for a new record. A retry of an equivalent live record can return `already-recorded`.
Close keeps reservations through individual removals and releases eligible entries when a
milestone fully retires. Add reads the resulting arrays, so a released Increment ID can be issued
again and a released counter prefix starts at one when its Increment is reissued. Git supplies
exact historical record content.
[Issued ID contract](../../architecture/knowledge-model/planning-identity.md#preserve-issued-ids)

## Compare Add with guarded native OKF

The prototype comparison used the same isolated invoice snapshot and authorization for both paths.
The guarded native workflow acquired the scoped digest, read the selected plan and reservation,
assembled a two-record change document and previewed and applied it with native OKF. The measured
native path also reconciled historical issuance. For a maintained reservation, recurring native
issuance can use the reservation without another Git history review.

Six alternating runs per record type and workflow measured preview and publication, including native
reads and guard checks and, for the native path, assembly of the change document. Fixture
preparation and the final readback were outside the timed interval.

| Comparison | Record | Workflow | Caller invocations | Native OKF invocations | Median elapsed |
| --- | --- | --- | ---: | ---: | ---: |
| Prototype | WorkItem | Guarded native with history review | 9 | 7 | 254.96 ms |
| Prototype | WorkItem | Add | 2 | 27 | 464.23 ms |
| Prototype | Nested Increment | Guarded native with history review | 9 | 7 | 255.47 ms |
| Prototype | Nested Increment | Add | 2 | 27 | 455.94 ms |
| Public replay | WorkItem | Guarded native with maintained reservation | 7 | 7 | 241.31 ms |
| Public replay | WorkItem | Add | 2 | 27 | 474.49 ms |
| Public replay | Nested Increment | Guarded native with maintained reservation | 7 | 7 | 253.77 ms |
| Public replay | Nested Increment | Add | 2 | 27 | 464.49 ms |

The independent WorkItem replay used a six-call native workflow with a maintained reservation. It
supplied the known Product scope to the initial digest, confirmed live IDs and states with a
full-scoped search, and read the graph and reservation before assembling the two-operation
changeset. It previewed and applied that changeset with the original digest. The seven-call workflow
separately discovered and rechecked the validation scope around a combined live record and
reservation projection. Four independent pairs produced matching record and reservation bytes.
Concurrent test activity limited the independent timing comparison.

The prototype's native caller count includes two Git commands for historical issuance. The public
replay used the maintained reservation and the same six-run method with native OKF 0.6.11. Both
paths produced matching record and reservation bytes and preserved Product, the other registered
plan and the Git index. Both rejected stale and racing changes, refused another write while native
recovery was pending and completed after operator recovery and reconciliation. Add skipped reserved
counters for retired WorkItems, refused reserved Increment IDs and missing or inconsistent issuance
history, and returned the current path on an equivalent retry after a move. A changed reading order
caused a collision. The comparison supported adoption because Add reduces manual allocation and
change assembly while preserving guarded effects and recovery. Add takes more process time than the
measured native path.

Installed Codex and Claude Code Planners each used the rendered Plan Work skill in an isolated
consumer. Each previewed and issued `INVOICE-5` past retired counter four, then inspected the
created record and updated reservation with native OKF. Each exercise changed the selected
record and reservation. Product and the Git index stayed intact.

A separate consumer replay added the two invoice contributions with flags, found the same compatible
pair through Parallel, read the briefs, and prepared the handoff. Start applied the original
preparation guard for both the full batch and the confirmed subset. It changed the shared owner
once, preserved earlier owner progress and left the unconfirmed contribution Planned in the subset
replay.

## Prepare dispatch

```text
centimane plan prepare-dispatch --bundle-id <bundle> --record <work-item>
  [--record <work-item>]... [--execution-file <file>] [--json | --full]
```

In `input`, give a nonempty `records` array of WorkItem selectors and optionally
`execution` (the UTF-8 JSON file contents in flag form). Use the supplied live execution fact
shape and Planning acquisition rules. A full request can also supply
`prerequisite_dispositions`, `resource_kinds` and a repository comparison scope as for
parallel listing. Assess the selected items together to distinguish individually ready items from
those needing conflict resolution for this batch. An unanswered hold or assignment check stays
unknown.
[Execution evidence](planning-workflow.md#compare-current-execution-evidence)

Return `result.items`, each with the selected `record`, `status` (`ready`, `blocked`, or
`unknown`), and `findings` with evidence and reasons. For each otherwise ready item, compile
`context` using the same logic and result shape as `plan context` and include it exactly once.
Its brief includes the authored contribution, checks, Product links, prerequisite observations,
and assessed expected writes. Use the prerequisite observations already collected for the
readiness check. Include the actual text of declared readings and scope their results to each
item. Reuse a successful read of the same concept section against the same observed source
version when several items request it. Each item still gets its own attribution and purpose.
The JSON report carries every resolved passage. The text report applies the Context report
target of about 24,000 characters to each item's context separately, and `--full` shows every
passage inline.
[WorkItem context design](work-item-context.md) ·
[Text presentation](work-item-context.md#present-the-text-report)

An unavailable declared reading or an incoherent context makes the affected otherwise ready item
`unknown`. Return its incomplete context with the reasons so the Orchestrator can resolve them.
A missing reading declaration stays visibly undeclared and leaves the existing readiness checks
in effect. A known blocker still makes the item `blocked`. Other items with adequate context
remain eligible for their own assignments. The Orchestrator sets authorized paths and judges the
adequacy of the supplied content before handoff. Report `result.base` only after verifying
the scoped guard over the Planning reads used for readiness and the briefs. The write-validation
scope includes Product owners required by retained typed references, including records outside the
selected batch. One request selects one Planning bundle and accepts WorkItems and prerequisite
dispositions from that Planning bundle. Qualified passages can come from several Product roots.
Check the full current Increment ancestry of each selected WorkItem. A terminal owner blocks
the affected start. Missing, contradictory or cyclic ancestry leaves it unknown unless an
independent finding establishes a blocker. Applicable starts edit the prepared WorkItems and
their still-Planned owning Increments.
The same guard covers an observed subset. When a retained Product owner is unavailable,
the write scope can be incomplete and the report can withhold `result.base` while preserving
independently established item and batch readiness. The report explains the missing guard. Before
authorizing a managed launch, require complete applicable scope, a verified base for the intended
assignment, and the existing live authorization checks. Reassess eligible items under fresh checked
scope and base if their original preparation cannot support launch. Pass the checked base to
guarded Start after observing the actual start. Product passages retain their observed provenance.

Return `result.batch` with all selected item identities, `status` and `findings` about the
proposed joint start. Use `ready` when every item is individually ready and each required pair
has established compatibility, `blocked` when any item has a known blocker or a known pair
conflict prevents a joint start, and `unknown` when needed facts are missing and there is no
known blocker. Give conflicting or unresolved pairs and reasons in the batch findings. The
context of individually ready items remains available when the batch is blocked or unknown. The
Orchestrator rechecks current conditions before using an item's context separately. Prepare
dispatch accepts no write options.

The public command and the prototype in `cli/examples/assess.rs` use the computation in
`cli/src/plan_prepare.rs`. The shared Planning reader supplies the graph and the brief reads.
The shared Parallel assessment supplies prerequisite and live readiness findings and write
comparison. The shared context compiler delivers each prepared item's brief and passages.
[Planning reader](planning-workflow.md#native-reader-and-identity-ownership) ·
[Context composition](work-item-context.md#rust-composition-for-context)

### Compare preparation with the existing handoff

The existing workflow uses Parallel to assess the selected work with the current execution file,
then compiles each otherwise-ready item with Context. The Orchestrator joins the findings by
qualified record identity, matches reading completeness to the applicable item and keeps the joint
compatibility decision distinct from individual readiness. To obtain the Start base, establish the
complete scoped native baseline before those reads and recheck the scope and digest afterward.
Compare against Prepare dispatch on the same Planning snapshot, selected items, read scope and
execution evidence.

The two-builder invoice comparison supports adoption. Preparation supplied the individual contexts,
the separate batch finding and one checked base in one caller invocation. Known overlap and missing
pair evidence each preserved both ready contexts. A missing heading left its own item unknown and
preserved the ready peer. A shared passage was acquired once and attributed to each declaration. The
direct handoff required the caller to combine the results and check the shared baseline manually.

Each workflow ran 12 times in rotating order against the same compatible invoice snapshot. The table
reports median process and report parsing time. Counts come from separate instrumented runs. Live
observation gathering and human interpretation were outside the timings.

| Workflow | Caller invocations | Native OKF invocations | Median elapsed |
| --- | ---: | ---: | ---: |
| Parallel and two Context reads | 3 | 38 | 290.54 ms |
| Parallel, two Context reads and manual scoped baseline checks | 7 | 42 | 327.68 ms |
| Prepare dispatch | 1 | 25 | 205.60 ms |

## Start

```text
centimane plan start --bundle-id <bundle> --record <record> --started-by <identity>
  --evidence <locator> --progress-file <file> [--expect <base>] [--dry-run] [--json]
centimane plan start --bundle-id <bundle> --starts-file <file>
  [--expect <base>] [--dry-run] [--json]
```

Normalize the single-record flags to a one-entry `input.starts` array. Each entry contains
`record`, `started_by`, `evidence`, and `progress` (UTF-8 Markdown from the single-record
form's file). `--starts-file` supplies one UTF-8 JSON array in that same shape and excludes
single-record flags. Resolve all selectors and reject duplicate target records. A multi-entry
array accepts only WorkItems. A single Increment entry identifies the start of its integration
work. Apply requires one `input.base` for the whole request.

Supply only observed starts. Include a separate actual actor and evidence per item. Record each
start and all eligible owner transitions in one guarded change, editing each shared ancestor once
and linking its contributing starts with document-relative Markdown links. For a path that
contains a literal `?` or `#`, retain the exact concept path in a code span. Use that path with
`plan context --record` in the same bundle and check the recorded text when reconciling references.
Return one result row per affected record. If one requested transition is invalid, report the
affected record and reject the entire submitted write. When a target is already Active or another
state prevents the transition, return
`inspect-existing-effect` with the current record. Preserve earlier evidence. The operator
reconciles the recorded starts, ancestry and host observations, then uses a fresh baseline for
any still-needed writes. An unresolved write calls for native recovery before reconciliation.

For a WorkItem handoff, retain the checked `result.base` from preparation and pass it unchanged
as `--expect` or `input.base`. Use `--dry-run` to inspect the scoped change before applying.
For a direct Increment start, a dry run can establish the base. The caller supplies the
confirmation that integration has actually begun. The command checks transition inputs and
recorded ancestry. The authorized Orchestrator checks the host observation and can recover its
evidence.

The public and prototype paths share Start's calculation in `cli/src/plan_start.rs` and the
native boundary in `cli/src/plan_publish.rs`. The exchange in `cli/src/plan_exchange.rs` normalizes
the request forms, and `cli/src/main.rs` maps command outcomes to exits. The consumer fixture
in `cli/tests/plan_start.rs` exercises the public command.
[Guarded publication ownership](#guarded-publication-ownership)

### Compare recording with native OKF

The native workflow uses the same observations and scoped baseline. The caller creates a native
change document with the current record bodies, state edits and each ancestor's contributing start
references. The caller runs the native preview and guarded apply with the same reference scope.
Start calculates that document from the submitted observations, including a shared owner edit, and
carries the full scope into the native preview and apply.

The invoice fixture compared equivalent full and partial recordings on fresh copies of the same
Planning state. The prototype comparison and the public replay each ran both paths eight measured
times per case in alternating order after a warm-up. The medians cover the prepared request through
publication. Preparing a request, reading the bodies for the native change document, and inspecting
the result were outside the timing. Native call counts cover the same publication interval and come
from separate instrumented runs.

| Comparison | Confirmed starts | Workflow | Caller invocations | Native OKF invocations | Median elapsed |
| --- | --- | --- | ---: | ---: | ---: |
| Prototype | Two | Guarded native changeset | 2 | 2 | 357.09 ms |
| Prototype | Two | Start | 1 | 14 | 473.89 ms |
| Prototype | One | Guarded native changeset | 2 | 2 | 244.91 ms |
| Prototype | One | Start | 1 | 13 | 357.31 ms |
| Public | Two | Guarded native changeset | 2 | 2 | 365.21 ms |
| Public | Two | Start | 1 | 18 | 493.29 ms |
| Public | One | Guarded native changeset | 2 | 2 | 444.33 ms |
| Public | One | Start | 1 | 17 | 754.68 ms |

The public command added four native source selections in this fixture to identify the observed
version of each validation bundle. The public partial timings varied widely within the run.

The adoption decision weighs a single request for the observed starts, automatic ancestry and scope
checks, and attributable rejection and recovery outcomes against additional process time. The
integrated consumer replay and independent review confirmed that both full and partial recordings
kept the prepared scope and updated the shared owner once. They exercised request and report
equivalence, validation provenance, stale bases, retargeted references, native refusal and an apply
race. After a native interruption, Start refused another attempt while recovery was pending. Native
recovery rolled back the partial record changes, and the reconciled retry succeeded. The fixture
runs use simulated host observations. In separate Codex and Claude Code fixtures, each Orchestrator
used the installed skill to record the confirmed subset. Native readback showed the selected
WorkItem and shared owner Active and the unconfirmed peer Planned.

In the first authorized live Codex handoff, the Builder confirmed the start of the Complete command
assignment. The Orchestrator submitted that observation using the original checked preparation base.
The committed report listed exactly two transitions from Planned to Active. Native readback
confirmed the assigned WorkItem and its previously Planned owning Increment were Active.

## Complete

```text
centimane plan complete --bundle-id <bundle> --record <record> --outcome-file <file>
  --evidence <locator> [--evidence <locator>]... [--expect <base>] [--dry-run] [--json]
```

Select one Active WorkItem or Increment. In `input`, supply `record`, a nonblank UTF-8 Markdown
`outcome`, a nonempty `evidence` list of distinct locators and `base` when applying. Resolve
`--outcome-file` from the invocation directory. Evidence identifies a readable repository-relative
file in the repository owning the selected Planning bundle or a qualified concept in that bundle.
A fragment can locate a particular result in a shared source. The caller verifies that content
and its applicability. Keep exact candidate revisions in the structured evidence they belong to.

The command checks the current owner chain, recorded prerequisite states and evidence availability.
The checked prerequisites include those the record inherits from its owning Increments. A
finding for an inherited prerequisite names the declaring Increment in `inherited_from`.
Use the guarded native outcome workflow for a supported case the command cannot express, such as
a prerequisite recorded Cancelled whose authorized disposition establishes the needed outcome.
[Native outcome workflow](planning-workflow.md#record-the-outcome-and-inspect-the-change)

For an Increment the full request can include `member_dispositions` entries shaped as
`{record, evidence}`. Each selects a distinct direct member covered by an applicable authorized
disposition. Inspect the actual outcomes of the remaining direct members. A child Increment supplies
its own checked combined outcome. Follow the selected Increment's declared checkpoint and identify
the observed result in the outcome. The command refuses evidence consisting entirely of direct
member records or the submitted disposition locators. It checks whether another source can be
read. An opaque test receipt can satisfy that availability check even if it covers a child check
alone. Inspect the receipt and hold the Increment open until the observed combined result is
available. If a report contains both child checks and the combined check, identify the relevant
observation by fragment where possible and verify its scope in the source.

Preview the single-record transition and pass its checked `result.base` when applying. Publication
appends the observation and evidence beside earlier progress and changes only the selected record.
Member dispositions identify the member with the same document-relative links or exact paths
used for [contributing starts](#start). A WorkItem completion reports its Active owner's remaining
checkpoint in `result.remaining`.
A Done target yields `inspect-existing-effect` and preserves its recorded outcome. On
`changed-baseline`, reconcile the record and evidence before obtaining another base. Recover
unresolved publication through native OKF before retrying.

The calculation is in `cli/src/plan_complete.rs`. The prototype and public command share
the exchange in `cli/src/plan_exchange.rs` and the guarded adapter in `cli/src/plan_publish.rs`.
[Guarded publication ownership](#guarded-publication-ownership)

### Compare completion with native OKF

The native path acquired the retained reference scope, Planning baseline, target state and body, and
facts for the current owner or direct members. The caller assembled a native change document, then
checked and applied it with the same baseline. Complete derived the record checks and change
document in its preview and apply.

The prototype comparison and integrated public replay used fresh copies of an invoice fixture with
typed references to two Product bundles. The public replay ran the CSV writer and filename checks
and checked the combined download before recording the corresponding outcomes. In each comparison,
each path ran six measured repetitions per case in alternating order. Timing covers checked
preparation and publication. Collection of delivery evidence and final readback took place outside
the timed interval. Native invocation counts come from separate instrumented runs.

| Comparison | Record | Workflow | Caller invocations | Native OKF invocations | Median elapsed |
| --- | --- | --- | ---: | ---: | ---: |
| Prototype | WorkItem | Guarded native changeset | 7 | 7 | 150.64 ms |
| Prototype | WorkItem | Complete | 2 | 29 | 354.66 ms |
| Prototype | Increment | Guarded native changeset | 9 | 9 | 166.51 ms |
| Prototype | Increment | Complete | 2 | 33 | 381.66 ms |
| Integrated public command | WorkItem | Guarded native changeset | 7 | 7 | 194.61 ms |
| Integrated public command | WorkItem | Complete | 2 | 29 | 438.35 ms |
| Integrated public command | Increment | Guarded native changeset | 9 | 9 | 177.31 ms |
| Integrated public command | Increment | Complete | 2 | 33 | 446.23 ms |

Each pair produced byte-identical target records. WorkItem completion preserved the owner's Active
state. The Increment used separately checked combined evidence. Both workflows refused stale guards
and another apply while native recovery was pending. Native rollback restored the previous bytes,
and both workflows committed on replay. The public command also refused Done retries, requests
citing only direct member records for the checkpoint, unfinished members, unavailable evidence and a
native validation failure. The adoption decision favors reducing caller invocations and manually
assembled record edits despite higher process time.

Independent review exercised the integrated command with flag and JSON requests, stale and racing
inputs, native refusal, interruption, recovery and loss of a publication receipt. It checked both
direct-member-only rejection and the operator's decision to hold an Increment open when a readable
receipt lacked the combined result.

In separate installed Codex and Claude Code fixtures, each Orchestrator recorded the checked CSV
WorkItem and left its owner Active after inspecting a receipt that covered only a local check.
Native readback confirmed both record states. Product content and the Git index stayed intact. The
first authorized live Complete recorded the checked Add WorkItem outcome. Native readback confirmed
that the owner remained Active pending its separate checkpoint.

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
[Check](planning-workflow.md#check-plan-structure) reports for the affected closure without the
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
again. Native `okf edit --add` and `--remove` on `depends_on` remain the fallback for a change the
command refuses, such as reconciling a terminal record under an authorized decision. That path skips
the execution-graph check, so run `centimane plan check` afterwards. The calculation is in
`cli/src/plan_depend.rs`. Its public tests are in `cli/tests/plan_depend.rs`.

## Storage and native reference

Use the shared selector and Planning graph acquisition. Keep the request parser, briefing and
assessment, change calculation, native publication adapter, and result formatting separable.
Use the binary conventions in `cli/src/main.rs`. Compare lifecycle changes against native
previews in a disposable consumer repository and exercise the public command through the consumer
fixtures in `cli/tests/plan_add.rs`, `plan_depend.rs`, `plan_start.rs` and `plan_complete.rs`. The
CLI leaves Product files, the Git index and host state intact.
[Shared Planning graph](planning-workflow.md#planning-graph-for-assessments)

Append the supplied observation and evidence locators to the existing body without replacing
earlier findings. The body provides inspectable evidence under the Planning model. The command
uses the structured recorded state to guard the transition and leaves the semantic comparison
of observed evidence to the operator. This also covers records created before these commands.
A native change document uses `create` with the assembled frontmatter and body for add.
Include the corresponding reservation record update in that change document.
For state transitions, use one `edit` per record with its current concept identity, a
`replace` patch at `/state`, and the updated body. Record the whole owner chain change together
in one native change document.

Use native `changeset plan` and `changeset apply --expect` for the resulting single-bundle
change, with required ontology validation and the applicable Product reference scope. The
[guarded publication adapter](#guarded-publication-ownership) connects the caller's submitted
guard to the native changeset. On a precondition rejection, output the known authoritative
state when available. Keep the native operation's recovery information when it signals
interruption. The authorized operator runs native recovery before retrying. A pending recovery
prevents using a visible record as proof of publication or a same-effect retry.

```sh
okf --bundle-id consumer.delivery changeset plan --require-ontology-gate \
  --scope-bundle consumer.product --from "@$changeset" --json
okf --bundle-id consumer.delivery changeset apply --require-ontology-gate \
  --scope-bundle consumer.product --expect "$scope_guard" --from "@$changeset" --json
git status --short -- delivery/
git diff --check -- delivery/
```

The native example shows validation and guarded publication. Use the native preview's
`base_digest` as `scope_guard` with the same validation scope. Centimane derives its change document
from stable IDs and checked lifecycle inputs and carries that native guard inside its own base
value. Use native recovery and re-read the actual records after
interrupted publication. Inspect new untracked record contents explicitly. Git observes the diff and
delivered evidence. It is outside the native publication boundary.

`cli/src/plan_add.rs` calculates issuance bounds and equivalent creation retries.
`cli/src/plan_exchange.rs` normalizes flag and JSON inputs. The shared Planning reader and
publication adapter supply the checked consumer scope and guarded changeset.

### Guarded publication ownership

A single publication adapter owns the native changeset boundary for Start, Complete, Add and
Depend.
The operation-specific code supplies the selected Planning bundle, the checked selection and
baseline, the full native reference-validation scope, and one version 1 native change document.
The lifecycle operation owns the transition, affected record set and
assembled document. Add also owns the allocator and reservation update. These computations can
be tested against captured inputs and compared with a native preview before enabling writes.
[Publication and retry contract](../../architecture/knowledge-model/planning-lifecycle.md#publication-and-retry)

The adapter uses the shared native command and stream framing from the
[Planning reader](planning-workflow.md#native-reader-and-identity-ownership) with explicit
write-result interpretation. Centimane's opaque string `base` carries the selected registered
Planning identity, the exact reference-validation scope and the native guard. Encode and
decode these fields together with a format version. Reject a malformed base, a different
primary selection or scope missing a reference bundle required by the submitted change.
Keep the same Product bundle IDs in the same canonical order for native validation and
publication. The token confers no process access or authority.

Before issuing a guard in a preview or preparation result, derive the scope of qualified
ontology references that the native write gate will examine. For a state-only change, that includes
the external typed references retained anywhere in the selected Planning bundle, including those
on the applicable owning Increments. An operation that creates references also includes their
targets. Obtain the retained target identities from the selected Planning bundle's native graph.
Its `reference_rule` identifies ontology references even when the target has yet to be examined.
The validation scope contains the required target bundles in a canonical order. Resolve the
observed revision or working-tree provenance of each validation bundle under the guarded
baseline and report it in the examined scope. Reading declarations and prose links have their
own acquisition and provenance rules.
[Scope exchange](../../architecture/coordination/cli-assessments.md#prototype-exchange)

Verify the derived scope and the Planning data used for the result against a native
`changeset digest` bracket with that exact scope. Recheck the derived scope from the bracketed
reads, then use the same scope for the subsequent native preview. If the necessary scope changes
or the scoped guard cannot be established, withhold the guard and report the reason. Preserve
findings and contexts whose acquisition can be verified independently. Ordinary read bracket
limits still apply.

On apply, match the caller's original guard against current inputs under the preserved
validation scope, and check the preview against the same guard. Pass its original digest to
`changeset apply --expect` on the checked selection with the same validation scope and change
document. A confirmed subset uses the preparation's validation scope, even if it covers
additional prepared records. Require a fresh checked decision if the relevant scope changes
or a stale guard is rejected. The adapter owns publication mapping and the exchange layer
serializes the result and maps exits.

Native OKF 0.6.11 required explicit validation scope for retained qualified Specification references
with the ontology gate enabled. An isolated state-only preview editing one WorkItem and its Planned
owner also required the Product bundle referenced by an untouched peer WorkItem. The same rejection
occurred with either manifest policy or the explicit gate flag. A body-only logical link did not
require validation scope. The native preview digest matched the digest acquired with the complete
validation scope and differed from the Planning-only digest. Identical files in a second consumer
root and changed registered aliases produced different guards.

Treat a known stale base or other established precondition refusal as a rejected effect.
A preview reports the checked base value for subsequent publication. Report committed
only from a native completion with established publication. An interrupted, lost or contradictory
native result that leaves publication uncertain exits `1` and identifies the affected bundle
and recovery need in the diagnostic. Retain native recovery information and inspect the current
effect before another write. A retry that encounters existing records takes the operation's
specified reconciliation path. Recover pending effects before inferring a same-effect Add.
Product reads, host execution, Git staging and the delivery of the CLI report are outside the
native Planning transaction. An output failure after a native apply calls for current-state
inspection before repeating an effect.

Use a consumer fixture for the shared adapter check. Prepare two WorkItems with one owner and
different qualified Product Specification references. Submit one observed start using the original
scoped guard. Its state and applicable ancestor state record the observed start while the
unconfirmed item remains Planned. Give the Planned owner and an unselected record additional
qualified Specification references. A preview must cover these retained references. A publisher that
drops the unconfirmed item's validation bundle changes the native guard and fails this check. Repeat
from the original preparation with an intervening Planning edit or changed validation registration.
The native guard must refuse the intended write and preserve the intervening edit and all earlier
evidence. Include an interrupted or missing native completion and require effect inspection or
recovery before retry. Repeat in another registered plan sharing fixture IDs. Compare Product
records and the Git index. Complete, Add and Depend reuse this adapter and retain their own
transition and retry checks.

## Lifecycle regression checks

Use one disposable consumer checkout with differently registered Product and Planning bundles.
Replay the [two-builder example](#consumer-example) and compare guarded native changes with the
public Centimane commands using the same plan, observations and expected effects. For command
adoption comparisons, account for caller preparation, invocations, elapsed time and repeated error
or recovery cost. The commands work from the consumer catalog without render configuration or a
host selector. The Planner and Orchestrator retain the actual authorization and handoff decisions.
The public lifecycle tests are in `cli/tests/plan_add.rs`, `plan_depend.rs`, `plan_start.rs` and
`plan_complete.rs`.
[Public interface checks](../runtime/cli.md#equivalent-inputs-and-reports)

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

### Check preparation and start

- Create two contributions using native authoring, then replay with Add. Use the same execution file
  for Parallel and Prepare dispatch, and compare the standalone contexts. Verify the briefs,
  prerequisite obligations, assessed writes and declared readings. Distinguish a known hold from a
  missing observation. Known overlap blocks the batch and missing pair evidence leaves it unknown.
  Both cases preserve the independently ready contexts. A missing exact reading makes its item
  unknown and preserves its partial context and the ready peer. The Orchestrator sets authorized
  paths separately. Preparation leaves Planning and host state intact.
- Record both starts and then replay from the same pre-start state with only one observed start.
  Use the original preparation guard in each run. Expect individual observations, preserved progress
  and one transition for the common still-Planned owner. The unconfirmed item stays Planned in the
  second run. Put retained typed references in different Product bundles on the two WorkItems,
  the Planned owner and an unselected record. The subset publication carries the complete validation
  scope. Each examined validation bundle reports the observed revision or working-tree marker.
- Retarget a validation bundle or change the Planning baseline, including by concurrent reparenting.
  The previous guard must refuse the write. Duplicate transitions preserve existing progress and
  observations. Reconcile actual owners and confirmed starts before preparing a fresh write.

### Check completion and recovery

- Record the local WorkItem check and confirm its owner stays Active with an open checkpoint.
  Submit only direct members as Increment evidence and expect refusal. Present a readable receipt
  for a local member check and verify that the operator keeps the Increment open. After establishing
  each required outcome or authorized disposition and the separate combined result, complete the
  Increment. For a shared evidence file, identify and inspect the distinct combined result.
- Exercise unavailable prerequisite, ownership and check evidence. Retry a completed scope and
  expect the existing Done record and direction to inspect the earlier evidence. Compare equivalent
  request and report forms, including stale-base rejection. Simulate native failure before
  publication and interruption with an unresolved effect. Inspect recovery and actual records and
  Git before retry. Check that Product and the Git index remain intact.
- Check the applicable installed Plan Work and Orchestrator paths when adopting a lifecycle command
  or changing how a skill invokes it. Retain the native counterpart as a checked reference and keep
  operational examples current. Isolated component results and simulated starts support their
  observed scope. The comparisons identify the separately observed installed and live handoffs.

## Consumer example

In a consumer project with a bundle named `consumer.delivery`, the Planner prepares
`INVOICE` to export a downloadable CSV. The CSV writer contribution is `INVOICE-2` and the
download filename contribution is `INVOICE-3`. Create the two contributions before exercising
the handoff commands.

### Preview and add the contributions

In this Add replay, `INVOICE-1` was retired and the fixture's established reservation has counter
one for the `INVOICE` prefix. Preview and apply each WorkItem in sequence with its proposed ID and
base. To replay with a native changeset, use the same reservation and authorized records.
[Native establishment and issuance](planning-workflow.md#establish-the-reservation-and-issue-through-native-okf)

The CSV brief names the writer and its row-format test. `format-reading.json` contains the
declared section needed for that test.

```json
[
  {
    "concept": "okf://consumer.product/contracts/csv",
    "heading": ["Invoice CSV", "Empty exports"],
    "purpose": "Check that an empty export retains its header."
  }
]
```

For this replay, save the JSON body text below in `format-brief.md`, including its final newline.
The flag and JSON requests use the same brief, resource and reading.

```sh
centimane plan add --bundle-id consumer.delivery --kind work-item --title 'Format CSV rows' \
  --slug csv --parent INVOICE --body-file format-brief.md \
  --write-resource src/export/csv.rs --reading-file format-reading.json --dry-run --json \
  > format-preview.json
centimane plan add --request - --dry-run --json <<'JSON'
{
  "operation": "add",
  "scope": [{"bundle": "consumer.delivery"}],
  "input": {
    "kind": "work-item",
    "title": "Format CSV rows",
    "slug": "csv",
    "parent": {"bundle": "consumer.delivery", "planning_id": "INVOICE"},
    "body": "Format invoice rows in the CSV writer. Run the row-format test. The export checkpoint belongs to INVOICE.\n",
    "write_resources": ["src/export/csv.rs"],
    "reading": [
      {
        "concept": "okf://consumer.product/contracts/csv",
        "heading": ["Invoice CSV", "Empty exports"],
        "purpose": "Check that an empty export retains its header."
      }
    ]
  }
}
JSON
```

Both exit `0` with a preview naming `INVOICE-2`, its proposed path, a Planned after-state
and the observed baseline. Read the preview and pass its base unchanged when applying.

```sh
add_base=$(jq -er '.result.base | strings' format-preview.json)
centimane plan add --bundle-id consumer.delivery --kind work-item --title 'Format CSV rows' \
  --slug csv --parent INVOICE --body-file format-brief.md \
  --write-resource src/export/csv.rs --reading-file format-reading.json \
  --planning-id INVOICE-2 --expect "$add_base"
okf --bundle-id consumer.delivery show increments/invoice/tasks/INVOICE-2-csv
okf --bundle-id consumer.delivery show identity-reservations
```

For JSON apply, include the same `planning_id` and `base` in `input` and omit `--dry-run`.
An intervening Planning edit rejects a new issuance with `changed-baseline` and exit `2`.
Following an unresolved publication, inspect and recover the native changeset before retrying.
An equivalent retry with the original inputs after a path-only move reports `already-recorded`
at the current path.

Repeat for the filename contribution using the next preview ID, `INVOICE-3`. Its
slug is `naming`, its assessed resource is `src/export/naming.rs` and its reading file selects the
default filename rule.

### Prepare the two assignments

From the consumer checkout, confirm both WorkItems are unassigned and have clear holds and settled
scopes. Check free builder capacity and relevant writers and reservations, including those outside
the Increment. These are distinct file writes in the same repository context. Save the applicable
live observations in `execution.json` and use the same file for both reads. The example has two free
slots and an observed empty writer and reservation inventory. Its evidence locator refers to the
Orchestrator's observations for this window.
[Shared execution shape](planning-workflow.md#compare-current-execution-evidence)

```json
{
  "evidence": "execution-observations.md#invoice",
  "active_writers_complete": true,
  "active_writers": [],
  "candidates": [
    {
      "work_item": {"bundle": "consumer.delivery", "planning_id": "INVOICE-2"},
      "assignment": "unassigned",
      "hold": "clear",
      "scope": "settled"
    },
    {
      "work_item": {"bundle": "consumer.delivery", "planning_id": "INVOICE-3"},
      "assignment": "unassigned",
      "hold": "clear",
      "scope": "settled"
    }
  ]
}
```

```sh
centimane plan parallel --bundle-id consumer.delivery --increment INVOICE --builders 2 \
  --execution-file execution.json
centimane plan context --bundle-id consumer.delivery --record INVOICE-2
centimane plan prepare-dispatch --bundle-id consumer.delivery --record INVOICE-2 --record INVOICE-3 \
  --execution-file execution.json --json > prepared.json
```

Parallel confirms both WorkItems. Preparation reports a ready batch and each ready item's brief,
selected passages and source attribution. Review its scope and current evidence before using the
handoff. With an overlapping write, the batch is blocked and both contexts remain available. With
missing pair evidence, the batch is unknown and both contexts remain available. With otherwise
compatible writes and a missing declared heading, the affected item has an incomplete context and an
unknown item result. Its peer retains a ready context.

For a standalone brief, use `centimane plan context`. For dispatch, the Orchestrator establishes the
allowed paths and checks current ownership and timing before making the handoff through the host.
Inspect `prepared.json` and keep the preparation report for recording the observed starts.

<a id="proposed-lifecycle-write-replay"></a>

### Record the confirmed starts

Begin from the prepared, pre-start fixture. After both contributors confirm they have begun,
write `starts.json` with their individual identities, evidence locators and progress. The values
below belong to the fixture. For an actual handoff, use the actors and recoverable observations
from the current host.

```json
[
  {
    "record": {"bundle": "consumer.delivery", "planning_id": "INVOICE-2"},
    "started_by": "builder:csv",
    "evidence": "evidence/csv-start.json",
    "progress": "The contributor confirmed the start of CSV formatting."
  },
  {
    "record": {"bundle": "consumer.delivery", "planning_id": "INVOICE-3"},
    "started_by": "builder:naming",
    "evidence": "evidence/naming-start.json",
    "progress": "The contributor confirmed the start of file naming."
  }
]
```

Extract the opaque guard from the preparation report. Run the apply after the preview shows the
expected records and transitions.

```sh
base=$(jq -er '.result.base | strings' prepared.json)
centimane plan start --bundle-id consumer.delivery --starts-file starts.json --expect "$base" --dry-run
centimane plan start --bundle-id consumer.delivery --starts-file starts.json --expect "$base" --json
```

A consumer using the compound request can submit the same observations and guard. Use this form as
an alternative to the flag-based submission.

```sh
jq -n --arg base "$base" --slurpfile starts starts.json \
  '{operation: "start", scope: [{bundle: "consumer.delivery"}],
    input: {starts: $starts[0], base: $base}}' > start-request.json
centimane plan start --request start-request.json --json
```

A committed result reports both Active WorkItems and one Active shared owner. Read back their state
and progress with native OKF. In the example's clean fixture, inspect the working-tree diff and
check the index.

```sh
okf --bundle-id consumer.delivery show increments/invoice
okf --bundle-id consumer.delivery show increments/invoice/tasks/INVOICE-2-csv
okf --bundle-id consumer.delivery show increments/invoice/tasks/INVOICE-3-naming
git diff --check
git diff -- delivery/
git diff --cached --exit-code
```

Replay from the original fixture with a fresh preparation report for that run. If only one start
is confirmed, include only that entry and pass the whole preparation guard unchanged. The other
WorkItem stays Planned. On `changed-baseline` or `inspect-existing-effect`, check current owners,
progress and host observations before preparing a fresh authorized request. If publication is
unresolved, inspect the selected bundle's native transaction. If a write is pending, the
authorized operator runs `okf --bundle-id consumer.delivery changeset recover`. Re-read the
affected records and inspect the diff and original host observations before any resubmission.
[Native guarded publication and recovery](#storage-and-native-reference)

<a id="proposed-completion-replay"></a>

### Record the checked outcomes

Save the CSV writer's checked outcome in `csv-outcome.md` and its evidence in
`evidence/csv-test.txt`. Preview the one-record transition and inspect the remaining owner
checkpoint before applying. These flag and JSON previews use the same WorkItem and observations.

```sh
centimane plan complete --bundle-id consumer.delivery --record INVOICE-2 \
  --outcome-file csv-outcome.md --evidence evidence/csv-test.txt --dry-run --json > csv-preview.json
jq -n --rawfile outcome csv-outcome.md \
  '{operation: "complete", scope: [{bundle: "consumer.delivery"}],
    input: {record: {bundle: "consumer.delivery", planning_id: "INVOICE-2"},
      outcome: $outcome, evidence: ["evidence/csv-test.txt"]}}' > csv-request.json
centimane plan complete --request csv-request.json --dry-run --json
```

Both previews exit `0`. JSON reports `result.status` as `preview` and a single proposed
Active to Done transition for `INVOICE-2`. It includes `result.base` and the still-Active owner
and checkpoint in `result.remaining`. The text report gives the same transition, checkpoint and
guard. Take the guard from the preview when recording the result.

```sh
complete_base=$(jq -er '.result.base | strings' csv-preview.json)
centimane plan complete --bundle-id consumer.delivery --record INVOICE-2 \
  --outcome-file csv-outcome.md --evidence evidence/csv-test.txt --expect "$complete_base"
```

A committed result reports only `INVOICE-2` moving to Done. Read it and its owner with native
OKF to verify the evidence and states. Repeat with the checked naming outcome and a new preview
for `INVOICE-3`. Once both outcomes are recorded, run the joined export check through the consumer
read path. Record the observed CSV bytes and filename in `integration-outcome.md` and
`evidence/integration-test.txt`.

```sh
centimane plan complete --bundle-id consumer.delivery --record INVOICE \
  --outcome-file integration-outcome.md --evidence evidence/integration-test.txt \
  --dry-run --json > integration-preview.json
complete_base=$(jq -er '.result.base | strings' integration-preview.json)
centimane plan complete --bundle-id consumer.delivery --record INVOICE \
  --outcome-file integration-outcome.md --evidence evidence/integration-test.txt \
  --expect "$complete_base" --json
okf --bundle-id consumer.delivery show increments/invoice
git diff --check
git diff -- delivery/
git diff --cached --exit-code
```

A request supported solely by the two member records yields
`separate-checkpoint-evidence-required` and preserves the Active Increment. A valid combined
result records the Increment's own Done transition. A duplicate or stale request yields a refusal.
Read the current state and evidence before submitting another request.
