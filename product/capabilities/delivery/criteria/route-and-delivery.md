---
type: Criterion
title: Delivery checks reflect the change’s actual effects
description: >-
  A bounded correction can be checked directly, and wider effects are addressed before
  dependent work proceeds.
refinement: Sketched
capability: /capabilities/delivery/proportional-coordination
variants:
- /capabilities/delivery/variants/direct-correction
- /capabilities/delivery/variants/managed-delivery
status: stable
---
# Delivery checks reflect the change’s actual effects

For a bounded catalog-default change within the agent’s authority, the owner can request the change
and receive a checked result without choosing a workflow. The diff shows the intended edit, and an
ordinary lookup selects the requested bundle.

If a change labelled “hotfix” reveals that dependent work relies on a shared guarantee, check what
happened before that work proceeded. The person or agent with authority settled any required
decision, and verification covered the affected guarantee. Where contributors’ changes had to work
together, ownership was clear and the combined result was checked. If a required decision is still
pending, the work that depends on it is still pending too.

For example, when a project changes a migration skill, the owner and agents can identify which
assignments use the changed guidance and which compatibility guarantees their checks must still
cover. Whoever decides whether to keep the extension can compare the migration work it saves with
the recurring work of updating it as supported versions change. A qualitative comparison is
sufficient.

The agents’ report identifies the change’s actual effect, the checks performed and the remaining
uncertainties. Anything that could not be checked directly is reported as an uncertainty, not as
checked. Any independent review identifies the actual reviewer and assessed scope.

## User-facing handoffs

When the user asks to clarify a feature, the result identifies the agreed behavior and remaining
choices. If a technical decision is ready to refine, the user can see the specific decision and what
it will enable. When the user asks only to refine a feature and the design is ready, the result
names the implementable slice and offers planning if coordination would help, or direct
implementation if the change is bounded.

After a planning-only request, the user can identify the first contribution that can start, why it
is ready, and which dependent work waits for a prerequisite. Execution is offered for that
contribution. If the request already covers delivery, eligible work proceeds within the existing
authorization. For a request that ends at one of these stages, the user can stop with the result
from that stage. When a required decision remains open, the report names what it affects so the user
can see what may still proceed.

For a setup-only request in a fresh repository, the user can inspect the initialized Product and
Planning bundles. Their concept types and guidance are available, and the bundles are ready for the
user's own records. Each new bundle contains only scaffold content. The setup report offers defining
Product intent or ingesting selected project material as next actions. The user can also stop at
setup with the initialized bundles.

## Model selection and dispatch

Compare these cases through the delivery workflow. Observe which assignments are made, their order,
who actually completes and checks them, and which actions remain pending.

- **Main session.** Ask the main session in its Orchestrator role to inspect an existing plan and
  report readiness. It can establish the prerequisite outcomes and explain which contribution
  can start within its own scope. A Builder in the main session can likewise carry out a managed
  assignment whose prerequisites and shared decisions are settled, following its plan and checks.
- **One assignment.** Give the main session one bounded contribution outside its role, with one
  eligible assignee available. The assignee receives the contribution and its checks, and the
  main session performs only work within its own scope.
- **Concurrent assignments.** Give the main session two ready contributions with compatible scopes,
  settled inputs and a concrete benefit from overlap. With permission, capacity and eligible
  assignees, both begin work before either finishes and return attributable results for the
  applicable combined check. Ordered observations of starts and finishes can establish overlap.
  When the evidence shows only planned starts or launch acknowledgments, overlap stays unverified.
  Repeat with a missing prerequisite or conflicting resource use. The affected start waits or is
  sequenced safely while other ready work can proceed.
- **Spare capacity.** Give an eligible main session two small, ready contributions with compatible
  scopes and spare subagent capacity. The session already has the context to complete and check
  both. Briefing and checking a second assignee would take longer than completing both in sequence
  with comparable assurance. The session completes and checks both directly. Dispatching them
  concurrently merely to use free slots fails this case.
- **Independent review.** Seed a compatibility failure missed by the producer's checks. An
  eligible reviewer distinct from the producer exercises the affected case on the identified
  candidate, reports the failure, and the dependent delivery remains pending. One reviewer
  suffices when they can cover the material questions. Reusing the producer's checks as an
  independent assessment fails this case.
- **User limits.** Repeat the concurrent case with an otherwise dispatch-capable session and an
  explicit user direction to sequence assignments. Observe sequential execution. Repeat with
  delegation prohibited. The main session performs eligible actions within its fixed role and
  reports any remaining assignment that requires another actor.
- **Unavailable dispatch or binding.** Repeat the concurrent case in a session that permits
  only one active subagent at a time. Sequence eligible work when concurrency is optional. A missing
  required binding stops that assignment before it starts. A known mismatch or an exact
  required binding that cannot be established pauses affected work under
  [model selection](../../../architecture/dimensions/model-selection.md). If a required role or
  independent reviewer is unavailable, report the dependency and leave the affected action
  pending unless an authorized alternative satisfies it.

Repeat with Increments that progress concurrently in independently arranged sessions, each within
its own execution limits. A coordinating session with no free subagent slots can still coordinate
through existing handoffs and assess the combined result using the applicable checks. Deferring
those independently arranged contributions solely because the coordinating session has no free
launch slots fails this case.
