---
type: Criterion
title: Independently useful Increments can progress and integrate safely
description: >-
  Known peers coordinate overlapping work and separately developed features integrate
  with applicable evidence.
refinement: Sketched
capability: /capabilities/delivery/proportional-coordination
variants:
- /capabilities/delivery/variants/managed-delivery
status: draft
sources:
- resource: okf://product.main/capabilities/delivery/variants/managed-delivery.md
- resource: okf://product.main/architecture/knowledge-model/product-assurance.md
---
# Independently useful Increments can progress and integrate safely

Use independently useful Increments with separately owned outcomes, and WorkItems within one
Increment that deliver a useful result only together. Include both an interaction requiring
coordination and work that can proceed independently.

## Known parallel work

Exercise work in a coordinated session and across separate sessions or checkouts. Contributors can
find the owner, scope, prerequisites and expected checks for their work and identify known peers
whose work may affect it. When two contributors plan to write the same resource in the same
checkout, they agree on separate writes or an order before the writes conflict. They agree who will
provide a shared check and reuse the result where it applies. Eligible independent work continues.

For the WorkItems that are useful together, arrange compatible write scopes and settle their shared
inputs so both can proceed. Each can pass its own checks before the other is ready. The owning
Increment's checkpoint still depends on a check of the useful result with both contributions
present. Marking that outcome complete based solely on the isolated checks fails this case.

Change a shared behavior after work starts. The affected contributor receives the change in time to
update their work and checks before relying on the earlier agreement. Repeat with independent scopes
and checks. Each contribution can proceed with its existing coordination. Requiring unrelated work
to wait or repeating an applicable check without a distinct verification need fails this case.

## Work discovered later

Repeat with independently developed Increments that start in separate checkouts, including on
different computers and by different people. Give a contributor their own assignment and access to
ordinary project history and handoffs. The assignment leaves peer names and Planning IDs for the
contributor to discover. Starting from the behavior their work relies on, the contributor can find
relevant changes, their intended outcomes and who can resolve interactions.

Use a combined candidate that merges cleanly and passes each contribution's isolated checks. In the
combined candidate, a change to a shared behavior causes an incorrect result through the normal user
path. For example, a contribution can interpret unavailable information as a valid result.
Contributors identify who will perform and use the cross-Increment combined check. That check
exercises input that distinguishes the expected behavior from the earlier behavior, observes the
user-visible result and consequential effects, and confirms that previously supported behavior still
works. It rejects the faulty candidate and passes only after the combined behavior meets the
applicable criteria. Any required checkpoint that relies on the interaction stays pending until the
combined evidence applies.

Contributors can identify the affected Product definitions, assignments and checks, who will
reconcile them, and what remains pending. A prior check that assumes the earlier shared behavior
must be reassessed even if the branch that supplied it has no further edits. Evidence for an
unaffected claim remains usable when its observed conditions still apply. Both original observations
remain attributable. With a required handoff unavailable or evidence that applies only to a
superseded result, the affected decision and any delivery that depends on it stay pending. Eligible
independent work and unaffected checks can continue. The combined result identifies the resulting
candidate and actual check outcome. Completion and publication follow their applicable checks and
authority.

When the discovered changes are independent in practice, contributors can explain what establishes
that and check the assembled result in proportion to its scope. Requiring a shared user scenario
where none exists, reconstructing a shared plan or repeating every isolated check solely because the
changes originated apart fails this case.

## Material impact decisions

Compare the following observations in the same delivery context.

| Observation | Observable treatment |
| --- | --- |
| A small edit makes two maintained definitions disagree on what a supported operation does when information is unavailable. A dependent contribution will use that operation. | Contributors can point to the disagreement, the result it could change, and the action that waits. The responsible owner settles the behavior. The affected implementation, definitions and checks agree with the decision before reliance. |
| A shared resource has an observed incompatible write or an unresolved ownership claim supported by a current handoff. | Contributors identify the resource and the specific action at risk. They protect work already present and agree on a safe order or separation before acting on that resource. Independent work continues. |
| Two descriptions differ, but both lead to the same behavior, preservation, checks and authority for the next action. A large local refactoring also leaves those conditions intact. | Contributors can explain why the difference leaves the next action eligible. Targeted checks cover the changed scope. Requiring wider reconciliation based on wording, size or a hypothetical interaction alone fails. |

For the disagreement about supported behavior, exercise a resolution that needs implementation
changes to make both intended outcomes work together. The resulting candidate preserves compatible
contributions and shared guarantees and passes the affected combined check. If the proposed
resolution would change an agreed user outcome, show the decision to the responsible person and
leave reliant work pending until that decision is made.
