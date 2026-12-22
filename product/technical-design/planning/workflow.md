---
type: TechnicalDesign
title: Planning with native OKF and Git
description: Author, hand off, resume and complete Planning work in the consumer bundle.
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
are under `package/harness-src/resources/distribution/`. The package build supplies those
templates through the Adopt skill's declared resources for the selected host. A consumer can adapt
the Product target qualifiers to its own catalog and types.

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
[Planning command interface](../../architecture/coordination/cli-assessments.md#planning-command-interface)

Context compilation reduces repeated model-mediated retrieval and retains exact passage provenance.
Prepare Dispatch combines the same context with individual readiness, batch compatibility and a
checked preparation base. Complete assembles a guarded change for the caller's checked outcome.
The commands automate repeated joins and edits while preserving the authorized actor's decisions.
[Complete command design](./dispatch-commands.md#complete) ·
[WorkItem context design](./work-item-context.md) ·
[Dispatch preparation](./dispatch-commands.md#prepare-dispatch)

Keep useful native OKF and Git examples as references to explain current mechanics, inspect the
inputs behind a result, or reproduce what can be established from those inputs. Label each reference
with its purpose and scope, and keep it aligned with the current design. For example, the native
availability query shows recorded prerequisite links and states. Assessing readiness also calls for
current assignment, hold, and resource evidence. Recover obsolete walkthroughs through Git history.

Treat command failures under the command's failure contract and report the limits of incomplete
results. Use a native fallback where the supported setup explicitly defines when to use it.
[Git-backed recovery](../knowledge/git-history.md)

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
[Issuance reservation](./authoring-commands.md#preserve-issued-ids)

## Related Planning designs

- [Planning reads](./reads.md) for checkpoints, attributed scope and exact passages.
- [Availability](./availability.md), [parallel assessment](./parallel-assessment.md) and
  [structural checks](./structure.md) for decisions about upcoming work.
- [Planning graph](./graph.md) for the shared acquisition and identity implementation.
- [Planning reconciliation](./reconciliation.md) for replanning, cancellation and retirement.
- [Lifecycle commands](./commands.md) for the guarded publication contract.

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

## Create records for dependent work

The Planner authors work in the selected canonical Planning bundle. Preview with `centimane plan add`,
then apply the selected ID and the original preview base. Read back the new record and its
reservation through native OKF. Inspect both changes before Git publication. Establish the
reservation first if the bundle has never used this allocator.
[Native establishment and issuance](workflow.md#establish-the-reservation-and-issue-through-native-okf) ·
[Add flag and JSON examples](./lifecycle-example.md#preview-and-add-the-contributions)

In this example, one Builder prepares a candidate for a skill correction and another Builder checks
the selected host outputs and prepares their changes. Both contributions serve one combined
checkpoint. The Planner can reuse a suitable existing Increment or create one for this outcome.
The Builders check the fresh render and reconcile the authorized marketplace destinations before
applying the reviewed candidate.
[Marketplace candidate application](../runtime/local-marketplace-build.md#apply-the-reviewed-candidate)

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
and brief, `--depends-on SKILL-REFRESH-1` and a `--write-resource` for each affected generated
marketplace destination. Apply the proposed ID with that preview's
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

Size each WorkItem for an executing session at its intended binding, using the target's unit and
reading, changes and check. A small known group can fit when the assessed work is bounded.
Detail a placeholder Increment when its inputs and upcoming work make planning useful, while
retaining prerequisites on its members. A shared working method belongs in the Increment's
`Method` section and each relevant WorkItem declares it in `reading`.
[Planning sizing and method](../../architecture/knowledge-model/planning-model.md)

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
[Reservation requirements](./authoring-commands.md#preserve-issued-ids)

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
[Storage and native reference](./commands.md#storage-and-native-reference)

### Record enough detail to implement and reproduce

For a marketplace render contribution, record the source paths, intended candidate and allowed
destinations, as well as the check that compares bytes and executable modes. A plausible wrong
result accepts identical bytes despite a changed executable mode. The Increment records the
combined output check against the selected destination, and the WorkItem records its local check.
A Defect identifies the incorrect observation, fixture and governing rule. Keep reusable design
and checks with their owning Product definitions after Planning records have served their purpose.
[Marketplace candidate application](../runtime/local-marketplace-build.md#apply-the-reviewed-candidate) ·
[Defects](../../architecture/knowledge-model/feedback.md#defects)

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
[Dispatch walkthrough](./lifecycle-example.md#prepare-the-two-assignments) ·
[Parallel delivery with Git and OKF](./parallel-delivery.md)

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
[native fallback](./work-item-context.md#native-fallback-and-locator-inspection) when the installed
Centimane lacks `plan context`. The Orchestrator separately checks live prerequisites, holds and
ownership of each affected path and writes the assignment if the recipient needs it later. The
assignment gives the expected outcome, relevant Product definitions, allowed paths, checks and
delivery limit. Establish exclusive ownership with the affected contributors as part of the
handoff. When Builder A confirms work has begun, record the start with the actual actor, evidence,
progress and preparation base. Read the WorkItem and owning Increment to check the recorded
state and progress.
[Confirmed start walkthrough](./lifecycle-example.md#record-the-confirmed-starts)

```sh
okf --bundle-id planning.main show "$prepare"
okf --bundle-id planning.main show "$increment"
```

The Builder sends the Orchestrator the actual candidate, selected paths, configuration, self-checks
and limits. The Orchestrator can record the handoff as a routine Planning update. It verifies that
the downstream assignee can recover the candidate and knows what remains. In this illustrative
handoff, the Builders share a checkout and hand over exclusive access to the remaining paths. Record
Builder A's checked outcome using the [completion procedure](workflow.md#record-the-outcome-and-inspect-the-change)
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
[Git-backed knowledge recovery](../knowledge/git-history.md) to inspect it. An uncommitted diff is sufficient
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
   scope and keep the complete lookup pending under the revised contract. Reuse the
   identifier-format check for the unchanged format with its applicability assessment and original
   candidate. Read back the continuation contribution and confirm its verified result is required by
   both the integration assignment and the Increment checkpoint.
3. Exercise both orders of owner release and drift reconciliation with
   `centimane plan prepare-dispatch` from matched suspended states. Verify the outstanding
   blocker remains visible and no affected handoff is issued in either order. Expect drift-first
   to isolate the owner hold. Release-first must expose unsettled scope alongside any remaining
   recorded-state blocker. Once both conditions resolve, recheck ownership,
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
[Combined check and publication](./parallel-delivery.md#assemble-check-and-publish)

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

Use [guarded native recording](./commands.md#storage-and-native-reference) on a setup
without Complete or for a supported authorized prerequisite disposition outside its request shape.
Resolve a refusal under its preconditions before recording an effect. Read the current records and
check the evidence, actual ownership and required review. Build one native edit of the selected
record with the state change and the original body plus the checked outcome and recoverable
evidence. Preview and apply with the same checked native baseline and validation scope. For a stale
or repeated request, inspect what was actually recorded and reconcile the evidence before preparing
another write. For an unresolved publication, inspect the native transaction and recover it before
reconciling and retrying.
[Flag and JSON examples](./lifecycle-example.md#record-the-checked-outcomes)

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
