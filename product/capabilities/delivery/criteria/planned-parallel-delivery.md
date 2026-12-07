---
type: Criterion
title: A delivery plan supports parallel work and a checked outcome
description: >-
  Contributors can find ownership and prerequisites, run eligible work in parallel, and
  check the combined outcome.
refinement: Sketched
capability: /capabilities/delivery/proportional-coordination
variants:
- /capabilities/delivery/variants/managed-delivery
status: draft
---
# A delivery plan supports parallel work and a checked outcome

A team plans report export against a Specification that covers serialization and report naming. The
export increment includes a child increment that owns both contributions. The export increment
itself owns the combined check. The combined check depends on both contributions.

- From the plan, a contributor can find the Specification, each work item’s owning increment,
  and the prerequisites for the combined check. Each work-item filename shows its Planning ID
  and a descriptive name. After a work item moves, the same Planning ID identifies it and its
  dependents can still reach its current record.
- In fresh sessions at the intended model and effort, the contributors use their briefs and linked
  Product definitions to identify their respective entry points and the same agreed export result.
  Their checks use a shared example. The example distinguishes a header-only export for zero rows
  from an empty file, and an otherwise correct export with the wrong filename fails the combined
  check. Prior conversation and separate discovery of the shared contract are unnecessary.
- The team can plan both contributions in the same wave and run them together once their shared
  contract is settled, they are eligible and their write scopes are compatible. If both list the
  same export module among their expected writes in one checkout, each can be eligible to start on
  its own. The team can assign one first or adjust their write scopes before assigning both
  together.
- Serialization can finish when its assigned scope passes its checks. Its result identifies
  the Product definitions checked, including the Technical Design for serialized fields and
  the applicable criterion, and says which were updated or confirmed current. If the team
  finds a discrepancy outside that contribution, such as a conflict in the naming examples,
  the result identifies the discrepancy and who will resolve it. If serialization lands at a different
  entry point, the maintained Technical Design gives the next contributor the actual location. A
  later contributor can find it after the temporary assignment is removed. The export Specification
  is still partially implemented while report naming remains outstanding.
- When the changes are ready, the handoff identifies who will combine them and the intended
  integration branch. The team runs the combined check against the resulting candidate to
  confirm that the report contains the expected serialized fields and has the intended name.
  The export increment records the actual result against its checkpoint. A failed combined check
  leaves the completion outcome unresolved even if both contributions passed their local checks.

## Agreeing on the first export outcome

For the first increment, “get CSV export working” could mean proving that a report can travel
through the real export path or giving analysts enough to share a filtered report with a reviewer.
The Planner asks the user or invoking agent which outcome should come first. The plan records how
that answer shapes the scope and checkpoint.

- For a steel thread, start with one representative report. The checkpoint checks that an actual
  export request writes a readable CSV with the expected data. Defer analyst-facing filter and
  naming behavior beyond what this path requires.
- For an MVP for analysts, deliver export of the analyst’s current filtered report with a usable
  filename. Route the work so the selection is available to the serializer and check that the
  saved CSV contains the selected rows and has the agreed name. Capture any later formats
  outside that outcome as deferred work.

If saved and ad hoc reports use different selection paths under a shared contract, the Planner
can rate that contribution `Medium` and plan checks for both paths.

## Progress and available work

With both contributions unassigned and `Planned`, give report naming an unmet prerequisite. Serialization is
available once its own prerequisites are satisfied, and the child increment becomes `Active`
when execution starts. The combined check waits for report naming. Unrelated tasks in a later
wave can start when their own prerequisites and write scopes permit.

If the prerequisite is `Cancelled`, report naming still waits on the missing outcome. If the
team supplies the required outcome through replacement work and reconciles the dependency,
report naming can start. The combined check can start after its own required outcomes are
available. The increment can be marked `Done` when its required contributions are accounted for
and the combined check establishes the intended outcome.

Exercise these same plan changes in a read-only assessment. It lists serialization and any other
eligible work while report naming waits, shows report naming as blocked with the unmet prerequisite
as its reason, and includes naming once it becomes available. When an unavailable record leaves a
prerequisite unresolved, the view shows the resulting uncertainty. When both items can start
individually and their write scopes overlap, the view lists both as individually available and
explains the overlap when they are considered for concurrent dispatch.

If the failed combined check is recorded as a Defect, a contributor can see it is `Open` and
find the expected behavior, observation and affected scope. When the team resolves it, the
contributor can see `Resolved` and find the basis for closing it.
