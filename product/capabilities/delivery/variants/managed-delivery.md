---
type: Variant
title: Managed delivery
description: >-
  Coordinate delivery when a change needs a decision about a shared guarantee or when
  contributors depend on one another’s work.
refinement: Sketched
capability: /capabilities/delivery/proportional-coordination
status: draft
---
# Managed delivery

Managed delivery applies when progress depends on a decision about a shared guarantee or when
contributors depend on one another’s work. When changes must work together, contributors establish
who owns each part, what each needs from the others, and how they will check the combined result.

Use a plan when it helps contributors sequence, hand off or resume work. Decide review needs
separately based on the consequences and uncertainty.

Contributors can see what the requester wants to achieve first and how that choice shapes the
planned scope, sequence, completion check and deferred work. If the request leaves a choice that
would change the plan, the Planner asks the user or invoking agent to clarify the intended focus.
When it helps scope or check a contribution, the plan can show how much reasoning, coordination and
verification the work requires.

## Planning coordinated work

When contributors need a plan, they can find each work item’s owning outcome and see how child
outcomes contribute to a larger one. They can refer to the same increment or work item by its
Planning ID after a file move or change of ownership. A work-item filename shows its Planning ID
and a short description. See the [Planning record identity agreement](../../../architecture/knowledge-model/planning-identity.md).

Before starting work, a contributor in a fresh session at the intended model and effort can use the
assignment and its maintained references to identify the first relevant code or configuration entry
point, the expected contribution, the outcomes it depends on, and how to check it. Contributors can
run eligible work in parallel when their shared definitions are settled and their changes can
proceed independently. For a consequential shared boundary, both sides can use the same examples,
including an outcome their checks should reject. When the affected files or resources matter to
coordination, contributors can see what each assignment expects to change. Two items may each be
ready to start and still need to run separately because their write scopes overlap. If a
prerequisite is missing, dependent work waits while eligible work continues.

When an increment carries out Product Specifications, contributors can find those Specifications and
tell which portion each work item contributes. A work-item result shows which Product definitions
were checked, which changed or were confirmed current, and any remaining discrepancies with who will
resolve them. A consequential discovery can reach the owner of its durable definition before other
work depends on it. After the work item has served its purpose, a later contributor can still find
reusable decisions and implementation entry points in the maintained knowledge. A checked work item
can be complete while other parts of its Specification remain outstanding.

An increment states its intended outcome and how to check the combined result. Contributors find
its direct contributions through ownership. When combining checked work requires a handoff,
contributors can identify who will integrate it, which changes belong in the result and where they go.
The increment records what was actually delivered and what the combined check found.
The [Planning agreement](../../../architecture/knowledge-model/planning-model.md) defines how
these facts are recorded.

## Parallel feature delivery

Independently useful Increments can progress concurrently. WorkItems can also run concurrently
within or across Increments, including WorkItems whose contributions are useful only together. In
each case, progress depends on compatible scopes, satisfied prerequisites and applicable
constraints. This applies within one session, across sessions or branches and worktrees, and on
separate computers or with different people.

When concurrent work is known, affected contributors compare work that might interfere or duplicate
effort. They agree who owns the affected work, which writes need separation or sequencing, and who
will supply shared checks. They tell affected contributors about material changes before anyone
relies on the earlier understanding.

From their own scope and the project history and handoffs available to them, contributors can
discover separately developed work that may affect their result. They establish how the changes
interact before relying on or delivering the combined result.

### Material impact

A conflict, ambiguity or inconsistency is material when an observed consequence or a plausible
consequence grounded in the available evidence could change what must work, what must be preserved,
what must be checked, who may decide, or which action can safely proceed. Judge the consequence in
the affected scope. A small edit can change a shared guarantee, while a large internal change may
preserve the outcomes and constraints that other work relies on.

Examples include disagreement over supported behavior or compatibility, interference with a shared
resource or protected state, a changed prerequisite or decision authority, and conflicting
definitions or evidence that alter a release or verification decision. If plausible readings lead to
the same result and the same requirements for the next action, contributors can proceed with that
action. If a material consequence remains uncertain, make the uncertainty and the affected action
visible. The affected action waits when it needs a decision or current evidence. Eligible
independent work continues.

Contributors preserve compatible work, required guarantees and earlier observations. They resolve
material differences with the responsible owners and align affected definitions, assignments and
checks. When bringing the changes together takes new development or refactoring, the scope of
that work follows from the outcomes and guarantees it needs to preserve or realize. Choices that
change an agreed outcome or who may decide go to the responsible person under
[accountable decisions](../../coordination/accountable-decisions.md).

### Checks for the combined result

Check the assembled candidate in proportion to its scope and consequences. Where a shared
behavior or required checkpoint spans contributions, including across Increments, identify the
combined result and assess it on the resulting candidate. Exercise the normal user path for
material interactions that affect it. Applicable earlier evidence remains usable for the claims
it supports under
[Product assurance](../../../architecture/knowledge-model/product-assurance.md#verification-evidence-and-validity).

Existing assignments, handoffs, Git history and checks can supply the facts contributors need. Size
coordination to the decisions and checks the interaction requires.

## Progress and available work

Contributors can see whether a work item or increment is planned, active, done or cancelled.
When work ends, contributors can find the outcome or the cancellation reason and the disposition
of any remaining obligations. A cancelled prerequisite leaves its dependents waiting until the
required outcome is delivered through other work or the dependency is reconciled.
The [Planning agreement](../../../architecture/knowledge-model/planning-model.md) defines the states.

People following a reported defect can see whether it remains open or how it was resolved.
Lessons record observations that can inform later work.
See [Defects and lessons](../../../architecture/knowledge-model/feedback.md).

Contributors can ask which tasks are available and why others cannot proceed. They can use the
assessment to select eligible parallel work across waves.
