---
type: TechnicalDesign
title: Planning handoff and outcome commands
description: Prepare dispatch, Start, Complete and their regression checks.
refinement: Sketched
implementation: Implemented
realizes:
- /architecture/knowledge-model/planning-lifecycle
status: draft
---
# Planning handoff and outcome commands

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
[Execution evidence](./parallel-assessment.md#compare-current-execution-evidence)

Return `result.items`, each with the selected `record`, `status` (`ready`, `blocked`, or
`unknown`), and `findings` with evidence and reasons. For each otherwise ready item, compile
`context` using the same logic and result shape as `plan context` and include it exactly once.
Its brief includes the authored contribution, checks, Product links, prerequisite observations,
and assessed expected writes. Use the prerequisite observations already collected for the
readiness check. Include the actual text of declared readings and scope their results to each
item. Reuse a successful read of the same concept section against the same observed source
version when several items request it. Each item still gets its own attribution and purpose.
The JSON report carries every resolved passage. The multi-item report can contain material outside
an individual recipient's permitted scope. The Orchestrator selects the recipient's authorized
context and checks that its needed readings actually reach that recipient, including deferred
governing passages and separately consulted project guidance. The text report applies the Context
report target of about 24,000 characters to each item's context separately, and `--full` shows every
passage inline.
[WorkItem context design](./work-item-context.md) ·
[Text presentation](./work-item-context.md#present-the-text-report)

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

The public command uses the computation in
`cli/src/plan_prepare.rs`. The shared Planning reader supplies the graph and the brief reads.
The shared Parallel assessment supplies prerequisite and live readiness findings and write
comparison. The shared context compiler delivers each prepared item's brief and passages.
[Planning reader](./graph.md#native-reader-and-identity-ownership) ·
[Context composition](./work-item-context.md#rust-composition-for-context)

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

Start's calculation is in `cli/src/plan_start.rs` and the
native boundary in `cli/src/plan_publish.rs`. The exchange in `cli/src/plan_exchange.rs` normalizes
the request forms, and `cli/src/main.rs` maps command outcomes to exits. The consumer fixture
in `cli/tests/plan_start.rs` exercises the public command.
[Guarded publication ownership](./commands.md#guarded-publication-ownership)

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
[Native outcome workflow](./workflow.md#record-the-outcome-and-inspect-the-change)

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
used for [contributing starts](dispatch-commands.md#start). A WorkItem completion reports its Active owner's remaining
checkpoint in `result.remaining`.
A Done target yields `inspect-existing-effect` and preserves its recorded outcome. On
`changed-baseline`, reconcile the record and evidence before obtaining another base. Recover
unresolved publication through native OKF before retrying.

The calculation is in `cli/src/plan_complete.rs`. The command uses
the exchange in `cli/src/plan_exchange.rs` and the guarded adapter in `cli/src/plan_publish.rs`.
[Guarded publication ownership](./commands.md#guarded-publication-ownership)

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
