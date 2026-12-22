---
type: Contract
title: Change reconciliation
description: Layer precedence and who reconciles the consumers of a changed definition or record.
refinement: Sketched
depends_on:
- /architecture/coordination/role-authority
- /architecture/knowledge-model/product-model
status: draft
---
# Change reconciliation

## Layer precedence

A definition relies on the [layers](../knowledge-model/product-model.md#layers) above it. When work
at one layer shows that a higher-layer definition is wrong or missing, both the decision and the
change take place at that higher layer. A task refines only the layers its change depends on.

## Decisions used by parallel work

Parallel contributions that depend on the same boundary use one maintained agreement. Its owner
resolves shared inputs, results, state ownership, and consequential failure or compatibility
behavior. The Technical Design identifies the relevant code and configuration entry points and the
checks that exercise the boundary. Cite the owning Contract or executable schema for shared
semantics. A Specification selects the bounded change and its acceptance. Planning selects the
reads, work and local checks for each assignee and names the combined check.

When a shared decision is unresolved, identify the contribution that will resolve it and the
evidence or example each consumer needs before starting. Independent contributions can continue.
When implementation changes a shared decision, its owner reconciles the Contract or design and
the applicable examples. Coordination updates the affected assignments before they rely on the
new agreement.
[Planning model](../knowledge-model/planning-model.md#execution-dependencies-and-waves)

## Reconciling a change

Whoever changes, moves or renames a definition or record traces the change to the definitions,
skills and records that rely on it. Within its write scope, that role updates each affected
consumer. A consumer outside its write scope is passed on under [role
authority](role-authority.md). Reconciliation is complete when each affected consumer either
reflects the change or is identified as an open decision with the work that depends on it, as
[coherent knowledge](../../capabilities/knowledge/coherent-knowledge.md) requires.

A WorkItem can rely on a definition solely through an ordered reading entry. For a concept move,
removal or heading change, examine exact nested reading locators in each Planning bundle within
the assigned scope. Use the previous locator for a move or removal and the current locator when
checking heading paths. Check whether the intended passage still exists and whether its purpose
still applies. Route any locator or heading update, replacement or removal to the WorkItem's
Planning owner. Identify readers that remain unresolved and which work depends on them. The passage
stays with its owning knowledge author. The consumer locator stays in Planning.
[WorkItem context](../knowledge-model/work-item-context.md#reading-declaration) ·
[Native reading impact lookup](../../technical-design/planning/work-item-context.md#reconcile-reading-locators)

## Reconcile contract drift during a suspension

Record the owner-directed suspension with its scope and authority in the existing delivery context.
Preserve recoverable work and the last checked outcomes, and establish that the affected writers
have stopped before releasing their ownership. A contract change creates a separate reason to
withhold dependent dispatch or publication. Keep both reasons visible, including when each applies
to the same assignment. An independent increment may proceed under its own authority.

When a shared Contract changes, assess suspended consumers alongside live ones. Identify the
changed guarantee and which assignments, handoffs, checks and integration results depended on it.
Compare the actual Product definition and checked scope, including when the implementation branch
tip is unchanged. Distinguish outcomes that are affected, outcomes that remain applicable in a
limited scope, and outcomes awaiting evidence. Preserve the evidence of the original result.
[Evidence applicability](../knowledge-model/product-assurance.md#verification-evidence-and-validity)

A WorkItem that validly finished its original assignment remains `Done` for that assignment.
If its result no longer supplies an outcome required by a current dependent, record the
applicability limit and the outstanding outcome in Planning. Have the Planner define any necessary
follow-up contribution and reconcile the affected prerequisites and Increment checkpoint so they
require a current result. Until that reconciliation is complete, report the unresolved dependency
and withhold affected work. Reuse a completed outcome where its recorded assessment establishes
applicability for the specific claim. Reassess Product implementation over its current scope.
[Planning scope and completion](../knowledge-model/planning-model.md#scope-and-completion) ·
[Product implementation status](../knowledge-model/product-lifecycle.md#implementation-status)

Treat the owner-directed suspension and contract drift independently. Only the applicable owner
authorization resolves the suspension. Resolving the drift requires a coherent current Contract,
affected Product guidance, and Planning assignments and checks that reflect them. Recheck each
assignment's applicable blockers, current ownership, and the candidate and observations it will
use before giving it a fresh handoff. Verify the combined outcome on the resulting candidate before
completing the Increment.
[WorkItem handoff and resume](../../technical-design/planning/workflow.md#assign-hand-off-and-resume)

## Reconciling a WorkItem outcome

Compare the exact delivered scope and applicable evidence with the WorkItem assignment. Start
with the linked Specifications and their `designs`, `affected`, and `obligations` references.
Trace any additional Product concepts, skills or active Planning records affected by the observed
change. Reconcile supported facts within the assigned write scope. Assess Product implementation
against the complete declared scope using applicable evidence.

Retain a discovered implementation fact in the Technical Design if a later contributor needs
it to find, extend or verify the implementation. Retain a changed producer–consumer guarantee
in its Contract and update the linked design or executable witness where affected. Refer changed
user-observable behavior to its Behavior owner. The WorkItem records what was found, what was
checked and where the durable decision now lives. Apply the same ownership when a direct
correction establishes a lasting fact. Working notes and exact execution evidence follow the
Planning retention agreement.
[Planning scope and completion](../knowledge-model/planning-model.md#scope-and-completion) ·
[Evidence for change outcomes](evidence.md) ·
[Product lifecycle](../knowledge-model/product-lifecycle.md)

If delivery and the Product definition disagree, identify the discrepancy, evidence, affected
scope, and the role or person who owns the decision. Refer the material decision with the work it
affects. Keep pending conclusions open and continue reconciling unaffected facts. For material
conflicts, follow the [advice route in role authority](role-authority.md#advice-during-reconciliation).

## Reconciling Planning changes proposed during execution

When a WorkItem ends, the coordinator reconciles the Planning changes the assignee proposed and any
split or conversion the outcome requires. It applies routine updates within its Planning authority
and has the Planner apply splits, conversions and changed dependencies. One writer changes the
Planning bundle at a time, including during parallel work. The plan is consistent again when:

- the structural check covers the affected records and reports no cycles, missing references or
  duplicate Planning IDs;
- affected identities in a plan that uses reservations agree with the retained issuance history
  and recorded reservation;
- each changed `depends_on` names the record that now holds the needed outcome, and no dependent
  relies on a `Cancelled` prerequisite without an explicit disposition;
- the Increment's members and stated remainder still cover its checkpoint;
- each changed or new WorkItem fits one fresh executing session, including its local check
  with an expected result, and follows any applicable target size unit. Its `wave`,
  `write_resources`, `reading` and `complexity` are reassessed;
- no `Active` WorkItem changed without its owner;
- each change cites the outcome or evidence that prompted it;
- a method that sibling WorkItems need is in the Increment body, and any proposed project or
  harness rule went to the owner;
- durable facts went to their Product owners rather than into Planning prose.

Until the plan is consistent, withhold dispatch of the affected work. Unaffected eligible work can
continue.
[Replan in place](../knowledge-model/planning-model.md#replan-in-place) ·
[Where a learned rule belongs](../../capabilities/knowledge/project-specific-skills-and-knowledge.md#where-a-learned-rule-belongs)
