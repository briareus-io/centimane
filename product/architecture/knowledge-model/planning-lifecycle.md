---
type: Contract
title: Planning command lifecycle
description: >-
  Creation, prerequisite changes, dispatch preparation, and guarded recording of observed
  starts and completion.
refinement: Sketched
depends_on:
- /architecture/knowledge-model/planning-model
- /architecture/knowledge-model/planning-identity
- /architecture/knowledge-model/planning-checks
- /architecture/knowledge-model/work-item-context
- /architecture/coordination/role-authority
- /architecture/coordination/evidence
status: draft
---
# Planning command lifecycle

The Planner authors the contribution or delivery outcome. The Orchestrator checks the live
assignment context and performs the handoff through its host. The authorized caller records
observed starts and reconciled outcomes in the canonical Planning bundle. Command arguments
carry evidence and scope. They confer no authority on the process or named actors. Scope
and write authority come from the actual assignment and the environment executing it.
[Role authority](../coordination/role-authority.md#roles) ·
[Planning model](planning-model.md#scope-and-completion)

## Add

Add creates one Planned WorkItem under an existing Increment, or one Planned Increment with
an optional parent. It preserves the supplied scope, technical brief, and prerequisites. Add
derives the storage path from the current owner, issued identity, and requested slug. A preview
can propose the next WorkItem counter from the maintained reservation for the original owner
prefix. A write uses the selected identity, including on retries. Issue an ID only at
publication. An ID released by Close is eligible for new issuance under the same Add checks.
Incomplete issuance history prevents a new issue in the affected scope.
Check the full current ID population, the parent, typed references, and the affected execution
graph before creating anything. A conflicting ID, occupied destination, terminal owner, cycle,
or incomplete required read prevents creation.
[Planning identity](planning-identity.md#planning-ids) ·
[Structural checks](planning-checks.md#structural-checks)

## Prepare dispatch

Prepare dispatch reads selected WorkItems, their briefs and governing references, prerequisites, and
supplied execution evidence. It reports each item's readiness, the evidence behind blockers or
uncertainty, and the compiled context for each item that meets the other readiness checks. An
unavailable declared reading prevents readiness for the item that depends on it. Keep its partially
compiled context available with the finding, and continue assessing independent items. Assess a
requested batch as a separate result. A known conflict prevents simultaneous dispatch even if each
item is ready on its own. Missing scope or evidence leaves batch compatibility unresolved. Use the
individual contexts for separately checked assignments when the selected group cannot proceed.

The brief gives the intended contribution, assessed write scope, checks, delivery boundary, and
what it expects from predecessors. The Orchestrator selects an eligible actual role and binding,
rechecks current authority and live conditions, and sets the allowed paths in the actual
assignment. A report applies to the observations it used. Reading it leaves claims, holds,
assignments, records, and host state intact.
[Dispatch agreement](../coordination/workflow.md#select-an-agent-for-dispatch) ·
[WorkItem context contract](work-item-context.md)

## Start

Record a WorkItem start after the named contributor actually begins its assignment. A batch can
record the actually started subset in one guarded publication, with a separate actor and observed
event for each WorkItem. Record a direct Increment start individually when its own integration
actually begins. For each selected start, change the Planned record and all still-Planned owning
Increments in its current ancestry to Active. Update a shared ancestor once and retain each
contributing start reference. Keep existing Active ancestors and their evidence. A terminal owner,
an already transitioned target, or incomplete ancestry prevents publication of the submitted change
while the caller reconciles the affected records. Launch failures and unconfirmed handoffs leave
their WorkItems Planned. Following an unresolved write, reconcile record effects and actual host
observations before recording any remaining starts.

## Complete

Complete records a previously established outcome for one Active WorkItem or Increment. The caller
supplies the observed result and usable evidence for the selected scope after applicable checks,
review and reconciliation. For an Increment, check each owned outcome or applicable authorized
disposition and the combined checkpoint. Evidence for children establishes their outcomes. The
Increment requires separate checkpoint evidence. A child completion can identify remaining
integration work and does not complete the owning Increment.

Validation can check record state, declared membership, and the shape or availability of selected
evidence. The authorized caller establishes that the evidence actually supports the outcome.
Record the outcome and state together. Keep unresolved Product facts visible under the
reconciliation agreement and route substantive changes to their owner.
[Work state](planning-model.md#work-state) ·
[Change reconciliation](../coordination/knowledge-lifecycle.md#reconciling-a-workitem-outcome) ·
[Evidence and retention](retention.md#exact-revisions)

## Depend

Depend inspects or changes the recorded prerequisites of one WorkItem or Increment. Inspection
reports the record's own prerequisites, those it inherits from each owning Increment, nearest owner
first, and its dependents. Dependents are records whose own prerequisites name it and members that
wait on it through an owning Increment's declaration. Inspection changes nothing.

A change applies every requested addition and removal to the record's own `depends_on` in one
guarded publication. It keeps existing entries in their order and appends new ones as exact concept
paths. Each added target must be a current WorkItem or Increment in the selected plan other than the
record itself. Check the resulting execution graph, including inherited prerequisites and the
contributions derived from ownership. An added prerequisite, or the inherited one a member gains
from it, closes a cycle when its target can reach the record that waits on it. Such a cycle, an
unresolved selection, an incomplete required read, or a Done or Cancelled record prevents the
change. A removal can name a stored entry whose target no longer exists, so a broken reference can
be repaired. A recorded cycle that contains no added prerequisite is reported and does not prevent
the change, so a cycle can be repaired in steps. A change to an Active record proceeds with a
warning to coordinate with its owner. Report each requested edge as added, removed, already present
or already absent. When a requested removal is absent and the record stores unresolved entries,
name those entries so the caller can remove them by their exact stored paths. A request that changes
nothing publishes nothing.

Report the availability of the affected Planned WorkItems before and after the change, so that a
removal that releases work early is visible. The affected WorkItems are the changed record itself,
or every WorkItem under a changed Increment. Other dependents keep their own reports. The assessment
uses recorded states without supplied prerequisite dispositions; assess those with Available.
[Execution dependencies](planning-model.md#execution-dependencies-and-waves) ·
[Replan in place](planning-model.md#replan-in-place)

## Publication and retry

The caller acts against a known Planning baseline and preserves existing ownership and pending
operations. A checked publication base binds the selected plan and all reference targets required by
native validation, including applicable retained references. An observed subset of prepared starts
uses the same base. The caller reconciles a change in baseline or needed validation scope before
submitting another publication request. A stale write is rejected before publication when the guard
detects intervening changes. The command reports committed, already recorded, rejected, or
unresolved publication. A preview only describes the intended change. An add retry can report
already recorded when the current record is still Planned and its owner, creation fields and brief
match the request. A path-only move preserves that retry outcome and the report names the current
path. A depend retry reports already recorded when the record's `depends_on` already reflects every
requested addition and removal. Recover any pending native publication before establishing an
equivalent creation or change. After a start or completion, an already transitioned state requires
inspection of what was recorded and its supporting evidence. The state alone cannot prove that the
previous invocation recorded the requested observation. The command rejects a duplicate transition
and leaves the recorded evidence intact. After reconciliation, any further change needs a fresh
authorized request. Keep state unchanged on unresolved selections and preserve the recovery
information that the native operation still needs.

Interrupted writes use native recovery. The resulting Planning record establishes what was
recorded. Host and repository evidence establish what occurred outside Planning. Product edits,
Git publication, and host actions each retain their own authority and failure boundary.
[Planning command technical design](../../technical-design/knowledge/planning-commands.md)
