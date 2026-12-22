---
type: Contract
title: Planning purpose and scope
description: Planning record types, working artifacts, ownership, sequencing and completion.
refinement: Sketched
status: draft
---
# Planning purpose and scope

## Purpose

Planning records hold what people and agents need to carry out, hand off, resume or follow up work.
Product defines the requirements that planned work serves.
[Separate knowledge ownership](../invariants/knowledge-ownership.md)

## When to keep a Planning record

Keep a Planning record when a named person or agent will use it later to sequence, hand off or
resume work, or to follow up on an observation. A direct correction can proceed without one.
Independent review follows the applicable assurance rules.
[Direct correction](../../capabilities/delivery/variants/direct-correction.md) ·
[Product assurance](product-assurance.md)

## Record types

| Type | Purpose |
| --- | --- |
| `WorkItem` | A bounded contribution that a named person or agent will sequence, hand off or resume. |
| `Increment` | A named outcome delivered by WorkItems, child Increments or both. |
| `Defect` | An observed difference between expected and observed behavior that someone will follow up. |
| `Lesson` | A finding from practice that someone will use to improve another task. |

Each record has a title and says in its body who will use it and for what. Increments and
WorkItems also have Planning IDs. Follow-up WorkItems link to the relevant Defect or Lesson.
Defects and Lessons have independent lifetimes. A plan using Add keeps issuance bounds in
a separate reservation concept and releases eligible entries at full milestone retirement.
[Planning record identity](planning-identity.md) · [Defects and lessons](feedback.md)

## Working artifacts

