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
- After one checked cluster, the executor of `I-2` judges that the remainder will not fit its
  session. It stops at the checked boundary and returns the delivered scope, the remainder and a
  proposed split. Nobody starts another session on `I-2`. A plan that names a whole ledger group
  as one WorkItem fails the size check before dispatch.
- The Planner narrows `I-2` to the delivered cluster and completes it, then creates child
  Increment `I-FOLLOWUP` for the remainder with its first two detailed WorkItems. `I-3` now
  depends on `I-FOLLOWUP`. Availability reports `I-3` blocked by the Planned `I-FOLLOWUP`. A plan
  that still points `I-3` only at the narrowed `I-2` fails this check, because `I-3` would become
  available before the remainder is delivered.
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
  Availability lists it under needs planning as `later` while `I-FOLLOWUP` has ready work. It
  becomes `due` when nothing else under `I` is ready while `I-FOLLOWUP` is still Active, so the
  Planner details it while the earlier stage finishes. Needed by lists the final WorkItem and any
  Increment that depends on it, and none of them waits only on `I-RECONCILE` until `I-FOLLOWUP`
  is delivered. A later placeholder that depends on a `Planned` one stays `later`. The Planner
  then adds its first WorkItems without their own ordering edges. They inherit the wait on
  `I-FOLLOWUP` and are reported blocked until it is delivered, and the IDs and dependencies stay
  unchanged. A placeholder WorkItem, a member that becomes available before `I-FOLLOWUP` is
  delivered, or `I-RECONCILE` reported `due` while `I-FOLLOWUP` still has ready work would fail
  this check.
- The owner changes direction and supersedes `I-FOLLOWUP` with a new Increment. Every remaining
  obligation of the replaced Increment is delivered, transferred or explicitly retained, and its
  dependents wait on the replacement.

[Planning replan contract](../../../architecture/knowledge-model/planning-model.md#replan-in-place) ·
[Reconciling proposed changes](../../../architecture/coordination/knowledge-lifecycle.md#reconciling-planning-changes-proposed-during-execution)
