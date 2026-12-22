---
type: TechnicalDesign
title: Replan, cancel and retire Planning work
description: >-
  Reassign oversized contributions, reconcile prerequisites and preserve outcomes at
  retirement.
refinement: Sketched
implementation: In progress
realizes:
- /architecture/knowledge-model/planning-model
- /architecture/knowledge-model/planning-identity
status: draft
---
# Replan, cancel and retire Planning work

## Convert an oversized WorkItem in place

This example applies the [replan contract](../../architecture/knowledge-model/planning-model.md#replan-in-place).
Increment `CATALOG` owns `CATALOG-1`, `CATALOG-2` and `CATALOG-3`, and `CATALOG-3` depends on
`CATALOG-2`. `CATALOG-2` is Active. Its executing session delivered one checked
cluster, and the remainder needs several sessions. Coordinator rollover alone prompts reassessment
of the remainder and its ability to fit one executing session. The checkpoint is unchanged, so the
Planner converts the remainder without an owner decision. Confirm that no writer is still active on
`CATALOG-2` and that its delivered work is committed before editing Planning. Hold dispatch of
`CATALOG-3` until the replan is checked. `plan depend` accepts Planning IDs and stores exact
concept paths. Set `catalog_2` to the exact concept path for the native edit.

```sh
catalog_2=/increments/catalog/tasks/CATALOG-2-pricing
```

Create the child Increment for the remainder and its first detailed WorkItem with Add, as in
[Create records for dependent work](./workflow.md#create-records-for-dependent-work). Preview each request,
inspect the proposed ID and path, then apply it against the previewed base.

```sh
centimane plan add --bundle-id planning.main --kind increment --parent CATALOG \
  --planning-id CATALOG-REST --title 'Finish catalog import' --slug rest \
  --outcome 'Every remaining catalog cluster is imported with readback.' \
  --integration-check 'Each remaining ledger row has a disposition and a readback.' \
  --body-file rest.md --dry-run --json > rest-preview.json
```

Narrow the delivered WorkItem's assignment to the checked cluster in its body, naming the
replacement, and complete it with the checked evidence.

```sh
okf --bundle-id planning.main edit "$catalog_2" --set-section 'Assignment' \
  'Import the pricing cluster. The remaining clusters moved to CATALOG-REST.'
centimane plan complete --bundle-id planning.main --record CATALOG-2 \
  --outcome-file pricing-outcome.md --evidence evidence/pricing-readback.txt \
  --dry-run --json > complete-preview.json
```

Apply the completion with `--expect` set to the previewed base. Inspect who waits on `CATALOG-2`,
including members that wait through an owning Increment, then point each dependent at the
replacement while keeping the delivered prerequisite it still uses. If `CATALOG-2` had declared
prerequisites the remainder still needs, pass them to the child Increment with `--depends-on` so
its members inherit them.

```sh
centimane plan depend --bundle-id planning.main --record CATALOG-2
centimane plan depend --bundle-id planning.main --record CATALOG-3 --add CATALOG-REST \
  --dry-run --json > depend-preview.json
```

The preview refuses an edge that would close an execution cycle and reports the witness. Its
`effect` shows `CATALOG-3` changing from met to unmet: without the added edge, `CATALOG-3` would be
available as soon as the narrowed `CATALOG-2` is Done, before the remainder exists. Apply the same
request with `--expect` set to the preview's `result.base`, then check the owner.

```sh
centimane plan check --bundle-id planning.main --increment CATALOG --json
centimane plan available --bundle-id planning.main --increment CATALOG
```

Expect `CATALOG-3` to be blocked by the Planned `CATALOG-REST` and its first member, with
`CATALOG-2` reported as met. `--set-section` replaces an existing heading only; use
`--append-body` to add a new section.

When the replaced WorkItem delivered nothing usable, cancel it with a disposition that names the
replacement, then move each dependent's edge in one change.

```sh
okf --bundle-id planning.main edit "$catalog_2" --set state=Cancelled \
  --append-body $'## Disposition\n\nNothing usable delivered. Remainder transferred to CATALOG-REST.'
centimane plan depend --bundle-id planning.main --record CATALOG-3 --add CATALOG-REST \
  --remove CATALOG-2 --dry-run --json > depend-preview.json
```

Inspect the effect of the combined addition and removal. Apply that exact request with its
previewed `--expect` base. A Cancelled prerequisite left in place makes availability report
`Unknown` until someone supplies a disposition for that edge. When Depend refuses a change,
resolve the reported issue before previewing again. If Depend is unavailable, restore access to
it before publishing changed edges. Native OKF edits cannot perform the execution-graph check.

Check structure and availability for the affected scope, and check issuance against the reservation
separately. Validate the bundle, inspect the diff and commit the replan as one Planning change.
Release the dispatch hold for each eligible dependent after these checks.

## Cancel or remove a record

To cancel, record the reason and the disposition of every unfinished contribution in the affected
bodies. Identify who will take over any remaining obligation before ending the prior assignment.
Cancellation does not establish completion. For removal, the Librarian uses Close to reconcile live
references and outstanding obligations, and checks that the final version remains recoverable. The
role whose write scope covers the record performs the authorized removal. For full milestone
retirement, Close coordinates release of eligible Increment IDs and original WorkItem counter
bounds under the [identity agreement](../../architecture/knowledge-model/planning-identity.md#preserve-issued-ids).
The individual WorkItem removal below keeps its reservation.

For an Increment that supplied a satisfied prerequisite, use the Close procedure to preserve
evidence in each affected dependent and any surviving parent checkpoint before reconciling the
live references. Review its member WorkItems separately from the Increment's eligibility.
[Retention agreement](../../architecture/knowledge-model/retention.md#satisfied-planning-prerequisites)

For the alternative outcome where the request is withdrawn before a candidate exists, confirm with
the assignees what remains. The following assumes neither member has a remaining obligation.

```sh
okf --bundle-id planning.main edit "$prepare" --set state=Cancelled --set-section 'Progress' \
  'Candidate work stopped before rendering. The owner confirmed there is no follow-up.'
okf --bundle-id planning.main edit "$check" --set state=Cancelled --set-section 'Progress' \
  'Output work never began because no candidate was produced. No follow-up is needed.'
okf --bundle-id planning.main edit "$increment" --set state=Cancelled --set-section 'Outcome' \
  'Cancelled because the requested skill correction was withdrawn.'
```

Check retention separately from the delivery or cancellation decision.

```sh
okf --bundle-id planning.main search --full-scan
okf --bundle-id planning.main backlinks "$check" --catalog-scope --full-scan
record="planning/$check.md"
final_revision=$(git log -1 --format=%H -- "$record")
git show "$final_revision:$record"
git diff --exit-code "$final_revision" -- "$record"
```

Run the removal below only when the final revision check succeeded and live references and
obligations are reconciled. Review the query's examined scope and any unavailable bundles. Read
the owning Increment named in the WorkItem's `parent` and check the remaining contribution and
integration obligations. If the Increment still needs the live record, keep it. Otherwise preserve
the disposition and any needed outcome and exact revision before removing it. Update navigation
and other affected references as part of removal.

```sh
okf --bundle-id planning.main rm "$check" --catalog-scope
okf --bundle-id planning.main bundle validate
okf --bundle-id planning.main validate --profile bundle
okf --bundle-id planning.main lint --scope-bundle product.main
git diff --check
git diff -- planning/
```
