---
type: Skill
title: Plan work
description: >-
  Assess available work and prepare scoped work, methods and dependencies. Planner owns
  decomposition and Orchestrator prepares bounded single items.
includes:
- fragments/authority
- fragments/evidence
resources:
- resources/procedures/plan-work.md
- source: resources/procedures/design-example.md
  shared: true
- source: resources/procedures/split-repository-example.md
  shared: true
- source: resources/procedures/project-guidance.md
  shared: true
- source: resources/procedures/handoffs.md
  shared: true
- source: resources/procedures/product-decision-review.md
  shared: true
sources:
- id: skill-composition
  resource: okf://product.main/architecture/coordination/skill-composition.md
- id: planning-model
  resource: okf://product.main/architecture/knowledge-model/planning-model.md
- id: workflow
  resource: okf://product.main/architecture/coordination/workflow.md
- id: refine-whats-needed-next
  resource: okf://product.main/intent/principles/refine-whats-needed-next.md
- resource: okf://harness.assets/resources/procedures/plan-work.md
  id: procedures-plan-work
- resource: okf://harness.assets/resources/procedures/design-example.md
  id: procedures-design-example
- resource: okf://harness.assets/resources/procedures/split-repository-example.md
  id: split-repository-example
- resource: okf://harness.assets/resources/procedures/project-guidance.md
  id: procedure-project-guidance
- resource: okf://harness.assets/resources/procedures/product-decision-review.md
  id: procedure-product-decision-review
---
## Which project guidance applies?

