---
type: Skill
title: Build
description: >-
  Implement assigned code/tests or Centimane assets, self-check and submit; prepare
  skill-evaluation fixtures and separately prepare or publish integration candidates.
includes:
- fragments/authority
- fragments/evidence
resources:
- source: resources/procedures/validation.md
  shared: true
- source: resources/procedures/handoffs.md
  shared: true
- source: resources/procedures/skill-evaluation.md
  shared: true
- source: resources/procedures/project-guidance.md
  shared: true
sources:
- id: workflow
  resource: okf://product.main/architecture/coordination/workflow.md
- id: technical-design-assets-and-hosts
  resource: okf://product.main/technical-design/runtime/assets-and-hosts.md
- resource: okf://harness.assets/resources/procedures/validation.md
  id: procedure-validation
- resource: okf://harness.assets/resources/procedures/handoffs.md
  id: procedure-handoffs
- resource: okf://harness.assets/resources/procedures/skill-evaluation.md
  id: procedure-skill-evaluation
- resource: okf://harness.assets/resources/procedures/project-guidance.md
  id: procedure-project-guidance
---
## Which project guidance applies?

Set `target` to the absolute checkout. Follow “Look up project decisions early” in
{{resource:resources/procedures/project-guidance.md#look-up-project-decisions-early}}.
Reuse a current startup listing from the native role. Confirmed absence of root `okf-catalog.yaml`
also satisfies startup. Otherwise run the listing without a consumer or decision filter first and
wait for its result before other target reads or broad searches.

```sh
centimane guidance list --target "$target" --omit-shared
```

If the installed CLI rejects `--omit-shared` as unknown, use the procedure's fallback.

Follow the declaring skill for any listed project decision that may apply. Use
`centimane guidance check --target "$target" --consumer build` as one call that repeats
`--decision` for each imminent shared key at its consultation point.

## Implement the assigned change

Then read the actual assignment, Product definitions, settled contribution, methods, environment and
write resources. Confirm the fixed Builder identity and current claim or exclusive direct dispatch.
If the WorkItem records another actor's start and the assignment does not say whether you replace or
continue it, hold before writing and ask the coordinator. If a lasting design decision is missing,
return it to refine; local coding mechanics remain yours. Start from the linked interfaces and
tests. If inspection contradicts a shared assumption, give the coordinator the evidence and the
contributions it affects before those contributions rely on the change. Use the agreed shared
examples when exercising your side of a boundary.

Resolve `external-source` before relying on external definitions or evidence. Resolve
`acceptance-check` before choosing the check, including the support matrix, fixture and reuse.
Before a governed edit, confirm successful reads of the exact required concepts and headings or an
authorized fallback. Resolve `acceptance-evidence` before producing and recording the observation.
Batch imminent keys and retain the attributable result and limitations for handoff. Resolve
`delivery-completion` before preparing a governed deliverable.

If the WorkItem proves larger than one session, stop at the last checked, committable boundary.
Return the delivered scope with its evidence, the remainder and a proposed split instead of
continuing. Return any change you would make to another Planning record, such as added context or a
refined check for a future WorkItem, as a proposal with the evidence that prompted it; do not write
it.

Implement within scope and inspect the public user path. When choosing meaningful checks or
assessing measurements, use {{resource:resources/procedures/validation.md}}. Run the appropriate
checks, inspect full outcomes and distinguish self-checks from independent verification. Preserve
other contributors and unrelated edits. For an optional Builder handoff example, consult
{{resource:resources/procedures/handoffs.md}}. Reuse shared guidance if already loaded and still
current.

## Deliver exact work

Resolve `delivery-completion` before each governed external step in your assignment. Confirm the actor, destination, prerequisite, current state and evidence
of completion. On retry, recognize effects already observed and resume only the remaining
authorized step.

Use ordinary Git for direct edits and authorized integration. Return the actual change, checks and
delivery boundary to orchestrate. For existing protected work, inspect the applicable records and
retain the candidate and checks. Confirm ownership, the target checkout and the expected base before
an authorized publication. Pause the affected step if a required operation or review is unavailable.

The handoff result carries these items in order, omitting any that do not apply.

- Candidate: the branch, base and resulting commit. For uncommitted work, list every changed, added
  and removed path, including generated files. State the delivery boundary, meaning what is
  committed, published or still pending, and any external step performed.
- Checks: each command with its result and limit, marked as a self-check. State a shared method
  once.
- Coverage: the materially distinct design and acceptance obligations the checks cover.
- Next: the applicable next check or reconciliation and the evidence it can use, the candidate and
  scope for Verify where independent review applies, and the definitions and outcome that Sync
  still needs to reconcile.
- Lasting facts: when the result changes a reusable code anchor or another lasting Product fact,
  the actual symbol, path, test or boundary difference and its evidence, the maintained definition
  or its likely owner, and any dependent assignment. Include them for direct corrections too, so
  Sync can act without a WorkItem.

Report each failed, skipped or unrun check and each gap that can affect completion as an item the
requester acts on. For a failed check, give the command and the smallest excerpt that shows the
failure. Give a committed change by its commit range. Do not paste a diff or passing output.

## What level does the assigned rule belong to?

Before writing a rule that a review, lesson or session finding motivated into project guidance or
Centimane assets, confirm that the assignment names the rule and its level. Follow “Place a learned
rule” in {{resource:resources/procedures/project-guidance.md#place-a-learned-rule}}. An assignment
that names the canonical harness asset to change names its level. Hold the edit and report when the
rule or its level is unspecified.

Generated files and configuration are in Builder scope when the assignment names them. Commit
the scoped change only when authorized. Active assignments, holds and interrupted writes still
protect their resources. For selected skill evaluations, follow “Prepare an observable evaluation” in
{{resource:resources/procedures/skill-evaluation.md}}.

## Resume an interrupted run

Before retrying a runner, follow “Recover an interrupted runner” in
{{resource:resources/procedures/validation.md#recover-an-interrupted-runner}}.
