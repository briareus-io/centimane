---
type: Guidance
title: Refinement procedures
description: >-
  Task-selected procedures for technical design, Specification authoring and contract
  lifecycle changes.
---
# Refinement procedures

Select the procedure for the actual assignment and load the selected Product bundle guidance. Base
examples on the selected project's code, contracts and failure cases.

For an optional worked definition, use the shared design example referenced by the Refine skill.

## Technical design

Start with the user-visible outcome, selected requirements and applicable invariants. Inspect the
existing interface, state and actual capabilities before proposing a mechanism. Distinguish an
observed implementation from a target and identify which existing concepts must change. Resolve
missing product meaning with Analyst or the appropriate decision maker; do not use a technical
choice to silently settle it.

### Construct semantic contracts

Define the agreement at each consequential boundary in terms the producer and consumer can each
check. Name the parties and their responsibilities, the trigger and scope, accepted inputs and
observable outputs. Trace a normal interaction and a failure interaction through the public path.
Use the aspects that matter to this boundary:

- **Identity and scope:** what identifies a request, resource or result; who assigns it; its
  uniqueness and lifetime; whether the same identity can mean different content; and which user or
  tenant can access it.
- **Data and ordering:** types, units and meaning; required versus optional values; whether absent,
  null and empty differ; ordering, duplicates and bounds; and the source of any default. State
  whether a consumer can rely on the order or must sort, and how schema evolution affects it.
- **Outcomes and failure:** success, rejection, partial effects and errors visible to the caller;
  distinguish a known failure from an unknown outcome. Say what remains durable and how the caller
  learns the result. Avoid promising atomicity or delivery guarantees the mechanism cannot provide.
- **Retry and configuration:** which operations are safe to repeat, how an idempotency key is
  scoped and checked, what happens when payloads differ, and how long deduplication lasts. Define
  configuration ownership, selection time and invalid or missing configuration behavior where
  these affect the agreement.

A contract specifies externally meaningful technical obligations and constants, not private
implementation steps. Criteria own observable acceptance targets and user-promised values; trace the
contract up to the applicable behavior. Refer to existing authoritative contracts rather than making
a second source of their rules. An unresolved semantic distinction is a decision or question, not an
implicit default. Before parallel work uses a contract, inspect affected consumers and coordinate
protection and reconciliation before changing meaning.

### Specify a public command

Identify who invokes the command and what they need to accomplish in the target project. Derive
repository, configuration and host selectors from that scenario. Require a host only when the work
depends on host-specific behavior or files. Give component and adapter maintenance its own scope.
Exercise the public path in a representative consumer project when the command serves project work.

For each command in scope, record the literal invocation in the owning interface or contract.
Specify subcommands and flags, which arguments are required or repeatable, defaults and conflicts,
and how selectors and relative paths resolve. Define request fields and value shapes for any
structured input. State the output modes, what each puts on standard output or standard error, the
exit code for each outcome, and any side effects or partial results the caller can rely on. Name
existing flags, output or exit behavior that scripts depend on and describe any compatibility
change.

For commands used by people and automation, give a flag-based example for a common request and a
complete JSON example for compound inputs. Show expected text and JSON results from the same
request. Specify how the input forms normalize and handle overlapping options, how callers select
the output mode, and how both results express findings, incomplete coverage and execution failures.
Use examples of a normal result and a plausible wrong result to make the compatibility and
equivalence checks observable. Keep the public agreement in Product and the code and test entry
points in the Technical Design.

### State, resources and failure boundaries

Trace the lifecycle of each consequential state or resource: creator and authoritative owner,
readers and writers, identity, persistence, visibility, expiry and cleanup. Separate durable facts
from derived caches and temporary work. Identify where ownership transfers and what a consumer can
observe while work is pending, successful or failed. For concurrent changes, identify the boundary
that serializes or detects conflicting writes and what happens to a losing writer.

Walk interruption at each material boundary: before and after a durable write, external call or
publication. Determine whether an effect is absent, present or unknown; how it is detected; whether
a retry repeats it; and who reconciles or cleans it up. State the consistency and recovery behavior
that the chosen mechanism can actually support. Do not invent a registry, transaction, role or
mandatory record when an existing mechanism suffices.

For a consequential failure guarantee, agree what may stop and what must survive. If the workflow
only partly completes or its outcome is unknown, ask what the user sees, what they can recover, and
what they can safely retry. When feasibility or cost could change that decision, exercise the
hardest part on a small, representative user path before planning work that depends on it. Take
evidence that calls the guarantee into question to its decision-maker.

### Evaluate alternatives

Before settling a consequential shared guarantee that adds cost or restricts use, identify who
relies on it. Trace an ordinary interaction that a weaker guarantee could endanger and one that the
stronger guarantee could prevent. For example, a scaffold check can protect existing files from
overwrite while allowing a customized repository whose files differ from the template. Bring any
material tradeoff about what the user may do or lose to the decision-maker.

