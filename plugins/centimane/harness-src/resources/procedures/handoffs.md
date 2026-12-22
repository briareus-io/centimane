---
type: Guidance
title: Illustrative handoffs
description: >-
  Recorded dispatch procedure and handoff examples for elicitation, Builder return and
  advice.
---
# Illustrative handoffs

Use the recorded dispatch sections to prepare a handoff, record confirmed starts or reread a brief.
The examples use hypothetical data. Use current facts in a live handoff and leave unknowns explicit.
Existing contracts and role authority govern actual work.

## Elicitation handoff

For a hypothetical export request: outcome — an authorized user exports a selected report; bounds —
current report data only, with scheduling outside scope. Criterion — the exported rows match the
selected report and filters. Open question — which file formats must be supported? Route that
question to the user and any architecture choice to the Architect; do not invent an answer.

## Dispatch

For a hypothetical bounded correction, give the Builder the expected behavior and exact writable
scope, current authoritative request or applicable Product definitions, applicable assignment/basis,
actual ownership or exclusive dispatch boundary, selected checks and authorized delivery
destination. For example: fix the named filter within the assigned files, check the selected report
and an empty result, and return the candidate for the specified branch. Populate paths, identities,
source revisions and ownership facts from the actual assignment; a brief does not itself reserve
ownership.

When the WorkItem already records an observed start by another actor, establish before dispatch
whether that writer has stopped or released its claim and which effects it left. State in the brief
whether the recipient replaces or continues that start, and give the observed state to continue
from. If ownership cannot be established, hold the dispatch and report the open condition. Assign
parallel OKF writers disjoint bundles or sequence their writes.

### Recorded WorkItem handoff

From the consumer checkout, select the registered Planning bundle and WorkItems. In this
hypothetical invoice project, the archive plan can use the same Planning IDs. Collect the current
assignment, hold, settled scope, writer and reservation observations using Plan Work. This example
assumes current observations show both items unassigned, clear and settled, with no relevant
writers or reservations. Finish the Planning writes needed for dispatch before preparation, then
refresh the observations and save them in `execution.json`. Store supporting evidence in a
non-concept format such as JSON or plain text before preparation. Record later confirmed launch
observations in Start, without changing the prepared baseline.

```json
{
  "evidence": "evidence/dispatch-observations.json",
  "candidates": [
    {
      "work_item": {"bundle": "invoice.planning", "planning_id": "EXPORT-2"},
      "assignment": "unassigned",
      "hold": "clear",
      "scope": "settled"
    },
    {
      "work_item": {"bundle": "invoice.planning", "planning_id": "EXPORT-3"},
      "assignment": "unassigned",
      "hold": "clear",
      "scope": "settled"
    }
  ],
  "active_writers": [],
  "active_writers_complete": true
}
```

When readiness is unknown because execution observations are missing, identify which facts need
observing. Put available assignment, hold and scope facts on the selected WorkItem's row in
`candidates`, and current writers and reservations in `active_writers`. Set
`active_writers_complete` only when the observations establish complete coverage. Leave unknown
facts omitted, obtain the missing observations, then rerun preparation with the updated file.
Use the same file for Parallel while its observations still apply.

Before preparing dispatch, follow “Check declared readings before retrieving them” in the shared
project guidance procedure for all selected WorkItems. Prepare only the items whose full declared
reading set can be retrieved within the checked source scope.

```sh
centimane plan parallel --bundle-id invoice.planning --increment EXPORT --builders 2 \
  --execution-file execution.json
centimane plan prepare-dispatch --bundle-id invoice.planning --record EXPORT-2 --record EXPORT-3 \
  --execution-file execution.json --json
```

If Parallel used an explicit comparison repository, run the compound request from the consumer
checkout with `centimane plan prepare-dispatch --request <file> --json`. Set `operation` to
`prepare-dispatch`. Add separate
entries in `scope` for the Planning bundle and the same absolute `repository` returned in
`result.comparison_repository`. Supply selected WorkItem selectors in `input.records` and the
current execution file contents in `input.execution`. Confirm the repository in `scope.examined`
before using the preparation.

Use the JSON report to check the intended launch. Confirm `result.batch.status` for a joint
launch and `result.items[].status` for each selected WorkItem. Inspect each item's `scope`,
`findings` and `context`, including the brief, prerequisites, assessed writes and actual readings.
An unavailable reading gives its locator, reason and code. Preserve independently usable passages
and hold the affected action. Before launching, require complete applicable `scope`, complete
required governing material and a usable `result.base` for this preparation. A batch and its
items can all be ready while a retained Product owner makes the report's scope incomplete and
leaves the base absent. Hold the launch in that case. Run a fresh preparation with its own complete
scope and checked base before separately launching an eligible peer.

Confirm the selected native role, the target's model and effort pair or existing configured binding,
live conditions, authorized paths and timing. Carry the governing source and required host and
checkout into the brief. Tell a fresh recipient whether to use the same checked source observation
or the state current when they act. For the same observation, send the relevant delivered rows with
their original text, qualified source, working-tree or exact revision status, heading and purpose. A
route to retrieve the same observation is sufficient when the recipient can use it. For
current-source work, refresh affected facts, scope and passages when currentness is uncertain. Carry
applicable instructions and unresolved findings through a route the recipient can use. The
Orchestrator launches and records confirmed starts.

