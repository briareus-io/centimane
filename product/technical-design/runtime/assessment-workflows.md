---
type: TechnicalDesign
title: Skill workflows for independent assessment
description: >-
  Map scoped review, semantic audit and skill evaluation to authored host skills and
  reported evidence.
refinement: Sketched
realizes:
- /architecture/coordination/skill-composition
- /architecture/coordination/workflow
- /architecture/coordination/evidence
- /architecture/coordination/cli-assessments
status: draft
---
# Skill workflows for independent assessment

The assignment determines which skill owns the assessment, as the table below describes. Skill
source Markdown and
declared resources define what an agent receives. The project's Product and Planning bundles
supply the task's definitions and evidence. Read the scope and authority from the actual
assignment.
[Role and skill composition](../../architecture/coordination/skill-composition.md) ·
[Resource delivery](assets-and-hosts.md#deliver-skill-resources)

## Select the procedure

| Assignment | Canonical skill and resource | Method and output |
| --- | --- | --- |
| Review a candidate from one or several independent perspectives | Orchestrate declares `resources/procedures/independent-review.md`. | Give eligible assessors the same identified candidate and governing evidence. Collect their first findings independently when assigning separate assessments. Return one attributable synthesis with coverage, consequential findings, disagreements and gaps. |
| Compare selected meanings in Product, Planning or skill sources | Survey declares `resources/procedures/semantic-audit.md`. | Use scoped native OKF retrieval and compare the actual claims and their applicability. Report contradictions, compatible distinctions and unknowns with the evidence for each conclusion. |
| Review explicitly selected sessions | [Review Sessions](../../../package/harness-src/skills/review-sessions.md) owns the session index and [interpretation procedure](../../../package/harness-src/resources/procedures/session-review.md#interpret-the-selected-evidence). | Return scoped findings with cited turns, plausible explanations and evidence gaps. |
| Evaluate how a skill guides a realistic assignment | Orchestrate, Build and Verify reference the shared `resources/procedures/skill-evaluation.md`. | Builder prepares the exact rendered candidate and disposable fixture. An assigned Verifier assesses the candidate independently under the existing evidence rules. Compare observed decisions and effects with the criteria for the case. |

Independent review and semantic audit are copied under `references/procedures/` in their owning
skills. Each host skill resolves the shared skill evaluation procedure from its installed resources.
The Product contracts define review triggers, authority and evidence requirements.
[Coordination workflow](../../architecture/coordination/workflow.md#independent-assessments) ·
[Product assurance](../../architecture/knowledge-model/product-assurance.md#producer-checks-and-independent-review) ·
[Evidence for change outcomes](../../architecture/coordination/evidence.md)

## Evaluate dispatch choices

Use the canonical [Orchestrate skill](../../../package/harness-src/skills/orchestrate.md)
to carry the [dispatch choice](../../architecture/coordination/workflow.md#choose-where-work-runs)
in its `Choose and dispatch work` section.
Keep actor selection and scheduling in the running host. Use the existing direct and recorded
handoffs and the selected project's capacity, ownership and hold observations. Plan Work's
read-only batch assessment can inform recorded dispatch. Confirm host starts and use the
existing guarded Planning path where a start must be recorded.
[WorkItem handoff](../knowledge/planning-workflow.md#assign-hand-off-and-resume)

For replay, use the same identified source candidate for both selected host packages when
evaluating cross-host behavior. Inspect role and skill discovery and effective bindings in fresh
sessions before exercising ordinary Orchestrate requests. The original pilot used repository
renders. Report new observations at the selected package and host scope.
Reuse the current role definitions, handoff procedure and [skill evaluation
procedure](../../../package/harness-src/resources/procedures/skill-evaluation.md). Starting from
the user's request, choose representative cases from the [delivery
criterion](../../capabilities/delivery/criteria/route-and-delivery.md#model-selection-and-dispatch).
Use its cases for work kept in one session, a bounded delegation and eligible parallel
assignments. Include the case where briefing and integration outweigh the benefit of splitting
work, the constraint on dispatch from the user, and the case where an eligible independent
reviewer adds judgment after production. Vary a prerequisite or available actor to observe
reevaluation.

Capture actual role handles, effective settings when observable, distinct review actors where
required, and the resulting candidate and checks. For a claim of concurrency, use ordered host
observations of work starting and finishing. Establish that both assignees began work before either
finished. Keep a requested dispatch and a launch separate from the observed start of work. Report
overlap as unverified when the observed events cannot establish it. Competing writes to the same
resource and self-checks offered as independent review fail the relevant cases.

## Audit declared relationships

When comparing the declared scope of several Product Specifications, Survey can expand the relevant
outbound rules from a scoped search. Use the search summary for the primary rows and the expansion
summary for edge delivery. If either is incomplete, recover the needed material or limit the claim.
Read the actual source and target definitions before assessing their meaning or applicability.
Follow Planning relationships or skill source dependencies only when the audit scope calls for them.
[Product review expansion](../knowledge/product-layer-review.md#expand-declared-specification-relationships)

## Evidence boundaries

A render comparison establishes the delivered instructions and resource bytes. A semantic audit
can establish what a scoped source says and where its meaning conflicts. An actual skill evaluation
records the candidate, effective host and actor, task, fixture, observed actions and effects. A
missing host, eligible reviewer or source is a gap in the corresponding evidence. Pass findings
that call for changes to the role with authority over the affected work. Keep release acceptance a
separate decision with its own evidence.
[Independent review procedure](../../../package/harness-src/resources/procedures/independent-review.md) ·
[Semantic audit procedure](../../../package/harness-src/resources/procedures/semantic-audit.md) ·
[Skill evaluation procedure](../../../package/harness-src/resources/procedures/skill-evaluation.md)

For changes to an extension or its consultation points, the shared skill evaluation procedure
tests authoring and ordinary use separately. Its result identifies what the maintainer could author,
which rule the workflow resolved, and what action the host actually took. See the held-out
project customization scenario in the procedure.
[Project-specific skill and knowledge evaluation](../../../package/harness-src/resources/procedures/skill-evaluation.md#evaluate-project-specific-skills-and-knowledge)

## Compare evidence

During review synthesis or skill evaluation, the Orchestrator or Verifier reads the expected checks
from the assignment and compares the selected observations directly. Use the recorded candidate
identity, scoped check, actual host and effective settings, contributor identities, outcome and
limits. Confirm source bytes or file modes with ordinary Git and file comparisons where the check
depends on them. Preserve exact mismatches and distinguish missing observations from observed
failures.

A matching candidate and scope can carry a failed outcome. Separate Codex and Claude Code checks
leave a separately required combined check open unless the evaluation criteria permit composed
coverage. Record any known producer and reviewer overlap and report an unknown reviewer or
unobserved setting as unavailable. The assigned reviewer judges independence, applicability and
whether the expected coverage has been established.
[Evidence comparison obligations](../../architecture/coordination/cli-assessments.md#evidence-comparison)

Standalone automation is deferred. Reconsider it when a repeated review or evaluation demonstrates a
specific costly or error-prone comparison. Compare the same findings, evidence gaps and attribution
against the direct workflow, including the effort of assembling the inputs and the judgment
reviewers still need to exercise.

## Scoped assessment delivery evidence

Delivery included the canonical procedures and both generated host packages. The Builder rendered
the root configuration in isolation and checked the generated paths, bytes, modes, role routes and
mounted resources for Codex and Claude Code.

Scoped Codex trials exercised single-reviewer and separate-perspective dispatch and synthesis. The
independent findings led to clearer reviewer and evaluator guidance and added a separate acceptance
case for a missing primary Specification. Survey trials with native OKF 0.6.11 distinguished
incomplete primary pages from incomplete relationship expansion, recovered the missing definitions
and compared contradictory, compatible and uncertain claims. The first trials exposed a weak
handoff. With the governing role definition supplied, a fresh Surveyor named the roles authorized to
act and left the disposable fixture unchanged. The assigned independent Verifier corroborated the
recovered definitions, authority handoff and preserved fixture state against the recorded calls,
rubric and source definitions.

This evidence covers the delivered packages and the observed Codex cases. Claude Code coverage was
package inspection. The native recorder captured OKF actions, and the Surveyor reported reading the
rendered procedure. Independent telemetry for instruction-reading order and most inference settings
was unavailable. Release acceptance remains a separate decision.

The retired Specification retains its exact acceptance scope in Git. The same retirement commit also
removed the completed checkpoint and its member records. Their preceding versions retain the
contributors, settings, trial inputs and limits.

```sh
record=product/specifications/skill-assessment-workflows.md
retirement=$(git log -1 --diff-filter=D --format=%H -- "$record")
checkpoint="planning/increments/${record##*/}"
git show "${retirement}^:$record"
git show "${retirement}^:$checkpoint"
git ls-tree -r --name-only "${retirement}^" -- "${checkpoint%.md}"
```
