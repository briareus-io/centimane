---
type: Contract
title: Product assurance
description: >-
  When evidence establishes Product behavior, how known failures are accepted and
  removed, and what structural checks do not establish.
refinement: Sketched
depends_on:
- /architecture/knowledge-model/product-model
- /architecture/coordination/evidence
- /architecture/coordination/role-authority
status: draft
---
# Product assurance

## Verification evidence and validity

Test the intended outcome for the claimed scope. A result applies to the candidate, configuration
and governing definitions actually assessed. If any changes in a way that could alter the result,
reassess the affected claim before relying on it. The earlier observation remains recoverable for
its original scope. The [evidence agreement](../coordination/evidence.md) owns what a result reports.

Review each claim at the scope it supports. If a change leaves a claim's applicable guarantees and
observed conditions unaffected, record the basis and limits for reusing the original observation.
If applicability remains unknown, keep the affected check pending. Reuse identifies the actual
original observation and establishes eligibility only for the unaffected claim. A combined result
requires evidence for the combined candidate.
[Reconciling contract drift](../coordination/knowledge-lifecycle.md#reconcile-contract-drift-during-a-suspension)

### Producer checks and independent review

A producer's check can establish the observed result of a [direct
correction](../../capabilities/delivery/variants/direct-correction.md) when independent review is
unnecessary. Decide the need for [independent
review](../../capabilities/coordination/variants/independent-review.md) from the consequences,
remaining uncertainty and any applicable review requirement. Follow [managed
delivery](../../capabilities/delivery/variants/managed-delivery.md) in deciding review needs
separately from [planning needs](planning-model.md#when-to-keep-a-planning-record). A stated review
requirement from whoever decides the change binds. The
[Orchestrate skill](../../../package/harness-src/skills/orchestrate.md#choose-and-dispatch-work)
lists the operational verification triggers.
Independent review requires a reviewer who did not produce the candidate.

Size review to what can change the decision. Select the dimensions where a consequential error,
unexamined assumption or weak evidence could affect the candidate's intended outcome or a shared
guarantee. Consider requested perspectives and the work that will rely on the result. The table
illustrates how the questions change with the candidate.

| Candidate | Questions that may matter |
| --- | --- |
| Intent | Are the intended outcome, consumers and scope clear and consistent with the owner's direction? |
| Capabilities and criteria | Will the behavior meet that intent, including material variants and failure cases? Can the criteria distinguish success from failure? |
| Architecture | Is the design the simplest sufficient one? Does it preserve applicable guarantees and address performance, security or other constraints that shape the design? |
| Technical design or Specification | Do interfaces, state and failure behavior realize the architecture? Are compatibility, migration and observable checks defined where needed? |
| Planning | Do ownership, order, dependencies and handoffs support delivery of the agreed result, with suitable checks and recovery where needed? |
| Implementation | Does the revision uphold its contracts through the public path? Are relevant security boundaries, supported behavior, error handling and maintainability adequately checked? |
| Integration or acceptance evidence | Does the combined candidate meet the selected outcomes in the relevant configuration? Are the observations sufficient for the decision they support? |

A proposed design can be assessed against intent and constraints using its rationale, models or
feasibility evidence. Claims about realized behavior need observations appropriate to that
behavior. Reassess affected dimensions when a candidate or its governing assumptions change.
[Coordination](../coordination/workflow.md#independent-assessments) owns reviewer selection and
synthesis.

## Accepted deviations and completion

Only the owner, or an authorized human delegate within the scope granted to that person, can accept
a known unmet criterion or contract guarantee, as described in [role and decision
authority](../coordination/role-authority.md#decisions). The acceptance states the failure and
affected configuration, the reason, who accepted it and when it is to be reassessed. The actual
observation and its limits stay visible.

Acceptance lets work that relies on it proceed. The requirement remains unmet, and the acceptance
establishes no compliance beyond its stated scope. Remove the deviation when current evidence
meeting this agreement establishes that the requirement is met, or when the requirement itself is
changed under its own authority. Reassess the deviation when its stated condition occurs or the
accepted scope changes. A failed invariant cannot be accepted as a deviation.

## Invariant failure policy

Treat an applicable failed invariant as an unresolved failure. Work that depends on the invariant
does not complete while the failure stands. Resolve it by fixing the behavior or explicitly refining
the invariant under the authority appropriate to the effects of that change, as described in [role
and decision authority](../coordination/role-authority.md#decisions).

## Integrity checks

Structure and reference checks are those OKF defines for the bundle. A structure or reference check
establishes only that definitions are well-formed and their references resolve. It does not
establish their meaning or that an outcome was achieved; assess those separately. When a change
affects several concepts, check that their scope and relationships still agree.
