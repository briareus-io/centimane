---
type: TechnicalDesign
title: Planning lifecycle command walkthrough
description: Flag and JSON examples through creation, handoff, starts and completion.
refinement: Sketched
implementation: Implemented
realizes:
- /architecture/knowledge-model/planning-lifecycle
status: draft
---
# Planning lifecycle command walkthrough

## Consumer example

In a consumer project with a bundle named `consumer.delivery`, the Planner prepares
`INVOICE` to export a downloadable CSV. The CSV writer contribution is `INVOICE-2` and the
download filename contribution is `INVOICE-3`. Create the two contributions before exercising
the handoff commands.

### Preview and add the contributions

In this Add replay, `INVOICE-1` was retired and the fixture's established reservation has counter
one for the `INVOICE` prefix. Preview and apply each WorkItem in sequence with its proposed ID and
base. To replay with a native changeset, use the same reservation and authorized records.
[Native establishment and issuance](./workflow.md#establish-the-reservation-and-issue-through-native-okf)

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
[Shared execution shape](./parallel-assessment.md#compare-current-execution-evidence)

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
[Native guarded publication and recovery](./commands.md#storage-and-native-reference)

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
