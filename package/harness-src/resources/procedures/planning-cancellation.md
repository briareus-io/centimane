---
type: Guidance
title: Cancel affected execution
description: Reconcile ownership, effects and obligations when cancelling a WorkItem or Increment.
---
# Cancel affected execution

## Account for unfinished obligations

Identify the exact WorkItem or Increment, reason, current scope, partial effects, decisions and
remaining obligations. Coordinate with Orchestrate if the work has active owners. Stop affected
dispatch, establish that active writers have stopped and reconcile their changes before releasing
ownership. Use Plan Work when cancellation changes dependencies or requires broader decomposition.

For an Increment cancellation, account for unfinished WorkItems and child Increments. Reconcile each
remaining obligation as satisfied, legitimately removed, transferred to adequate named scope, or
retained as explicit authorized follow-up. An abandoned prerequisite never satisfies its dependents.
Preserve finished members, useful integrated outcomes, original evidence and known failures.
Required reversal or cleanup is separate build work. Verify its outcome before reporting it
complete.

When a replan transfers the remainder of a WorkItem or Increment, name the replacement in the
disposition. When the record delivered checked work that dependents use, narrow and complete it
under Plan Work's “Replan or convert work” procedure. For each method in a cancelled Increment with
a `Review at completion:` line, give the owner a keep, widen or retire recommendation with its
evidence, or record that the replacement carries the method.

## Reconcile affected prerequisite edges

Run `centimane plan depend` on the affected record to identify who waits on it, including members
that inherit an edge through an owning Increment. Identify the WorkItem or Increment whose
`depends_on` declares each edge. For an inherited edge, the report names the declaring Increment
after `through`. Route dependency changes to Planner using Plan Work's “Replan or convert work”
procedure. The Planner applies a replacement with guarded `centimane plan depend` on the
declaring record.

Record an explicit disposition for each edge that retains the cancelled prerequisite. Name the
declaring record and prerequisite. Check that a disposition on an Increment covers the descendants
that inherit its edge. If those descendants need different outcomes, have Planner reconcile which
records declare each prerequisite.

## Record cancellation and recheck readiness

For protected work, recheck current inputs, authority and resource dispositions before updating the
record. Set `Cancelled` after recording the reason and disposition in the body.

When cancellation affects dependencies, check the affected plan structure with
`centimane plan check` and reassess readiness with `centimane plan available`. Confirm each
affected dependent, including descendants that inherit an edge, has the intended prerequisites
and any retained edge to cancelled work has an applicable disposition. For a retained edge, pass the
observation to `centimane plan available --request <file>` in `input.prerequisite_dispositions`.
Name the declaring record as `dependent`, the cancelled `prerequisite`, its evidenced `disposition`
(`met` or `unmet`) and the `evidence` locator. Leave an unobserved outcome unknown.

Keep affected dispatch paused until the dependents' own scope and inputs are coherent.

Recover partial effects before retrying. Report actual cancellation, cleanup and Product status.
