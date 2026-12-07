---
type: Contract
title: Parallel delivery coordination
description: >-
  Shared obligations for coordinating parallel work and bringing independently developed
  outcomes together.
refinement: Sketched
depends_on:
- /architecture/coordination/workflow
- /architecture/coordination/knowledge-lifecycle
- /architecture/knowledge-model/planning-model
- /architecture/knowledge-model/product-assurance
status: draft
---
# Parallel delivery coordination

This agreement covers parallel work in independently useful Increments and parallel WorkItems
within or across Increments, including WorkItems whose contributions are useful only together.
The [managed delivery variant](../../capabilities/delivery/variants/managed-delivery.md) owns the
observable outcome. The [Planning model](../knowledge-model/planning-model.md) owns membership,
prerequisites and completion. Use the [coordination
model](workflow.md#choose-where-work-runs) to select the dispatch arrangement.

## Common foundation

Each contributor starts with their owned outcome, actual assignment, governing definitions and
required checks. Where the work needs them, identify the implementation baseline, affected shared
definitions, intended write resources and destination. Share enough for another contributor to
relate a change or observation to the outcome and the version it concerns. An assignment, existing
record, handoff or Git history can supply these facts. Keep additional coordination only where it
affects a decision or helps someone resume the work.

Compare interactions that can affect the next action. Concurrent write compatibility depends on
actual resources, ownership, location and timing. Separate worktrees or clones can isolate file
writes while sharing a deployment, service or other resource. Separately writable changes can
still interact through a contract, resulting behavior or common destination. A writer inventory
applies to its observed scope and work window. Unknown coverage leaves the affected write
compatibility unresolved. Assess an isolated or sequenced handoff on its own evidence, including
applicable claims and holds. If that evidence is sufficient, work can proceed even while joint
dispatch remains unresolved.
[Parallel write scopes](../knowledge-model/planning-model.md#parallel-write-scopes) ·
[Current execution evidence](../knowledge-model/planning-checks.md#current-execution-evidence)

## Coordination modes

Select the mode for each interaction by when peer information can change an action. The same
contribution can use both modes for different interactions. One session, an asynchronous handoff and
separate checkouts are execution arrangements that can support either mode.

| Mode | When it applies | What contributors establish |
| --- | --- | --- |
| Coordinate before acting | A known peer's scope, resource use, decisions or evidence can change the next action. | Agree the affected ownership, isolation or order, shared definitions and checks in time for the action. Tell affected contributors about material changes before they rely on the previous agreement. |
| Reconcile when work meets | Work can proceed within its established scope while peer changes emerge independently, or the interaction first matters when outcomes are combined. | Use the available history and handoffs to identify relevant changes, outcomes and owners. Establish compatibility or resolve the interaction before relying on or delivering the combined outcome. |

Reassess when a new interaction emerges, a handoff or destination changes, or a governing
definition or check becomes stale. If an independent contribution discovers an interaction that
affects its next action, coordinate that action with the responsible owner. If the required
decision or evidence is unavailable, retain what is known and leave the dependent action pending.
After resolving the shared decision, recheck ownership and constraints before resuming under
the applicable assignment. Planning state still records actual progress and outcomes.
[Decisions used by parallel work](knowledge-lifecycle.md#decisions-used-by-parallel-work)

## Resolve material interactions

Use [material impact](../../capabilities/delivery/variants/managed-delivery.md#material-impact)
to decide which interactions warrant coordination. A combination can change behavior or a
shared guarantee even when it has no overlapping writes or textual conflicts. Follow
[layer precedence](knowledge-lifecycle.md#layer-precedence) when an interaction exposes a
missing or conflicting Product definition. The responsible owner settles the required outcome
or refers the decision to the authorized person. Where the definition is settled, the
implementation owner resolves any incompatibility. Reconcile affected consumers and assign
additional work when the resolution needs it. Withhold only the actions that depend on an
unresolved decision, change or check.
[Change reconciliation](knowledge-lifecycle.md#reconciling-a-change)

## Integration and publication boundaries

When work meets, establish the intended outcomes, the destination and the actor authorized for
each remaining action. Route changed Product meaning to its owner, affected assignments to their
Planning and coordination owners, and integration changes to the assigned Builder. Determine prior
evidence applicability claim by claim under [Product
assurance](../knowledge-model/product-assurance.md#verification-evidence-and-validity).
When the combined outcome depends on an interaction, identify the actor responsible for the
combined check, the applicable checkpoint and the candidate it will exercise. A clean merge
establishes textual compatibility. Exercise material interactions on the combined candidate
and scale other checks to what the assembly changes. Obtain any applicable independent review.
[Increment checkpoint](../knowledge-model/planning-model.md#increment-technical-detail)

At the final publication decision, establish the candidate and the governing versions that apply.
Use a fixed Product version when the applicable authority has selected it. Otherwise confirm the
current governing definitions, even when the implementation tip is unchanged. If the relevant
version or applicability cannot be established, leave the dependent publication pending. Reassess
affected evidence when an applicable input changes.

When publication depends on the exact prior destination, bind the update to that revision
with an atomic comparison at the destination or give one authorized publisher exclusive
ownership through the final read and update. When intervening advances are acceptable, use
a destination rule that preserves both existing commits and the checked delivery scope. If a
competing update changes either prerequisite, inspect the destination, prepare the current
candidate and reassess affected checks and review. Preserve earlier observations and recover
unknown publication effects before retrying. These coordination rules are advisory.
Publication guards enforce only the conditions they check.
[Role authority](role-authority.md) ·
[Assignments and handoffs](workflow.md#assignments-and-handoffs)

Git delivery, Product reconciliation, and recording a Planning outcome have separate write
boundaries. Establish each effect from its own evidence.
When the canonical Planning bundle or its required validation scope is unavailable, report local
observations and leave the dependent record change pending. Work that already has sufficient
scope, prerequisites and authority can continue. A disconnected copy can supply historical
evidence. The authority to publish a Planning change stays with the authorized actor using the
canonical bundle and its checked current state.
[Planning publication and retry](../knowledge-model/planning-lifecycle.md#publication-and-retry) ·
[Parallel delivery with Git and OKF](../../technical-design/knowledge/parallel-delivery.md)