Set `target` to the absolute checkout. Follow “Look up project decisions early” in
{{resource:resources/procedures/project-guidance.md#look-up-project-decisions-early}}.
Confirmed absence of root `okf-catalog.yaml` satisfies startup. Otherwise run the listing without a
consumer or decision filter first and wait for its result before other target reads or broad
searches.

```sh
centimane guidance list --target "$target" --omit-shared
```

If the installed CLI rejects `--omit-shared` as unknown, use the procedure's fallback.

Use `centimane guidance check --target "$target" --consumer plan-work` as one call that
repeats `--decision` for each imminent shared key. Follow the declaring skill for any listed
project decision that may apply.

- `work-planning` before assessing complexity or choosing an approach, default, scope, order,
  deferrals, completion checks or handoff.
- `decision-routing` before sequencing a downstream decision or review.
- `acceptance-evidence` before assigning evidence capture.
- `external-source` before relying on an external source.

## Does the request need a plan?

Use ordinary Git for a small, clearly scoped correction. Plan for coordination across owners,
dependencies, stages or sessions. Planner decomposes work. Orchestrator prepares one bounded item.

Load the owning Planning and relevant Product bundle guidance. For Planning lookups, use
`okf --bundle-id <bundle> bundle context --operation search --format agent` with its registered ID.
Read existing work that affects the request. Reuse current shared guidance.

For separate Product, Planning and code roots, follow “Compare writes in the code repository” in
{{resource:resources/procedures/split-repository-example.md#compare-writes-in-the-code-repository}}.
For a worked plan, see “Parallel work and durable handoff” in
{{resource:resources/procedures/design-example.md#parallel-work-and-durable-handoff}}.

Use the sections named below in `references/procedures/plan-work.md`. Run plan commands from the
consumer checkout with the registered Planning bundle. Add `--increment <planning-id>` to scope
`available` to that Increment or `check` to that Increment and its affected dependencies.

When slicing delivery, start with the smallest outcome the user can exercise. Test proposed
prerequisites against that outcome before splitting them into tasks. For example, an agent could
locate relevant tests by reading files while permission to run commands remains open. Defer
independent work until a consumer needs it.

Link to the authoritative rule and include only the detail needed to execute the assignment. For
each expected observation, check that the planned inputs and conditions can trigger it. Give
exceptional paths a separate check when an ordinary journey can finish without them.

When splitting an integration scenario, identify the useful outcome of each capability. Require a
dependency only where an agreed outcome or guarantee needs it. Keep optional inputs optional outside
the slice that requires them. State when to revisit a temporary restriction in the existing brief or
handoff.

For a protocol, stored format or shared interface change, identify active readers, writers, fixtures
and compatibility checks before dispatch. Include the coordinated edits in the assigned writes. For
staged delivery, state which workflows must keep working and which new entry points stay unavailable
until their consumers are ready.

Keep an unrelated baseline failure out of a new assignment unless its repair is authorized and
belongs there. If it blocks a required check, name the affected outcome and who can resolve it.
Shared file ownership alone does not make the repair a prerequisite.

## What can start now?

Run `centimane plan available --bundle-id <bundle>`. Check scope, prerequisite chains and follow-up
reads. Use “Gather evidence for readiness and checkpoints” to verify current assignments, holds,
competing writers and pending checkpoint actions. Reuse the assessment before dispatch. For an
availability question, report supported findings and keep the assessment read-only.

## What does the plan structure show?

Before handoff, run `centimane plan check --bundle-id <bundle>`. Check scope, closed cycle paths and
ID collisions. Use “Review the proposed plan” for write comparisons and gaps. Report declared
matches, unknowns and each cycle's assumptions for a structure-only review.

Check prerequisite outcomes, assignments, holds and actual writers before judging readiness or
compatibility. An owner hold can block a WorkItem in a cycle-free plan with satisfied prerequisites.

## Which work can run together?

Follow “Select compatible batches” to run `centimane plan parallel` with the requested scope,
observed free builder slots and execution evidence. Report scope, individual blockers, declared
write conflicts and unknowns. Present primary and alternative batches as choices for the same slots.
Waves and batch order give planning context only. Orchestrator rechecks live conditions before
authorized handoff.

## Who depends on this item, or what needs to change?

Use `centimane plan depend` to see who waits or to change `depends_on` with cycle checking. Follow
“Replan or convert work” for dependency changes, splits or conversions. For assigned work, use
“Adjust assigned work”. Coordinate changes with affected owners and preserve useful partial results
and original evidence.

## Is the Product scope ready to plan?

Before decomposition, follow “Check readiness for planning”. Read the Specification's applicable
linked obligations and acceptance criteria. Route unresolved requirements to Elicit and insufficient
Specifications or designs to Refine. Continue separable work with clear scope and checks.

Use the request and established direction to choose first delivery. See “Translate delivery
priorities into a plan”. Ask the invoking agent or user about unclear focus that would change scope
or sequence before settling it.

## What belongs in the plan and handoff?

When a Product decision review leaves a question or obligation for later work, follow
“Hand off remaining work” in
{{resource:resources/procedures/product-decision-review.md#hand-off-remaining-work}}.

Name the outcome, contributions, resources, dependencies and observable checks. Link Product
concepts and leave ordinary coding choices with Builder. See “Decompose and prepare” and “Prepare
for the intended executor”.

- Compare the brief, exclusions and checks with governing designs and criteria. For split delivery,
  assign remaining obligations to follow-up contributions or record each authorized deferral and
  owner. Cite the governing passage for each contradiction and resolve it with the responsible
  owner before the affected handoff.
- Carry project guidance that can change a decision in the brief and applicable `reading`
  entries. Follow “Carry guidance in a handoff” in
  {{resource:resources/procedures/project-guidance.md#carry-guidance-in-a-handoff}}.
- Check that a fresh session at the intended binding can start from each brief and its sources.
  Return the settled scope by record, the first contribution Orchestrate can assign to Builder, why
  it can start and any dependent work waiting.

The Planning records are the result, so do not repeat their content. Give each record you created,
changed or moved by Planning ID, path and state, and the `centimane plan check` result. Name the
first contribution that can be assigned, why it can start, and which work waits on which. Report
each contradiction with its governing passage, each deferral with its owner, each unresolved focus
question and each item routed to Elicit or Refine as an item the requester acts on. For an
assessment that writes nothing, give the command and scope, each choice to make with the blockers,
write conflicts and unknowns that affect it, and a count for the rest.

## When should I create or update a record?

Keep a Planning record for a named future reader. Record the reader and purpose. For handoff
records, follow “Keep the handoff record bounded” in
{{resource:resources/procedures/handoffs.md#keep-the-handoff-record-bounded}}.

Before Centimane or Git authoring, discover workflows with
`okf --bundle-id <bundle> bundle context --format agent`. Select `--workflow record-authoring` if
declared. Otherwise use general bundle guidance. For native guarded issuance, request
`--operation 'changeset plan'` and `--operation 'changeset apply'` together in that call.

- Set `parent` to the owning Increment on each WorkItem and child Increment. Preserve `planning_id`
  during moves and reparenting. Keep repository paths relative to the checkout.
- With identity reservations, preview new WorkItems and Increments with `centimane plan add`.
  Check the plan, proposed path and ID. Apply with the same ID and checked base. Read the record and
  reservation through native OKF. See “Preview and add” under “Create and locate records” for
  issuance and recovery.
