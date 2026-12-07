---
type: Guidance
title: Cancel affected execution
description: Reconcile ownership, effects and obligations when cancelling a WorkItem or Increment.
---
# Cancel affected execution

Identify the exact WorkItem or Increment, reason, current scope, partial effects, decisions and
remaining obligations. Coordinate with orchestrate if the work has active owners. Use `plan-work` if
cancellation changes dependencies or requires broader decomposition. Stop affected dispatch,
establish that active writers have stopped and reconcile their changes before releasing ownership.

For an Increment cancellation, account for unfinished WorkItems and child Increments. Reconcile each
remaining obligation as satisfied, legitimately removed, transferred to adequate named scope, or
retained as explicit authorized follow-up. An abandoned prerequisite never satisfies its dependents.
Preserve finished members, useful integrated outcomes, original evidence and known failures.
Required reversal or cleanup is separate build work; do not claim it happened merely because it has
an owner.

When a replan transfers the remainder of a WorkItem or Increment, name the replacement in the
disposition. List who waits on the cancelled record with `centimane plan depend`, including members
that wait through an owning Increment. Point each dependent at the replacement with the same
command, or record an explicit disposition for each edge that keeps the cancelled record. A
transfer is distinct from abandonment: the replacement owns the obligation. When the record
delivered checked work that dependents use, narrow it and complete it instead, as in Plan Work's
“Replan or convert work”. For each method with a `Review at completion:` line in a cancelled
Increment, give the owner a keep, widen or retire recommendation with its evidence, or record that
the replacement carries the method.

For protected work, recheck current inputs, authority and resource dispositions before updating the
record. Set `Cancelled` after recording the reason and disposition in the body. Keep any affected
dependents paused until their own scope and inputs are coherent. Recover partial effects before
retrying. Report actual cancellation, cleanup and Product status.
