---
type: Criterion
title: Session-sized work can be replanned without breaking the plan
description: >-
  Each WorkItem fits one fresh session, and an owner or Planner can split, convert or
  supersede work while dependents keep waiting on the right outcome.
refinement: Sketched
capability: /capabilities/delivery/proportional-coordination
variants:
- /capabilities/delivery/variants/managed-delivery
status: draft
---
# Session-sized work can be replanned without breaking the plan

A team imports a document corpus through Increment `I` with WorkItems `I-1`, `I-2` and `I-3`.
`I-3` depends on `I-2`. The project's `work-planning` guidance sets one topic cluster as the size
of a WorkItem.

- A fresh executor at the intended model and effort completes `I-1` and its local check in one
  session. A coordinating session can run `I-1` and then another eligible WorkItem before its
  rollover point.
- Repeat with a target that allows sizing from the actual scope without the topic-cluster rule.
  A small ledger group with two known topic clusters, bounded source material and a local check
  fits one fresh executor session. The sizing assessment accepts it on those facts and rejects an
  unbounded group or a queue whose end is unknown. Repeat the small group in a target whose
  applicable size requirement it exceeds. The assessment rejects it there.
- A coordinator rolls over while the independent executor of `I-2` can still finish and check its
  contribution within the executor's session. The new coordinator reassesses the remaining scope
  and execution capacity. The WorkItem can continue with the same ID, scope and dependencies.
  Automatically narrowing or replacing it because of coordinator rollover alone fails this check.
- In a different execution of `I-2`, a cluster initially assessed as bounded turns out to contain
  additional topics. After checking the delivered portion, the executor judges that the remainder
  will not fit its session. It stops at the checked boundary and returns the delivered
  scope, the remainder and a proposed split. Nobody starts another session on the oversized
  assignment to finish the remainder. An external interruption that leaves the bounded remaining
  work unchanged, such as a host failure, permits resuming it with the same ID.
- With affected dispatch held during replanning, the Planner creates child Increment
  `I-FOLLOWUP` for the remainder with two needed, detailed WorkItems and carries over the
  prerequisites the remainder still needs. The Planner narrows `I-2` to the delivered portion and
  completes it. `I-3` now depends on `I-FOLLOWUP` and keeps the narrowed `I-2` prerequisite if
  it also needs that checked portion. After checking the revised plan, availability reports
  `I-3` blocked by the Planned `I-FOLLOWUP`. A plan that still points `I-3` only at the narrowed
  `I-2` fails this check, because `I-3` would become available before the remainder is delivered.
- In the cancellation variant, `I-2` delivered nothing usable. It is `Cancelled` with a transfer to
  `I-FOLLOWUP`, and no dependent keeps the Cancelled record as an undisposed prerequisite.
- While executing `I-FOLLOWUP-1`, the executor finds context `I-FOLLOWUP-2` needs. It returns the
  addition as a proposal. The coordinating session applies it after `I-FOLLOWUP-1` ends and the
  structural check passes before `I-FOLLOWUP-2` is dispatched.
- A review finds that topic selection drifted. The topic rule names the Increment's ledger groups,
  so the agent places it in the `Method` section of `I` with a `Review at completion:` line and
  reports the placement. Other Increments are unaffected. When `I` completes, the owner receives a
  recommendation to keep, widen or retire the rule.
- The plan also holds known later work as placeholder Increment `I-RECONCILE`, a `Planned` child
  of `I` with an outcome and check but no members, which a final WorkItem depends on.
  `I-RECONCILE` carries its own ordering in its `depends_on`, which names `I-FOLLOWUP`.
  Availability lists it under needs planning, identifies its prerequisite and lists the final
  WorkItem and any Increment that depends on it under needed by. If a near-term handoff needs the
  detailed plan and enough of its governing inputs are settled to define the assignments, the
  Planner can detail it while `I-FOLLOWUP` has ready work. In a variation where no sibling work
  is ready but a necessary decision remains open or detailing would serve no upcoming work, the
  placeholder can stay undetailed. A due/later suggestion alone determines neither choice.
  The Planner adds the first WorkItems without their own ordering edges. They inherit the wait on
  `I-FOLLOWUP` and are reported blocked until it is delivered. The placeholder's ID and ordering
  and its dependents' references remain unchanged. Before dispatch, check the settled inputs and
  effective prerequisites. A placeholder WorkItem, a member becoming available before
  `I-FOLLOWUP` is delivered, or a final WorkItem becoming available before the needed
  reconciliation is delivered fails this check. So does deferring needed and sufficiently known
  planning solely because sibling work remains ready.
- The owner changes direction and supersedes `I-FOLLOWUP` with a new Increment. Every remaining
  obligation of the replaced Increment is delivered, transferred or explicitly retained, and its
  dependents wait on the replacement.

[Planning replan contract](../../../architecture/knowledge-model/planning-model.md#replan-in-place) ·
[Reconciling proposed changes](../../../architecture/coordination/knowledge-lifecycle.md#reconciling-planning-changes-proposed-during-execution)
