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
| Evaluate how a skill guides a realistic assignment | Orchestrate, Build and Verify reference the shared `resources/procedures/skill-evaluation.md`. | Builder prepares the exact package candidate and disposable fixture. An assigned Verifier assesses the candidate independently under the existing evidence rules. Compare observed decisions and effects with the criteria for the case. |

Independent review and semantic audit are delivered as declared resources of their consuming
skills. Each host skill resolves the shared skill evaluation procedure from its installed resources.
The Product contracts define review triggers, authority and evidence requirements.
[Coordination workflow](../../architecture/coordination/workflow.md#independent-assessments) ·
[Product assurance](../../architecture/knowledge-model/product-assurance.md#producer-checks-and-independent-review) ·
[Evidence for change outcomes](../../architecture/coordination/evidence.md)

## Review recorded session usage

Review Sessions ships `resources/session/session-index.py` as its installed
`scripts/session-index.py`. The index supports text-turn discovery and an exclusive `--usage` mode
for context growth, token expenditure and tool-output volume within the user-authorized selection.
Both modes read explicitly named regular JSONL files for one selected host. They share a limit of
ten files and a 16 MiB prefix per file. Results identify inputs by position and source observations
by line number, with unavailable and partial coverage surfaced to the reviewer. Paging with
`--after-line` traverses the scanned prefix, up to 60 turns or calls per page. Usage aggregates
cover the prefix and call deltas retain the preceding call across page boundaries.

Usage mode derives first, peak and final context, cumulative tokens and compactions from native
usage events. Codex uses `token_count` events, deduplicating repeated cumulative totals and
summing per-call input and output when cumulative usage is absent. It also reports the context
window, thread source and result truncation markers. Claude Code groups usage by message ID,
combines fresh and cached input, and keeps sidechain usage and synthetic zero-usage records separate
from the main-thread context series. It reports attachment volumes and visible assistant output
characters alongside token counts. Tool calls and results are correlated by native call ID, with
result characters aggregated by tool name and the largest ten results attributable by source line.
The largest 60 tool groups and an omitted-group count bound the aggregate output.

The index is a local, read-only assessment. Its JSON exposes counts, bounded type and tool names,
coverage and source positions. Transcript content, paths, raw metadata, arguments and IDs stay in
the authorized local context. Reviewers compare usage patterns within the same host because the
native token measures differ. Missing events, unparsed results, byte limits and changing files
limit conclusions about activity and volume. Inspect the selected native evidence before attributing
a cause or inferring an absent action. The packaged session-index tests in
`scripts/tests/test_package_harness.py` exercise synthetic
records for both hosts, deduplication, sidechains, pagination, result pairing, bounded grouping,
partial coverage and privacy. Live host review and any separately authorized native analysis need
their own evidence.
[Session mining](../../capabilities/improvement/session-mining.md) ·
[Session review procedure](../../../package/harness-src/resources/procedures/session-review.md#review-selected-sessions) ·
[Optional native analysis](../../../package/harness-src/resources/procedures/session-review.md#optional-native-analysis)

## Consult a role on another host

Orchestrate, Advise and Calibrate reference the shared
[cross-host consultation procedure](../../../package/harness-src/resources/procedures/cross-host-consultation.md).
For a read-only Advisor, Explorer or Surveyor consultation, the calling session selects the other
host and resolves the role-specific model and effort under target guidance. A native controller
dispatches the packaged role with fresh context and relays its response. Codex discovery uses the
registered role link and matching installed cache. Claude Code can load the selected package for
the controller process while disabling the installed copy. Host records establish origin, requested
binding and observable applied settings. Codex child metadata can establish applied model and effort.
Claude Code controller events identify the child model, while applied effort needs an independent
observation. Hold dependent decisions when role, origin or observed settings differ. Keep controller
briefs and native events private. Writing assignments and judged comparisons use Calibrate native
launches. The package tests check the shared procedure links. An actual consultation needs native
discovery and binding evidence.
[Role authority](../../architecture/coordination/role-authority.md) ·
[Confirm origin and binding](../../../package/harness-src/resources/procedures/cross-host-consultation.md#confirm-origin-and-binding)

## Evaluate dispatch choices

Use the canonical [Orchestrate skill](../../../package/harness-src/skills/orchestrate.md)
to carry the [dispatch choice](../../architecture/coordination/workflow.md#choose-where-work-runs)
in its `Choose and dispatch work` section.
Keep actor selection and scheduling in the running host. Use the existing direct and recorded
handoffs and the selected project's capacity, ownership and hold observations. Plan Work's
read-only batch assessment can inform recorded dispatch. Confirm host starts and use the
existing guarded Planning path where a start must be recorded.
[WorkItem handoff](../planning/workflow.md#assign-hand-off-and-resume)

For replay, use the same identified source candidate for both selected host packages when
evaluating cross-host behavior. Inspect role and skill discovery and effective bindings in fresh
sessions before exercising ordinary Orchestrate requests. Report observations at the selected
package and host scope. Reuse the current role definitions, handoff procedure and [skill evaluation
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

A package comparison establishes the delivered instructions and resource bytes. A semantic audit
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

Consider further automation when a repeated review or evaluation demonstrates a specific costly or
error-prone comparison. Compare the same findings, evidence gaps and attribution against the direct
workflow, including the effort of assembling the inputs and the judgment reviewers still need to
exercise.
