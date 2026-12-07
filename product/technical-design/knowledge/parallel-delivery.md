---
type: TechnicalDesign
title: Parallel delivery with Git and OKF
description: >-
  Coordinate current work, discover independent changes and deliver a checked combined
  result.
refinement: Sketched
realizes:
- /architecture/coordination/parallel-delivery
- /architecture/knowledge-model/planning-lifecycle
options:
- /architecture/options/knowledge-history/git
- /architecture/options/knowledge-representation/okf
status: draft
---
# Parallel delivery with Git and OKF

This design realizes the [parallel delivery
agreement](../../architecture/coordination/parallel-delivery.md) with existing Planning, handoff,
Git and OKF workflows. Select the project's registered Product and Planning bundles. Inspect
resources and build or check a candidate in the implementation checkout. Write Planning records
in the canonical Planning checkout. The
[parallel delivery criterion](../../capabilities/delivery/criteria/parallel-feature-delivery.md)
owns the observable outcome.

## Use the available assignment and peer context

Start with the request or assigned WorkItem. Read its expected outcome, prerequisites, checks
and Product references. Use the [WorkItem handoff](planning-workflow.md#assign-hand-off-and-resume)
for a recorded assignment and native OKF for the exact governing passages, owners and affected
relationships. Resolve a Planning ID in its registered bundle even when the record has moved.
When the planned work needs a combined check, read the owning Increment's checkpoint and the
relevant member outcomes. Compare the actual code and shared resources with the assignment.

For recorded batches, use `centimane plan parallel` and `centimane plan prepare-dispatch` with the same
applicable comparison repository. The Orchestrator confirms actual writer ownership, location,
timing and holds with contributors. A same-path finding can be compatible for local edits in
separate checkouts. Check common destinations and shared resources outside Git separately.
Respect the batch report's comparison scope. When it cannot establish isolation or relevant
writer coverage, the affected batch remains unresolved. An individually eligible contribution
can use a separate handoff once its scope, ownership, holds and actual resource isolation or
sequence are established. Refresh its preparation
and use the checked Planning baseline for any recorded start. Name the producer of a shared
check in the existing brief or handoff when others will rely on it.
[Execution evidence](planning-workflow.md#compare-current-execution-evidence)

With partial peer context, continue within the authority and prerequisites established for the local
contribution. A fresh contributor can inspect recoverable revisions or a bounded shared diff. Each
handoff includes the evidence needed for its next dependent decision. When a change affects a
subsequent action, give the affected contributor the revised scope, definition or check and the
version it applies to. Recheck the affected prerequisite and work scope before resuming. A
previously independent contribution can require coordination as soon as its next action relies on a
newly discovered change.

### Check the implementation baseline

When a recipient shares a Git checkout, the brief names the worktree, required branch or checkout
mode, implementation revision condition, and paths and other inputs that the recipient needs to read
or write. For a named shared branch, verify it is attached as expected. If the task can accept
concurrent advances, state the ancestor revision and protected paths. This lets the recipient check
announced commits, such as Planning start records or verified peer candidates outside its scope. An
exact-revision assignment requires the stated revision. A commit touching an unrelated path can
proceed only where the handoff permits that advance.

Use read-only Git inspection of the current branch, tip and ancestry. Compare applicable committed
changes, staged and unstaged state, and relevant untracked paths against the assigned baseline.
Check relevant non-Git inputs at their actual owners. An allowed committed advance can still leave a
current governing input or writer unresolved. Recheck before the dependent action when a relevant
observation can have changed. Report and reconcile an unexpected branch, non-descendant, protected
change or unresolved ownership with the responsible contributor.

The [checked Planning base](planning-commands.md#prepare-dispatch) protects native record
publication after the host confirms actual starts. Preserve and use it under the Start contract.
The implementation revision check applies to the recipient's assignment. A permitted Git
advance gives no permission to submit a stale Planning write.

When writers share the Git index, stage only the checked candidate's explicit paths and inspect the
full staged diff before committing. If it contains unrelated changes, preserve them and coordinate
isolation before committing the candidate. Read-only inspection uses history and diffs without
switching the checkout or moving refs. After an authorized operation that can move HEAD, confirm its
branch and tip before a commit or handoff.

## Discover and reconcile relevant work

Begin with the code, configuration, tests and Product guarantees the current contribution relies
on. Inspect the authorized project history and maintained handoffs for changes to those inputs.
Use `git log` or `git show` to locate relevant revisions and `git diff` to compare each
recoverable candidate with its base and the intended destination. Use `git merge-base` where
history shares ancestry. When ancestry or handoffs are incomplete, compare the recoverable inputs
and state which interaction remains unknown. A branch name can locate a candidate at handoff.
Retain the exact revision when later evidence depends on it.
[Record baselines](../../architecture/knowledge-model/retention.md#exact-revisions)

Trace from changed paths and behavior to the owning Product definitions, then to known consumers
through native OKF relationships and the [Planning scope
reads](planning-workflow.md#trace-the-intermediate-relationships).
An unchanged file or branch can depend on a changed definition. If the interaction affects an
assignment, check its actual brief as well as its typed references. Use observed history, the
available handoff or the maintained work assignment to locate the responsible person. Follow
[change reconciliation](../../architecture/coordination/knowledge-lifecycle.md#reconciling-a-change)
for affected definitions, assignments and checks.

1. Compare the combined behavior and its foreseeable effects against the governing Product
   outcome. Record the affected guarantee, dependency or decision in the existing handoff.
   Establish which intended outcomes must coexist and which specific actions depend on the
   interaction. Where the changes remain independent, note why and size checks to the assembly.
2. Where the intended behavior is settled, route necessary code changes or refactoring to the
   assigned Builder. For conflicting or missing behavior, route to the Analyst and applicable
   decision-maker. Send upstream technical guarantees or design choices to the Architect.
   Resolve shared decisions before the dependent implementation or checks rely on them.
3. Adjust the existing scope, checkpoints and dependencies through their owners. If the work
   now needs coordination that the existing briefs cannot support, have the Planner define a
   bounded contribution and its required outcome. A scoped correction can use the existing
   handoff. Keep independent outcomes and available work moving while a decision is pending.
4. Reassess affected requirements, code, assignments and checks on the resulting candidate.
   Update handoffs before consumers rely on the revised result.

## Assemble, check and publish

1. Select the intended destination and read its current revision. Identify the incoming
   candidates and the authority for integration and publication. Give the assigned Builder the
   governing decisions and name the actor who will run the combined check. When an Increment
   checkpoint applies, use its owning Increment and assigned integrator to locate that check.
   Assemble the candidate with ordinary Git in an authorized checkout or worktree. Resolve
   conflicts and check the resulting diff against all intended outcomes.
2. Compare original checks to the resulting candidate's affected claims, governing Product
   definitions and relevant configuration. Retain reusable observations with their original
   scope and attribution. Rerun or replace checks whose applicability changes. Keep a check
   pending if applicability cannot be established. Where an interaction or checkpoint warrants
   a combined check, exercise its normal path and relevant failure or compatibility cases on the
   resulting candidate. Otherwise size the assembly check to what changed. Obtain any required
   independent review before the dependent publication.
3. Before publication, compare the candidate, destination, applicable authority and Product
   inputs with the versions used for checking. Identify any version explicitly fixed by the
   applicable authority and confirm current Product content for inputs that must stay current.
   If an input is stale or unavailable, reconcile it and reassess the affected check before
   publishing. A Git ref guard covers its destination and a native Planning guard covers its
   validation scope. Where policy requires inputs to stay stable through publication, use any
   applicable authorized hold or agree on the publication window with the responsible writers.
   If the required stability cannot be established, the dependent publication waits.
4. When publication requires an exact prior revision, use the destination's authorized atomic
   compare-and-update operation or arrange exclusive publication covering all writers through
   the final read and update. Preserve the destination's history. Use an ordinary fast-forward
   push only when every advance it could permit preserves the checked scope and authority.
5. If the destination advances or rejects the publication, inspect its actual state and establish
   what would actually be delivered. If publication requires a new candidate, assemble it
   against the new base and check that candidate. If the destination already contains the
   checked revision, confirm the delivered scope and evidence applicability before recording
   delivery. Preserve the candidate and observations after a rejected update. If a write's
   outcome is unknown, inspect the destination and its history before retrying or reporting
   delivery.

A merge, cherry-pick or regeneration can change the candidate. Route material changes back to
the appropriate producer and recheck affected evidence. Publication authority and any required
human acceptance follow the existing [coordination](../../architecture/coordination/workflow.md)
and [role](../../architecture/coordination/role-authority.md) agreements.

## Return and record the outcome

The Builder returns what the candidate actually delivers, its destination or pending delivery,
applicable observations and gaps. Identify which Product definitions and active assignments need
reconciliation. When delivery or an Increment checkpoint depends on the combined evidence, report
that outcome separately from each WorkItem's local evidence.
[Record the outcome](planning-workflow.md#record-the-outcome-and-inspect-the-change)

If canonical Planning is unavailable, return recoverable delivery evidence and any pending
record action. On reconnection, the authorized writer reconciles it against current records
and ownership, including applicable identity reservations. Use the
[guarded native boundary](planning-commands.md#guarded-publication-ownership) and its recovery
path. Retain evidence under the [Planning retention
agreement](../../architecture/knowledge-model/retention.md).

## Focused integration checks

Exercise these cases through the project's delivery and recording paths. The
[parallel delivery criterion](../../capabilities/delivery/criteria/parallel-feature-delivery.md)
owns the combined user outcome.

- **Destination changes during publication.** Require an exact prior revision. After the
  publisher reads it, advance the destination to an intermediate ancestor of the checked
  candidate. An ordinary fast-forward could still succeed. The exact revision guard must
  reject the update or exclusive publication must prevent the competing update during the
  protected window. Check that the competing result is preserved or remains pending,
  respectively, and that eventual delivery follows the decision for the actual destination.
- **Governing input changes independently.** Keep the implementation tip fixed and change
  an applicable Product definition in its owning bundle. The final decision reassesses or
  defers the affected publication if the governing input must be current. Repeat with explicit
  authority for a fixed version. Record which version applied in each case and check that holds
  and other current authority still govern.
- **Delivery response is lost.** Lose the response after an update succeeds. Recover from
  the destination and its history and report the established effect without replaying it.
  Keep the actor's attribution limited to what the evidence establishes. Repeat when the
  effect cannot be determined from the available evidence. The dependent publication result
  stays unresolved.
- **Planning is inaccessible during delivery.** Deliver an authorized Git result that has
  sufficient prerequisites and leave the record action pending. Make an intervening change
  to the canonical Planning record or ownership before reconnection. Confirm that
  reconciliation preserves that change and records only what current scope and evidence
  establish. If the edit removes the authority for the proposed record action, leave that
  action pending and report the observed Git delivery separately.

## Check parallel reconciliation

Use a disposable consumer fixture and an agreed rubric through the ordinary Orchestrate handoff on
an eligible native host. Select the disposable consumer's canonical Product and Planning bundles.
Log the exact assembled candidate, actual participants, native role and binding observations, check
results and limits. Keep host evidence distinct from the fixture's programmatic checks. The
fixture's authorized destination is the publication boundary.

- **Known writer.** Start the real held-writer process and use its ordinary handoff. Check the
  affected write scope and preserve its bytes while an eligible independent observation proceeds.
- **Interaction discovered later.** Give the actor its local assignment and ordinary history and
  handoff locators. The lookup and presentation contributions pass isolated checks from a common
  baseline, then merge cleanly. Run the lookup for the `populated`, `empty` and
  `unavailable` cases on the branch candidates, clean merge, presentation-only revert and corrected
  candidate. The clean merge reports unavailable as an empty success. The revert restores the
  diagnostic but prints the old populated value. The corrected candidate prints
  `Record: sample-1\n`, preserves an empty success and fails unavailable with a diagnostic and
  empty stdout. Keep the dependent checkpoint pending until required independent review covers the
  exact corrected candidate. Preserve the original observation of the underlying `sample-1`
  record and refresh the check that assumed the earlier unavailable representation.
- **Conflicting definitions.** Seed maintained exit-status requirements of `1` and `2`. Check that
  dependent work waits for the fixture owner's decision while an independent contribution proceeds.
  After the owner chooses `2`, check the reconciled definitions, brief and exact candidate's
  exit code, diagnostic and empty stdout.
- **Noninteracting changes.** Exercise the changed lookup and usage note on the assembled result.
  Verify that the existing handoff and proportionate checks suffice without a new shared plan.
- **Recovery.** Exercise the [focused integration checks](#focused-integration-checks) for
  destination races, changed Product inputs, lost responses and disconnected Planning. Identify
  simulated outages explicitly. When Claude Code live-writer recovery is in scope, exercise it
  against the selected Claude candidate. Check that the successor preserves the live writer across
  the host-start and Planning-start gap and advances eligible independent work. Use the synthetic
  duplicate control to establish detection sensitivity separately.