For a WorkItem's declared Increment `Method`, carry the checked heading and its source in the
owning Planning bundle. Read it within the assignment's scope. For a declared project guidance
reading, follow “Carry guidance in a handoff” in the shared project guidance procedure. Establish
the applicable decision, strict check and source scope before relying on the passage. A same-source
recipient can reuse the checked observation under that procedure; a current-source recipient
refreshes it as required. A carried reading neither expands write authority nor replaces the
recipient's required early listing.

For detached passages, preserve relative links as authored and retain the containing concept's
qualified source. Resolve a governing link from that concept in the checked source state. Confirm
its full target heading separately with a checked exact-section read. Link resolution can succeed
when the document exists and the fragment is missing. When an exception governs the work, include
its exact qualified passage as a separate declared reading and deliver it to a recipient who lacks
lookup access. If that text or its applicability remains unresolved, identify the requirement and
hold its dependent action.

### Check the shared implementation checkout

The dispatcher names the expected worktree, attached branch or checkout mode, and implementation
revision. State whether the revision must match exactly or whether a descendant is permitted. For an
allowed descendant, identify the ancestor, the permitted advances and the protected reads and
writes. Name relevant non-Git inputs and where to confirm their current values and ownership. For
example, the CSV Builder might accept a coordinator's Planning-only start commit and a checked
naming contribution while the CSV contract and writable source paths remain protected. Carry these
conditions in the brief, including for a direct assignment that shares a checkout.

Before the first dependent action, the recipient checks the actual facts against the brief.

- Identify the root with `git rev-parse --show-toplevel`, the branch with
  `git symbolic-ref --quiet --short HEAD`, and the tip with `git rev-parse HEAD`. A detached HEAD
  needs to match an explicitly requested checkout mode. In exact mode compare the full tip to the
  assigned revision. In descendant mode, use
  `git merge-base --is-ancestor "$implementation_base" "$implementation_head"` and inspect the
  commits and paths in `git log --name-status "$implementation_base..$implementation_head"`.
  Confirm that the observed advances satisfy the brief.
- Inspect committed differences with `git diff "$implementation_base" "$implementation_head"`,
  staged differences with `git diff --cached`, and unstaged differences with `git diff`. Use
  `git --no-optional-locks status --short --untracked-files=all` to find relevant untracked inputs
  and check any applicable ignored inputs separately. Compare each applicable layer with the
  expected protected paths and state. Check non-Git inputs and writer ownership with their
  responsible owners.
- Keep inspection read-only and leave refs in place. Check again when the tip or a governing input
  may have changed before the next dependent step. Report the observed state, which action waits
  and the specific reason for a mismatch or unknown. Reconcile with the responsible contributor
  while eligible independent work continues.

The Git condition governs the recipient's implementation. Planning publication uses its own checked
Prepare Dispatch base, including when the recipient can proceed on a Git descendant.

### Record confirmed starts

Use the same checked `result.base` from preparation. It is a JSON string containing the serialized
base. Extract its raw value, for example with `jq -er '.result.base | strings'`, and pass it unchanged
to `--expect "$base"`. A missing value leaves the start pending. The original guard still applies
when only the permitted Git revision has advanced. Recheck the applicable launch conditions and
actual host observations before recording starts. If those conditions or the preparation basis
changed, reconcile the actual effects and current state first. Assemble one `starts.json` with a
separate observed actor and evidence for each confirmed WorkItem in this prepared batch. Record
the confirmed launch observation in each entry’s `progress` or referenced `evidence`; preparation
alone is not a launch observation. This hypothetical handoff includes two confirmed starts.

```json
[
  {
    "record": {"bundle": "invoice.planning", "planning_id": "EXPORT-2"},
    "started_by": "builder:csv",
    "evidence": "evidence/csv-start.json",
    "progress": "The contributor confirmed the start of CSV formatting."
  },
  {
    "record": {"bundle": "invoice.planning", "planning_id": "EXPORT-3"},
    "started_by": "builder:naming",
    "evidence": "evidence/naming-start.json",
    "progress": "The contributor confirmed the start of file naming."
  }
]
```

```sh
centimane plan start --bundle-id invoice.planning --starts-file starts.json --expect "$base" --json
```

If just one start was confirmed, include only that entry and keep the original base. Check the
result and read the affected WorkItems and owning Increments through native OKF. Confirm each
submitted WorkItem is Active with its own attributable start. A still-Planned shared owner
transitions once, retains earlier progress and links each contributing start. Verify that an
unconfirmed peer retains its prior state and has no contribution from this batch. For a direct
Increment start, submit its observed integration start individually with a checked base.

If the base is stale, read the actual records and reconcile them with current ownership and the
host observations before obtaining a fresh base and submitting any remaining starts. Inspect the
recorded evidence for a refused transition. If publication is unresolved, inspect the native
transaction. Run `okf changeset recover` for the selected bundle when recovery is pending, then
reconcile recorded and observed effects.

