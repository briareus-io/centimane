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
---
## Decide whether to plan

As consumer `plan-work`, follow “Look up project decisions early” in
{{resource:resources/procedures/project-guidance.md}} as your first inspection of the target.
Resolve `work-planning` before assessing complexity or choosing an approach, default, scope, order,
deferrals, completion checks or handoff. Resolve `decision-routing` before sequencing a downstream
decision or review, `acceptance-evidence` before assigning evidence capture, and `external-source`
before relying on an external source. Use “Carry guidance in a handoff” when a project decision
can change the recipient's action.

Start with the user’s requested outcome. Use the direct correction path with ordinary Git for a
small, clearly scoped edit. Plan when work needs coordination across owners, dependencies, stages
or sessions. Use `references/procedures/plan-work.md` for that work.
For the optional worked definition and its planning examples, consult
{{resource:resources/procedures/design-example.md}}.

Load guidance for the Planning bundle that owns the work and the relevant Product bundles. For a
Planning lookup, run `okf --bundle-id planning.main bundle context --operation search --format agent`
with the actual registered bundle ID. Inspect existing work where it affects the request.
For separate Product, Planning and code roots, read
{{resource:resources/procedures/split-repository-example.md}}
to select the code repository for comparisons. Reuse shared guidance if already loaded and still
current.

## Assess available work

Planner and Orchestrator use this read-only assessment when asked what can start in an existing
plan. From the consumer checkout, run `centimane plan available --bundle-id <bundle>` with the
registered Planning bundle. Add `--increment <planning-id>` when the request selects an Increment.
Check the reported scope, prerequisite chains and requested follow-up reads. Use “Gather evidence for readiness and checkpoints” in `references/procedures/plan-work.md` to confirm current assignments, applicable holds, resource conflicts and outstanding
checkpoint actions. Reuse the assessment before dispatch. For an availability question, return
the supported findings without changing records or assigning work.

## Check plan structure

Review the selected plan before handoff with `centimane plan check --bundle-id <bundle>` from the
consumer checkout. Add `--increment <planning-id>` to check an Increment and its affected
dependencies. Read the scope, closed cycle paths and ID collisions before relying on the result.
For a structure-only review, report the declared matches and the assumptions on each cycle.
Assess applicable prerequisite outcomes and current assignments, holds and actual writers
separately before making a start or compatibility decision. Use the plan work procedure for
selected write comparisons and for resolving reported gaps. Use `centimane plan depend` to see who
waits on a record and to change its `depends_on` with the same cycle check, as in
“Replan or convert work” in `references/procedures/plan-work.md`.

## Select compatible batches

Run `centimane plan parallel` from the consumer checkout when choosing work that can run together.
Use the requested Increment and the observed free builder slots and execution evidence from the
“Select compatible batches” in `references/procedures/plan-work.md`. Report the selected scope and
present the primary and alternative batches as separate choices for the same slots. Wave numbers
and batch order give planning context only. Explain individual blockers, declared write conflicts
and unresolved facts. The Orchestrator rechecks current conditions before any authorized handoff.

## Prepare and hand off

When you write or update a handoff record, follow “Keep the handoff record bounded” in
{{resource:resources/procedures/handoffs.md}}.

Before authoring a record through Centimane or Git, load the Planning bundle's `record-authoring`
workflow if it declares one. Discover the workflow with
`okf --bundle-id planning.main bundle context --format agent` and add `--workflow record-authoring`
to select it. Use the actual registered bundle ID and follow its general guidance when it has
no authoring workflow. For native guarded issuance, request both `--operation 'changeset plan'`
and `--operation 'changeset apply'` in the same context call.

Read the applicable obligations and acceptance criteria linked by the selected Specification. Use
them with the requested outcome and established direction to choose what to deliver first. Apply the
planning posture guidance in the procedure when it affects the work. If the intended focus is
unclear and would change the plan, ask the invoking agent or user before setting the affected scope
or sequence.

Before decomposing implementation work, check that the selected Product scope is ready for planning.
Use “Check readiness for planning” in `references/procedures/plan-work.md`. Route unresolved requirements to Elicit and insufficient
Specifications or designs to Refine. Continue separable work whose scope and checks are clear.
Before handoff, compare the brief, exclusions and checks with the material obligations in the
governing designs and criteria. For split delivery, assign each remaining obligation to a follow-up
contribution or record its authorized deferral and owner. Surface any contradiction with its
governing passage and resolve it with the responsible owner before the affected handoff. Check that
a fresh session at the intended binding can start each contribution from its brief and linked
sources.

Identify the outcome, necessary contributions, affected resources, dependencies and observable
checks. Link to the relevant Product concepts. Where project guidance can change a contribution's
decision, carry the facts from “Carry guidance in a handoff” in the project guidance procedure
through the brief and `reading` entries. Keep ordinary coding choices with Builder. Keep a
Planning record when a named person or agent will use it later, and say in the record who will use
it and for what. Each WorkItem identifies its owning Increment through `parent`. Child Increments
use the same field to identify their parent Increment. Preserve `planning_id` when moving or
reparenting either type. Keep repository paths relative to the checkout. In a plan using identity
reservations, preview new WorkItems and Increments with `centimane plan add`. Review the selected plan,
proposed path and ID. Apply with the same chosen ID and checked base, then read the record and
reservation through native OKF. Follow the creation and recovery steps in the procedure.

Coordinate with affected owners before changing assigned work. Preserve useful partial results and
original evidence. Orchestrator preparation covers a single bounded item. Route decomposition to
Planner. Identify the first contribution Orchestrate can assign to a Builder, why it can start, and
any dependent work still waiting. Return the settled scope for that assignment.