Consider the viable existing mechanism and any materially different candidate needed for the choice.
First eliminate candidates that violate hard requirements, invariants or authority. Compare the
survivors against the specific outcome, operating constraints and failure behavior, including cost
and complexity where relevant. Mark observations separately from assumptions; identify the evidence
that would distinguish an uncertain claim and the consequence if it proves false. Consider
migration, reversibility and the point at which a decision becomes costly to undo. Retain the
selected target and concise rationale in the appropriate Product definition; retain an alternative
only when its rejection explains a consequential constraint or tradeoff. Escalate an unresolved
decision to its actual authority. A sketch or comparison is not approval or evidence of
implementation.

When proposing to add a workflow to an existing component, explain why that component should own it
and compare the nearest credible alternative. Trace a representative request from the public entry
point. Identify what the caller must know to invoke or route it and what the receiving component
must know to carry it out. Compare how each placement changes those responsibilities.

Record design-shaping decisions, shared guarantees and constraints in their owning Architecture
concepts. Describe how the agreed target realizes them in Technical Design, including relevant code
and configuration. Separate the target from current behavior and a dated inspection from runtime
proof; record material decisions with real authority.

### Prepare a design for independent implementation

Scale the detail to the next change and the intended executor. Reuse bounded investigation to map
the real entry point, owning modules or symbols, existing extension points, active configuration and
the nearest useful tests. In Technical Design, identify which anchors exist and which are proposed.
Link directly to the current owning contract, schema or fixture where a contributor needs its
values. Keep exact delivery or check revisions in Planning when they are needed later.

When mapping established capability outcomes to workflow consultation points, start from the
capability and criteria. For each affected decision, identify who needs the governing input, the
latest point at which it can still change the action, and what an observer or later reader can
check. A consultation point can serve several decisions when its timing and effect cover each one.
Keep deferred outcomes visible in the delivery scope. When choosing a discovery mechanism, compare
the viable existing mechanism on the same representative author and consumer journeys, including
distinct plausible targets when they could change the result.

For a consequential shared boundary, settle what each side supplies and consumes, including material
failure and compatibility cases. Agree a common positive example and a plausible wrong result that
the same check must reject. Prefer existing test or fixture mechanisms and expected results derived
from agreed behavior. If the adapter has yet to be written, specify the inputs and assertions and
label the check as planned. Identify the governing contract and who can change it. Return unresolved
choices with their impact and owner. Independent portions can proceed while the affected dependents
wait.

## Specification authoring

Identify the next useful change toward the technical target and the affected Product concepts. State
each material acceptance condition as the trigger, the action through the public path and the
observable result. Include cases where a missing prerequisite changes the observable result. Write a
Specification only when that change needs a distinct scope or acceptance criteria. Define the
required change and its limits, referencing the enduring requirements, contracts and completion
criteria rather than copying them. Describe any change-specific interface delta, compatibility,
migration, cleanup or failure constraint, and the observable behavior needed to establish
completion. Distinguish out-of-scope follow-up from a missing prerequisite: a slice is not complete
if its public outcome depends on an unspecified later change. Make unresolved assumptions and
authority decisions visible before they become implementation instructions.

Use the Specification and its linked definitions to judge a plausible result through the intended
user path. Check whether reasonable readers could reach different conclusions about completion. For
consequential acceptance, ask how the planned checks could pass while the user still fails to
achieve their goal. Define the observation that would distinguish that plausible wrong result from
the required outcome. Ask whether the check could also reject a result the agreed behavior permits.
Identify the obligation that warrants the restriction or narrow the check. Where the answer varies
by host, configuration or supported variant, state which outcomes must be observed in each
applicable case and which observations can cover shared behavior. Resolve differences that would
change what gets built or how it is judged. Put enduring rules in their owning definitions and
change-specific limits in the Specification. When an unresolved decision affects only part of the
scope, identify that part so independent work can proceed.

Keep the technical design as the enduring target and the Specification as this change. Leave
assignment, scheduling and work-item decomposition to Planning. Return missing requirements to
Analyst and decomposition to Planner; do not preplan the entire product or create a separate record
for every reasoning step.

## Contract and lifecycle change

Before publication or retirement, inspect affected consumers, authority and implementation evidence.
Use native OKF for authorized Product edits. Coordinate with the owner if an affected consumer has
active work or a protected operation. Update or migrate references where the changed definition
affects them and disclose missing verification.

Before renaming or removing a heading, look for consumers of its exact heading path as well as its
Markdown anchor. Include Planning WorkItem `reading` entries and applicable project guidance rule
references. Follow the project guidance lookup route for enrolled bundles. For affected WorkItems,
inspect the declared locators in the owning Planning bundle and use native exact reads of the
affected headings. Coordinate any reading update with its Planning writer. After the Product edit
and the writer's updates, confirm each affected reading resolves the intended passage before
handing it off. When a full `centimane plan context` report is needed, follow “Check declared
readings before retrieving them” in the shared project guidance procedure before running it.
A deferred row in the report still shows that its passage resolved. To check the passage text
itself, use `--json`, `--full` or the row's `Read:` command within the checked read scope.
Report any unchecked consumer or unresolved passage and hold its dependent change or handoff.
