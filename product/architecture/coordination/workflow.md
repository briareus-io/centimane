---
type: Contract
title: Centimane coordination model
description: >-
  Assignments and dispatch between fixed roles, synthesis of independent assessments,
  existing and interrupted work, and Centimane functions over base tooling.
refinement: Sketched
depends_on:
- /architecture/coordination/role-authority
status: draft
---

# Centimane coordination model

## Assignments and handoffs

When giving an assignment, including a handoff, give the assignee the following information.

- The task and expected outcome
- The request and definitions the task starts from
- The bundles, files or host locations where the assignee may write
- The checks the result must pass
- Any decision, hold or mandate limit that binds the work

An input belongs in the assignment when it can change a decision or the outcome. When one of these
inputs changes after the assignment, whoever gave it tells the assignee before relying on the
result.

Where project guidance can change a decision, include its owning reference, applicability and
any unresolved source or conflict in the assignment's starting definitions. For cross-repository
work, name the affected checkout and bundle context when they differ from the coordinator's.
An assignee uses the applicable context to establish the rules before acting.
[Select project guidance](skill-composition.md#select-project-guidance)

Record whether the assignment depends on the same source observation or the state current when
the recipient acts. For a same-source assignment, supply the previously checked text with its source
identity or give the recipient a usable way to retrieve that exact observation. For current-source
work, refresh the affected selection and governing material when currentness is uncertain. An active
recipient can reuse already delivered material for the same decision while scope, instructions, source
conditions and applicability remain current. A handoff to a fresh recipient supplies the governing
text and applicable instructions, or establishes that the recipient can retrieve them at the required
scope before acting. If the recipient cannot perform the lookup, forward only authorized passages and
instructions as readable text or a verified accessible artifact. Give the independent assessor a
usable source baseline and access suited to the assessment. Report unresolved receipt or applicability
before the dependent decision. Recheck live authority, readiness and write guards at the action.
[Context scope and reuse](../../capabilities/knowledge/criteria/decision-context-scope-and-reuse.md) ·
[Source reads](skill-composition.md#source-reads)

Work outside an agent's role goes to a role whose write scope covers it, under the pass rule in
[role authority](role-authority.md#roles). Use [direct
correction](../../capabilities/delivery/variants/direct-correction.md) or [managed
delivery](../../capabilities/delivery/variants/managed-delivery.md) according to the work's
effects and coordination needs. Apply the [parallel delivery agreement](parallel-delivery.md)
when contributions run concurrently or meet after separate development.

The Orchestrator may stage and commit a candidate exactly as checked once the applicable checks
have passed on that candidate. A merge conflict, fix-up or regeneration goes back to a Builder.
Apply [Product assurance](../knowledge-model/product-assurance.md#producer-checks-and-independent-review)
to decide whether those checks include independent review. Other roles, including a Builder
committing its own scoped change, commit only when their assignment explicitly authorizes it.
This commit rule is advisory and relies on agents following their assignments.

Follow the target project's authorized integration and publication policy. When that policy calls
for retiring review or acceptance files during integration, the Orchestrator coordinates the cleanup
and reference reconciliation with the responsible writers. Preserve recoverable evidence and any
evidence surviving work still needs under the [retention agreement](../knowledge-model/retention.md).
Before publication, check the resulting candidate against the accepted delivery and any authorized
cleanup. Route other differences through the applicable production and assurance checks.

## Continue or offer the next stage

When a stage finishes, use its result and the user's requested outcome to determine the next
eligible action. Continue through an authorized outcome. When the user requested only the current
stage, report what is ready and offer a specific next action. Offer a choice when it changes how the
user wants to proceed. An unresolved scope, material decision or prerequisite limits the dependent
work. Continue eligible independent work within the assignment.

After adoption of an empty Product scaffold, offer to define Intent or ingest the user's existing
material. Once intent is settled, offer refinement for unresolved design and planning when
coordination warrants it. A sound plan can lead to assignment and implementation. Delivery results
can lead to verification and reconciliation where those checks apply. Use the same scope and
authority rules for each continuation. A stage result carries the decisions already made,
remaining limits and the proposed route. A work record serves an actual coordination need, and
acceptance comes from the authorized person or applicable evidence.
[Delivery route criteria](../../capabilities/delivery/criteria/route-and-delivery.md)

Carry each materially distinct governing design obligation and acceptance outcome into the
responsible implementation handoff and assessment scope. Resolve a conflicting handoff or an
uncovered obligation with its owning authority before accepting the dependent result. At completion,
connect each applicable obligation to attributable evidence for the selected candidate or an
authorized disposition. A narrower work-item brief or passing check covers its stated scope. Carry
uncovered obligations and their effects forward in the existing workflow.

## Choose where work runs

Choose where to run the next bounded action the current session is authorized to arrange.
Identify its outcome, required role, authority, inputs and any need for independent judgment.
Contributors already working under separate assignments retain those assignments and can
coordinate through handoffs. Apply the [delegation and model selection
outcome](../../capabilities/delivery/proportional-coordination.md#delegation-and-model-selection) and use
the simplest route that satisfies those conditions and the user's direction. The main session
is responsible for the user-facing result. Its fixed role governs what it can do. The
Orchestrator keeps coordination, dispatch, synthesis and authorized routine Planning updates.
Implementation and independent verification go to their eligible roles under
[role authority](role-authority.md#roles).

1. **Use the current session** when its actual role, assignment and available checks are
   sufficient, and a separate assignment would add little to the outcome. Use its existing
   context for tightly connected steps within that scope. A producer's own check establishes
   only the observations it made under [Product assurance](../knowledge-model/product-assurance.md).
2. **Dispatch one eligible agent** when authority or independence requires a separate actor,
   or when specialist judgment or a bounded handoff materially improves delivery. Give one
   assignee a tightly coupled sequence they can own and check. If later steps need another
   role or a verified predecessor result, hand them off when that input is ready. Direct
   dispatch and recorded handoff remain available according to the coordination need.
3. **Dispatch agents in parallel** when multiple eligible assignments can advance during
   the same window. Weigh gains in time to the checked outcome or material risk reduction
   against briefing, coordination, integration and verification. Confirm settled shared inputs,
   prerequisites, compatible writes or independent review scopes, and a way to use or
   combine the results. For parallel contributions, apply the [parallel delivery
   agreement](parallel-delivery.md). For multiple independent perspectives, use
   [independent assessments](#independent-assessments).

Respect explicit user direction on delegation, actors and sequencing within applicable authority and
host capabilities. Use observed free capacity and permitted delegation depth as limits. Confirm
readiness and benefit separately. Have the authorized Orchestrator identify who receives each result
and owns any combined check. Use existing assignments or Planning records where contributors need
them. When optional parallel execution is unavailable, use an eligible sequence if it serves the
requested outcome. If a required actor, independence or execution arrangement is unavailable,
report the affected action and continue eligible work. Apply [model
selection](../dimensions/model-selection.md) when an eligible definition or required binding
is unavailable.

Reevaluate at handoff and when ownership, inputs, capacity, holds or the expected benefit
change. If new evidence makes overlapping work unsafe, preserve live ownership and change only
the affected assignments. Recheck their readiness before resuming. If an effect is unknown,
follow [interrupted work](#existing-changes-and-interrupted-work) before repeating it. Report
actual contributors and observed execution under the [evidence agreement](evidence.md).
Scheduling intent alone supplies no observation of a start, overlap or completed check.

## Select an agent for dispatch

Choose the role first from the outcome, write scope, decision authority, and any required
independence. Resolve the actual host's eligible definition for that fixed role, then use the
assignment target's model selection policy to select its model and effort. Establish the native launch
context before consequential work begins.
[Guidance-selected bindings](../options/model-selection/guidance-selected-bindings.md)

Size the choice to the ambiguity of the work, the knowledge and judgment it needs, the consequences
of a mistake, and the cost and feasibility of reversal. Give extra weight to security, data, and
shared guarantees. A one-line change to access control may need stronger reasoning and independent
review.

When the target policy uses task complexity, assess it using the referenced criteria and apply
the policy's model tier and host binding. A known label correction and a consequential change to
a shared interface can use the same Builder with different settings. State the selected role,
governing policy, assessed complexity and model tier when applicable, and requested pair. Follow the model selection rules for
unavailable or mismatched settings.
[Model selection](../dimensions/model-selection.md)

## Independent assessments

Use [Product assurance](../knowledge-model/product-assurance.md#producer-checks-and-independent-review)
to determine review need and dimensions. The Orchestrator gives reviewers the same exact
candidate, governing obligations, decision context and available evidence. Assign one eligible,
independent reviewer when that reviewer can credibly cover the material dimensions. Use multiple
independent reviewers when distinct expertise or separate judgments can materially improve the
decision. Give each reviewer explicit coverage and preserve judgment independence until synthesis.
Apply [fixed role instances](../invariants/fixed-role-instances.md) to contributor identity.

For example, a proposed job queue may improve throughput while adding operational complexity. Review
whether a simpler design can meet the workload, which performance assumptions need measurement, and
whether the added behavior still serves agreed intent. One reviewer can assess all three when
qualified. A separate performance reviewer is useful if the capacity judgment needs specialist
analysis that the other reviewer cannot provide.

For an implementation that changes access control, assess security against the authorization
contract through the user-facing path. Assess code quality through supported behavior, error
handling and maintainability. Separate security and code-quality review when the needed expertise or
independent judgments would materially improve coverage. Treat check results as evidence for the
revision and configurations exercised.

For review or advice, the Orchestrator synthesizes findings for the decision-maker under
[independent assessments](../../capabilities/coordination/independent-assessments.md). Preserve consequential
findings, disagreement and gaps, identify coverage and contributors, and distinguish review from
the decision to accept or deliver. Route a finding to the role responsible for the affected
definition or work under [role authority](role-authority.md#roles). When work exposes a gap in a
higher-layer definition, use [change reconciliation](knowledge-lifecycle.md#layer-precedence) before
dependent work proceeds. Human acceptance remains with the owner or an authorized human delegate.

## Existing changes and interrupted work

Before changing a file, inspect the changes already present in it and keep every change the
assignment does not replace.

If interrupted work may already have had an effect, inspect the affected state and establish what
was done before retrying or resuming. Then continue from that state.

## Centimane functions and base tooling

Agents read, change and check knowledge with the tooling of the selected [knowledge
representation](../dimensions/knowledge-representation.md) and [knowledge
history](../dimensions/knowledge-history.md) options. A Centimane function is an operation Centimane
provides in place of using that tooling directly. A Centimane function is added only where direct use
leaves a real, repeated cost, shown by comparing the same outcome with the tooling used directly.
Centimane functions do not aim to cover the tooling's other operations or its full option set. A
Centimane function does not start an agent or call a model. Where a Centimane function exists for an
operation, skills use it. For every other operation, skills use the tooling directly, and this
remains correct after Centimane functions exist. Generating host files from Centimane sources is
Centimane's own operation, defined by [composition](../assets/composition.md); it is not a Centimane
function.

The CLI assessment agreement defines what a read-only result establishes and how to evaluate a
candidate that computes decisions agents currently make by hand.
The command inventory links the operation contracts, including Planning record changes and
optional inspection of the Centimane installation.
[CLI assessments](cli-assessments.md) ·
[Command inventory](../../technical-design/runtime/cli.md#command-inventory)

Role instructions and skills carry the workflow rules. Centimane does not enforce them by
intercepting agent actions in the host.

## Guarantee strength

Each coordination rule names its strength and what backs it.

- *Advisory* rules rely on agents following instructions.
- *Restricted* rules use rendered host configuration to block a particular way of acting while
  leaving another path available.
- *Enforced* rules have a Centimane command or test that rejects a violating state.