When Start is unavailable, assemble a native version 1 changeset covering just the confirmed
WorkItems and their applicable Planned owning Increments. Preview it with the native ontology
gate and the full scope of retained typed references. Inspect the preview and set `scope_guard`
from its `base_digest`. Apply the same document with that guard and validation scope. In this
example all retained typed references use `invoice.product`.

```sh
okf --bundle-id invoice.planning changeset plan --require-ontology-gate \
  --scope-bundle invoice.product --from @confirmed-starts.json --json
okf --bundle-id invoice.planning changeset apply --require-ontology-gate \
  --scope-bundle invoice.product --from @confirmed-starts.json --expect "$scope_guard" --json
```

### Reread a brief

For a standalone reread, or as a fallback after checking readiness and compatibility when
preparation is unavailable, follow “Check declared readings before retrieving them” in the shared
project guidance procedure before retrieving each relevant brief with `plan context`.

```sh
centimane plan context --bundle-id invoice.planning --record EXPORT-2
```

Use the report's record identity, authored brief, prerequisite findings, write resources and
declared passages for the assignment. Read the text report to its `End of WorkItem context` line;
without that line you have not seen the whole report. The text shows passages in full while they fit
its size target and defers the rest with an exact `Read:` command; check the index for deferred
readings, including governing rules. A deferred row is resolved, not unavailable. Fetch each
deferred passage your decision needs with its `Read:` command within the assigned and checked
source scope, and hold the dependent action if you cannot. Apply the project guidance procedure
before fetching or relying on a rule passage. If the report unexpectedly returns rule text outside
the lookup route, follow its recovery procedure.
`Read:` reads a working-tree source as it is when you run it. To forward the same examined text to
a recipient, use `--json` or `--full`. In JSON, check `scope` and `result.context.reading_status`
and review each row in `result.context.reading`. Use the delivery and relative link checks above.
Investigate unavailable readings before dependent work. A delivered report can contain incomplete
findings or unmet prerequisites. Confirm current eligibility, ownership and delivery authority.
Recheck the role, binding and required checks. For a shared checkout, reread the handoff's Git
condition and protected inputs, then [check the actual checkout](#check-the-shared-implementation-checkout).
Prepare a managed launch with a fresh Planning guard.

If `plan context` is unavailable or a reading declaration prevents safe compilation, use native
OKF to locate the WorkItem in the selected plan and read its authored brief. Follow the permitted
declared locators in order and restrict each read to the
registered bundle and exact concept, subject to the same project-guidance lookup and checked
handoff requirements above. A whole-body selection uses `show` without `--section`.
For a heading selection, supply its full JSON path. For example:

```sh
okf --bundle-id invoice.planning search --field planning_id=EXPORT-2 --full-scan
okf --bundle-id invoice.planning show /increments/export/tasks/EXPORT-2-write-csv
okf --bundle-id invoice.product show /contracts/csv --section '["Invoice CSV","Empty exports"]'
```

Inspect all named prerequisites and report missing text with its locator, heading and purpose. These
individual native reads identify their own examined sources and outcomes. Verifying a common
working-tree baseline across successive reads of one bundle requires a matching native selection and
digest before and after its reads.

### Keep the handoff record bounded

A Planning record that a session reads to resume work (the target's handoff record) carries the
current state, the next eligible item, open items and pending decisions. Put per-batch narrative in
the Git commit or in a log that is not loaded by default, and link to it. When you update a record
that has grown beyond this shape, compact it in the same handoff: keep current facts and links, and
move superseded narrative out. A session-sized WorkItem rarely needs compaction. A WorkItem record
that keeps accumulating batches, audits or decisions across sessions is oversized; propose a split.
Move pending owner decisions to the Product concepts that own them and shared methods to the
Increment body.

## Builder return

Carry the original user outcome and acceptance into the handoff. Identify the scope the user agreed
for an example, fixture or walkthrough. Keep the broader outcome in view unless the user explicitly
changed it. For each material outcome, record what was actually delivered or observed, who produced
it and where the evidence can be checked. For a result that depends on several transitions,
distinguish actions performed by the system from any manual intervention. Name the actor and
observed effect of a material intervention and relate it to the pending work or criterion. Identify
remaining outcomes and their next action.

Keep the return compact. Give the exact candidate and current delivery state and destination, the
actual contributors and check configuration, and the observed outcomes. List open findings or
unexecuted checks with their effect and next action. Mention retained ownership or friction when it
affects the handoff. Link to existing evidence for the check details. List proposed changes to other
Planning records separately, each with its target record and the evidence that prompted it.

For reproducible fixtures, use repository-relative references or setup with placeholders for the
checkout and scratch root. Keep actual scratch paths in the private handoff, outside Planning, and
keep assessor-only material outside the fixture the worker receives.

## Advice

For a hypothetical choice between synchronous and queued export, identify the decision and mandate,
the alternatives, relevant source identities and counterevidence, and the tradeoffs in latency,
complexity and reversibility. Recommend one only with its conditions and remaining uncertainty;
identify any owner decision still needed. The recommendation does not itself authorize a change or
accept a completion deviation.