A working artifact is a non-concept file, such as a CSV or YAML table, that holds working data for
exactly one owning Increment or WorkItem. An ingestion record with its inventory, revision pins and
row dispositions is one example. It is not a Planning record type and has no Planning ID, state or
lifecycle of its own. The owning record links to it from its body. Other records may refer to it,
and it follows its owner. Exact revisions needed for execution or verification may be recorded
there as full commit IDs with their repository-relative scope.
[Exact revisions](retention.md#exact-revisions)

The Planner creates the artifact when detailing its owner and updates it when replanning. The
Orchestrator records row status and similar progress from authors' handoffs as a routine Planning
update. Authors return their results in the handoff and do not write the artifact. When the owning
Increment is superseded, the Planner links the artifact from the replacement and removes the link
from the replaced record in the same change, without copying the artifact. When the owning
record is closed, the role that removes the record also removes the artifact, after confirming that
no live record or unfinished work still refers to it. Its last revision remains recoverable from
Git, and no replacement archive is kept.
[Removal and recovery](retention.md#removal-and-recovery)

Keep the artifact in the Planning bundle by default. When a project has several Planning bundles, it
lives in the bundle that holds its owning record. The owner may choose another file in the
repository that owns the bundle. The owning record then links to it by repository-relative path, and
the same rules apply.

## Increment membership

Every WorkItem has exactly one owning Increment. An Increment may have one parent Increment.
Each child records its current owner in `parent`. Containment is acyclic. Query those child
references to find an Increment's direct members and their contributions. Shared work has one
owner. WorkItems owned elsewhere can refer to it as a prerequisite.

## WorkItem complexity

Use the optional `complexity` rating when it informs how the Planner scopes, coordinates or
checks a contribution. Assess the reasoning, coordination and verification the work needs.

| Rating | Use when |
| --- | --- |
| `Low` | The change is localized, the approach is established and the checks are straightforward. |
| `Medium` | The outcome is clear and the work needs a meaningful design choice or coordination across a known boundary. |
| `High` | Interacting constraints, unresolved design questions or difficult verification materially affect the approach. |

Omission means unassessed. Revisit the rating when the contribution or its checks materially change.
Assess duration and risk separately. Use the rating alongside other factors when selecting model and
effort.

## WorkItem size

Size each WorkItem so that one assignee starting from a fresh session can complete the contribution
and its local check in that session. A coordinating session may run several WorkItems in sequence.
The size applies to each executing assignment, not to the coordinator.

A target may define a unit of size in its `work-planning` guidance, such as a number of source
rows or one topic cluster. The Planner assesses the bounded reading, changes and local check for the
actual contribution at the intended model and effort. A small group whose full scope is known may
fit. An open queue, a completion condition that depends on exhausting an unbounded queue, or a
scope whose size cannot be assessed is insufficiently bounded for dispatch.

A WorkItem is oversized when finishing and checking it needs another executing session, other
than a resume after an external interruption, such as a host failure, that left the remaining work
unchanged. Running out of context is not an external interruption. The executor stops at a checked
boundary when it judges that it cannot complete and check the remaining work within its session,
or when it reaches a context limit the target sets for executing sessions. A coordinator reaching
its own rollover point reassesses open WorkItems from actual execution progress and remaining work.
A WorkItem that still fits its executing session remains eligible under the normal readiness rules.
Split or convert an oversized WorkItem under [replan in place](#replan-in-place) before assigning
its remaining work to a new executing session.

Detail the WorkItems needed for upcoming execution. State the undetailed remainder of an Increment
in its checkpoint and body. When a known future outcome needs an identity for ordering but will be
detailed later, create a placeholder, a `Planned` child Increment with an outcome and integration
check and no `Planned` or `Active` WorkItems yet. Its only open members, if any, are nested
placeholders. Dependents can depend on it from the start, and detailing it adds members without
changing its ID or their dependencies. Record the placeholder's own ordering in its `depends_on`.
The members it gains inherit it. A WorkItem must already describe a bounded contribution, so use
an Increment for undetailed future work. The Planner details a placeholder when doing so serves
upcoming work and the necessary planning inputs are available. Planning may proceed while earlier
work is still pending, provided the Planner can establish the inputs needed for the detailed scope.
The new members remain subject to inherited execution prerequisites. When a ledger kept as a
[working artifact](#working-artifacts) tracks per-source progress, a WorkItem names the rows or
selector it covers and leaves row status in the ledger.

## Execution dependencies and waves

The Planner records prerequisites in `depends_on`, referencing the WorkItems or Increments whose
outcomes are needed. A WorkItem's prerequisites gate its own start. An Increment's prerequisites
gate the start of every member under it. Each WorkItem inherits the prerequisites of every owning
Increment up its parent chain, including WorkItems added after the declaration and members of
nested Increments. A WorkItem's effective prerequisites are its own and those it inherits. Record
ordering that all of an Increment's work shares on the Increment rather than copying it onto each
member. Dependencies can cross Increment boundaries.

A WorkItem cannot wait on an Increment whose completion depends on that item, directly or through
other owned contributions. An Increment cannot depend on itself, one of its owners or one of its
members, because a member that inherits the prerequisite would wait on an outcome that needs its
own. Check for execution cycles across declared and inherited prerequisites and the contributions
derived from ownership. A blocker pauses work that depends on it. Other eligible work can continue.

Set a WorkItem's optional `wave` to a positive integer when planning parallel work. WorkItems with
the same current parent and wave number are candidates to run together. Each Increment has its own
wave numbering. Reassess the item's wave if it gets a new parent. Items can also be planned without
a wave.

Before dispatch, the Planner and Orchestrator check that each item has adequate scope, applicable
contracts are settled, prerequisites are satisfied and concurrent assignments have compatible write
scopes. The wave number creates no dispatch barrier or readiness decision. One child Increment can
begin while later children are still being planned.

## Parallel write scopes

Use the optional WorkItem `write_resources` list to record expected writes when they help
coordinate concurrent work. Use repository-relative files and directories, agreed names for
shared resources, or qualified OKF concept locators. Omit the field when scope is unassessed.
Use `[]` when the work is expected to be read-only.

The Planner and Orchestrator compare with other work that could run at the same time, including work
in other Increments. A file under another item's listed directory, the same shared resource name,
or the same qualified concept locator flags a possible conflict. Check the actual overlap and work
context before dispatching together. If compatibility cannot be established, clarify the scopes or
sequence the work. An item can be available on its own while incompatible with simultaneous work on
the same resource. If a conflict actually prevents its next action, report the blocker. The
assignment establishes who is responsible for changing the resource.
[Declared write overlap](planning-checks.md#declared-write-overlap)

## Scope and completion

An Increment's optional `specifications` references select Product change definitions for its
delivery scope. A WorkItem's optional `specifications` references identify the Product change
definitions it contributes to. Read the assigned portion in the WorkItem's body, along with how
to check that work and what remains or how it ended. Each field describes its own record's scope.
A WorkItem receives its assignment from its own record. Product Specifications retain the change
definition and its links to designs, affected scope and obligations. Product owns Options and
Editions.

### WorkItem technical detail

Give a fresh executor at the intended model and effort enough detail to find the first useful change
and check the assigned result. State the part of the change this item owns, any consequential
exclusions, and the outcome it needs from each relevant prerequisite. Point to the governing
Contract or Interface and the Technical Design sections that identify the code, configuration or
test entry points needed for this contribution. When a shared boundary matters, identify the example
used by its consumers and what the item supplies or consumes. State the local observation that would
establish the result and an incorrect result the check would reject. Scale the detail to what the
assignee needs to act or resume.

Use the body and focused references for execution detail. A prerequisite reference identifies
another record. The assigned contribution explains what result it needs from that record. When an
assignee must use an exact baseline, retain its recoverable identity under the evidence agreement.
When a decision is still missing, identify the decision, affected work and responsible owner if
known. A private implementation choice stays with the assignee.
[Decisions used by parallel work](../coordination/knowledge-lifecycle.md#decisions-used-by-parallel-work) ·
[Record baselines](retention.md#exact-revisions)

Use the optional `reading` list to select specific governing passages for context compilation. Keep
the list as locators and purposes. The corresponding Product, Planning, guidance or other eligible
knowledge owners carry the text under the reading declaration and consultation rules.
[WorkItem context](work-item-context.md#reading-declaration)

### Increment technical detail

An Increment's embedded `checkpoint` states its intended outcome and integration check. Assess the
combined result using the selected Product scope where applicable and the outcomes of the WorkItems
and child Increments identified by `parent`. Where the boundary affects the result, name the
combined entry point or scenario, the input or fixture, and the observable result that distinguishes
delivery from an incompatible combination. Give the integrator the shared context needed to run
the check and keep each member's local instructions in its own brief. Record the actual result in
the Increment body.
Assess a Product Specification's implementation separately against its whole declared scope and
applicable evidence. [Product lifecycle](product-lifecycle.md)

When combining results needs a handoff, record who combines them and where the result belongs in the
Increment or relevant WorkItem body. Identify the responsible person or existing WorkItem and the
intended destination, such as the selected branch or local diff. Use the Increment checkpoint to
check that combined result.

The Increment body carries the working method its members share, such as how to select the next
topic, how to run a batch and which audit applies, under a `Method` heading. Each member's `reading`
declares that heading when the member needs it. Keep facts about one contribution in that WorkItem's
body. A rule for a class of work across Increments belongs in project guidance, which names no
Planning IDs. When a method is placed in an Increment for later review, add a line beginning
`Review at completion:` to that method. Before the Increment is completed, cancelled or superseded,
recommend to the owner whether to keep the method for this kind of Increment, widen it to project
guidance or retire it, with the evidence observed.
[Where a learned rule belongs](../../capabilities/knowledge/project-specific-skills-and-knowledge.md#where-a-learned-rule-belongs)

### Technical discoveries

When an outcome reveals a reusable fact or a change to a shared boundary, record what was observed
and route the durable update to its Product owner. Refer to the maintained location in the outcome.
Keep assignment details and delivery evidence with the Planning context. Before removing Planning
records, preserve needed durable decisions and code anchors in their owners and confirm remaining
work can still find what it depends on.
[Reconciling a WorkItem outcome](../coordination/knowledge-lifecycle.md#reconciling-a-workitem-outcome) ·
[Removal and recovery](retention.md#removal-and-recovery)

## Work state

Set `state: Planned` when creating an Increment or WorkItem. For imported records, use the state
supported by what actually happened. Keep the progress and outcome details in the body.

| State | WorkItem | Increment |
| --- | --- | --- |
| `Planned` | The contribution is recorded and work has yet to begin. | The delivery scope is recorded and delivery work has yet to begin. |
| `Active` | Work has started and its outcome is still pending. | A member or the Increment's integration work has started and delivery is still pending. |
| `Done` | Evidence establishes that the assigned outcome meets its applicable checks. | All required contributions are delivered or covered by an applicable authorized disposition. Account for every member's outcome and establish the combined outcome with the integration check. |
| `Cancelled` | Work ended early with its reason and remaining obligations recorded. | Delivery ended early with its reason and disposition of unfinished obligations and member outcomes recorded. |

Record the delivered outcome, check result and scope of any authorized disposition. Keep these facts recoverable and reconcile references
before removing finished records.
[Product assurance](product-assurance.md#accepted-deviations-and-completion) ·
[Record baselines and recoverable retention](retention.md)

## Replan in place

Replan when a WorkItem is oversized, when the direction of an Increment changes or when the owner
pauses work to reconsider it. Record an owner-directed pause as a suspension in the affected
Increment body, and report the affected WorkItems as held in dispatch observations until the owner
resumes them. A replacement takes the replaced record's position in the dependency graph. Planning
IDs keep their record type, so a WorkItem converted into an Increment gets a new Increment ID, and
the replaced record keeps its own ID and history.
[Suspension](../coordination/knowledge-lifecycle.md#reconcile-contract-drift-during-a-suspension) ·
[Preserve issued IDs](planning-identity.md#preserve-issued-ids)

Hold dispatch of affected work while the replacement and the changed prerequisites are pending. To
split or convert a WorkItem:

1. Create the replacement WorkItems or child Increment under the same parent. Give a child
   Increment a checkpoint covering the transferred remainder.
2. Close the replaced WorkItem. When it delivered checked work, narrow its assignment in the body
   to that work, cite the evidence and the replacement, and complete it as `Done`. When it delivered
   nothing that dependents can use, set `Cancelled` with a disposition that transfers the
   remainder to the named replacement.
3. Inspect the replaced record's dependents with
   [Depend](planning-lifecycle.md#depend), including members that wait on it through an owning
   Increment. Point each dependent's `depends_on` at the replacement, adding and removing its
   edges in one checked change. Keep a `Done` replaced record as an additional prerequisite where
   dependents use its delivered result. A dependent that keeps a `Cancelled` prerequisite needs an
   explicit disposition, because cancellation never satisfies a dependent. Put a shared edge on
   an Increment only if the prerequisite applies to all current and future members, and is outside
   that Increment's subtree. Give a replacement child Increment the prerequisites the replaced
   record declared that its remainder still needs. Its members inherit them.
4. Check the plan structure and the availability of the affected dependents.

Superseding an Increment follows the same pattern one level up. Account for each member's outcome,
complete or cancel the replaced Increment with its disposition and point its dependents at the
replacement. Carry the replaced Increment's own prerequisites to the replacement where they still
apply. To set aside implemented work, record its disposition, route any required reversal to build
work and retire records through the existing retention path.

The Planner may split, convert and refine WorkItems within an unchanged Increment checkpoint. The
owner decides on narrowing or replacing an Increment's outcome, superseding an Increment and
narrowing a WorkItem whose result an owner-accepted outcome relies on.

## Changes proposed during execution

An executing assignee writes within its assigned scope and its own outcome. When the work shows
that future WorkItems need additional context, a refinement, a split or a different dependency,
the assignee returns those changes as proposals with the evidence that prompted them. The
coordinator reconciles them after the item ends and before dispatching affected work, with one
writer to the Planning bundle at a time. Routine updates such as added context or readings are
within the coordinator's Planning authority. Splits, conversions and changed dependencies go to
the Planner. Either writer may change `Planned` WorkItems that nobody has taken. It rechecks
readiness before changing a prepared or dispatched item and routes a change to an `Active` item
through that item's owner. Prefer added context over changes to scope or dependencies.
[Reconciling Planning changes](../coordination/knowledge-lifecycle.md#reconciling-planning-changes-proposed-during-execution)

## Inferred blockers and next available work

The recorded state describes delivery progress. Assess current blockers and next available tasks
from evidence at the time of inspection. The assessment is read-only.

- A nonterminal WorkItem is blocked when a known unmet prerequisite, including one it inherits from
  an owning Increment, resource conflict or applicable hold prevents its next action. Identify the
  reason and affected dependency, resource or hold. An unresolved or unavailable reference may
  leave readiness unknown. A missing assignment alone leaves work unassigned.
- A next available WorkItem is `Planned`, unassigned and eligible to start. Confirm its scope,
  effective prerequisites, holds and any resource conflict that would prevent it from starting.
  Show what remains unknown if those facts cannot be established. Assess compatibility separately
  when choosing simultaneous assignments. Review continuing or paused `Active` work with whoever
  is responsible for it.
- An Increment is blocked when required work remains and every remaining action is known to be
  blocked, including integration or verification work when applicable. If any required action can proceed, the
  Increment has actionable work. If the remaining evidence is incomplete, show what is unknown.
- A placeholder Increment needs planning. Its dependents are `Planned` WorkItems whose own or
  inherited prerequisites include it and `Planned` or `Active` Increments that declare it. Assess
  whether detailing it would advance upcoming work and whether its planning inputs are available.
  Its dependents' effective prerequisites and the placeholder's own effective prerequisites help
  identify upcoming need. A dependent must still wait on the placeholder's delivered outcome as
  required by the dependency graph, including prerequisites inherited when members are detailed.
  A read-only assessment may flag a placeholder based on recorded prerequisites and nearby ready
  work, but this signal does not settle planning readiness or urgency. The Planner and Orchestrator
  use current inputs and coordination needs to decide when to detail it.

Waves group planned parallel work. Readiness and compatible write scopes govern dispatch.
