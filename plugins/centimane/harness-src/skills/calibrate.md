---
type: Skill
title: Calibrate
description: >-
  Run owner-requested project model calibration or a judged comparison of solutions to
  one task.
resources:
- source: resources/procedures/skill-evaluation.md
  shared: true
- source: resources/procedures/project-guidance.md
  shared: true
- resources/procedures/calibration-hosts.md
- source: resources/procedures/cross-host-consultation.md
  shared: true
sources:
- id: comparison-agreement
  resource: okf://product.main/architecture/coordination/model-calibration.md
- id: comparison-design
  resource: okf://product.main/technical-design/runtime/model-calibration.md
- id: procedure-skill-evaluation
  resource: okf://harness.assets/resources/procedures/skill-evaluation.md
- id: procedure-project-guidance
  resource: okf://harness.assets/resources/procedures/project-guidance.md
- id: procedure-calibration-hosts
  resource: okf://harness.assets/resources/procedures/calibration-hosts.md
- id: procedure-cross-host-consultation
  resource: okf://harness.assets/resources/procedures/cross-host-consultation.md
---
Use the existing Orchestrator role and ordinary dispatch. Hand coordination to an eligible
Orchestrator if needed. Invoke the installed Calibrate skill on Codex or
`/centimane:calibrate` on Claude Code. Explicit ordinary-language requests reach the same preview.
Resolve operational references from the selected installed skill.

## Preview

Identify the selected project, host, deployment and native role. Use
{{resource:resources/procedures/project-guidance.md}} as consumer `calibrate`.
Resolve `calibration-cases` before proposing representative cases or choosing how to interpret
their quality, rework, time and cost. Resolve `model-selection` and any referenced task-complexity rule
for the target before previewing the ordinary binding or classifying a routing case.
Batch both when imminent. Resolve `external-source` before relying on external evidence.
Use owner nominations, project work and retained Lesson or Defect calibration follow-ups to propose
cases. Check the exact baseline, observable outcome and reproducible setup for a retained case.
Explain what each exercises and which observations could distinguish the owner's explanation
from alternatives for a past delay.
For fixture and rubric checks, use
{{resource:resources/procedures/skill-evaluation.md}}.

Present a labeled preview:

- Project, host and selected deployment. Record the actual skill and native role origins, including
  the marketplace version and scope when selected. Resolve any collision with repository roles.
- Case labels, ordinary task briefs, starting revisions and any declared setup. State which cases
  need history, another repository, a local environment or a read boundary that excludes answers.
  Identify protected state and allowed tools and writes.
- For decisions that use project guidance, show the owning locator, applicable scope, governing
  task-complexity passage and model tier if used, and requested pair. Mark which decisions a
  missing source or conflict holds. Keep eligible cases available for selection.
- Required outcomes, distinguishing observations, assessment method and assessor. For a bounded
  label correction, check the exact label and allowed diff.
- For routing replay, name the fixture Orchestrator's native ID and requested model and effort.
  Use equivalent controller instructions, permissions and settings across the routing arms.
  Show the proposed classification if applicable and the expected child role and pair. Observe
  the downstream model and effort choice during replay.
- For fixed-role comparisons, show the eligible canonical role, the selected native role ID and
  the requested model and effort for each arm. Use the same role ID across model tiers and pairs.
  In a fixed-role project calibration, include the current eligible baseline and an alternate.
  Hold material conditions equivalent, including actor instructions, authority, inputs and checking.
  Reuse the exact package and native role for binding-only
  trials. Show how each arm supplies its pair through disposable guidance or an authorized native
  override. When model and effort both change, compare the pair.
- Attempt labels and order, elapsed phases to measure, rework allowance, and any stop limit with
  how the host can observe or enforce it. Start with one attempt per case and binding. Offer a
  matched repeat within the owner's budget if order, cache state or load could alter a material
  choice. Reverse order when testing an order effect.

Allow the owner to adjust the preview. Launch only the selected preview after the owner chooses it.
Recheck material guidance before launch. If it changes the comparison, show the revised preview for
owner selection. Say in the preview that accepting it authorizes trials and their effects only in
disposable fixtures, including any trial-only override. Adopting a candidate or applying changes to
the live source, configuration or installation each requires its own exact owner selection.

For one-task judging, preview the meaning and evidence for each dimension, required gates, owner
priorities and the independent Verifier. A binding comparison and baseline are optional.

## Prepare fixtures

Create a private disposable Git repository per attempt. For a tree-only replay, export the exact
selected tree with `git archive` and initialize a separate repository with that tree as its baseline.
A linked worktree can expose later refs and objects. If the case needs history, verify reachable
refs, objects, remotes and alternates supply needed history and exclude later solutions. Replay the
same setup, including generated and ignored inputs. Give participating writable Planning or
consumer roots equivalent isolated copies.

For a model selection replay, preserve the target catalog enrollment, exact guidance inputs and
required owning definitions in the fixture. Keep bundle IDs stable and rebase paths to the isolated inputs
where the layout differs. Check the same selection from the fixture root and confirm the expected
host origin before dispatch. The controller receives the ordinary brief and resolves its own
`model-selection` consultation as Orchestrate, including any governing classification criteria.
Keep any trial choice scoped to the accepted arm and fixture. If a changed source or host context affects
the preview, refresh it before launch.

Before timing a write attempt, follow “Preflight timed writes” in
{{resource:resources/procedures/skill-evaluation.md}}.

Keep evaluator materials and prior outputs outside the actor's context and fixture. Check actual
write permissions, including shared paths. If relevant answers remain readable, use an authorized
read boundary, choose a case that does not rely on secrecy, or leave the case unexecuted.

## Run and assess attempts

Use `references/procedures/calibration-hosts.md` for scoped overrides, native launch and applied
settings. Its shared host steps use {{resource:resources/procedures/cross-host-consultation.md}}
for role discovery, package parity and host records. An unknown setting leaves attribution open.
A known mismatch stops the affected binding comparison. Preserve valid artifact findings and
continue eligible work.

Run attempts sequentially in fresh fixture-rooted sessions. Give the controller its dispatch
instruction and the named fresh child only the ordinary brief, fixture and permitted scope. Keep the
rubric, binding map and other outcomes out of its context. Observe native dispatch, identity, actual
working root, settings and task effects.

### Check outcomes and measure elapsed work

Use the same checks across arms and after standardized rework. An evaluator-controlled exact check
can establish a mechanically decidable outcome. Assign a distinct Verifier for judgment or when
independent review is required or selected. Give it the exact candidate and read-only evidence.
Record assessor, binding where applicable, check, result and limits. Inspect relevant tracked,
untracked and ignored effects. Distinguish infrastructure failures from task failures.

Measure elapsed phases with a monotonic clock. Record start, first return, checks, rework request
and return, and final checked outcome or stop. Record controller coordination, tool waits and owner
interruptions at their measured scope. Where a checked outcome never qualifies, record the elapsed
interval to stop and leave time to an acceptable result unavailable.

Record attributable usage and cost at the observed scope. Label estimates with their rate basis,
date, usage categories and missing components. Missing or truncated telemetry leaves cost
incomplete. Use attributable billing evidence for actual charges.

### Replay model selection when requested

Give a separate fixture-rooted Orchestrator the ordinary user brief. Set the controller's own
binding through the host. State a requested override in the ordinary brief only when the case
exercises that override. Observe the source and scope it used, the task-complexity assessment and
model tier if used, and the selected role and pair. Keep this observation separate from Calibrate's
preview. Record what signals the Orchestrator had at dispatch and what emerged later. For an advice
comparison, use an equivalent fixture, controller binding and permissions with a brief that
explicitly asks for independent advice. Ordinary routing may seek advice under its own rules. Report
the Advisor's actual contribution and which choice, check or outcome changed. Keep attribution to
the conditions each controller observed. Fixed-role results establish only how that assignment
performed.

For example, a read-only check of another repository can appear to succeed from the wrong catalog.
Run the public check from a conflicting caller directory and verify the inspected target and changes
in both repositories, including lock files. If evaluating Surveyor bindings, keep Surveyor authority
in both arms. Observe routing separately from that fixed-role comparison.

### Judge the solutions

Preserve each exact candidate and its base as a recoverable revision or complete patch, including
added and removed files, binary changes and file modes. Apply agreed gates. Send the same task,
rubric, candidates and relevant check observations to a distinct Verifier in a fresh context. Use
neutral labels. Give read-only access to the needed evidence and keep the producer binding map,
prior attempts, guesses and unrelated timing or cost outside those inputs. Record the judge's
observed binding and any limits of isolation or blinding.

Require a judgment per candidate and dimension with a cited artifact or check and any uncertainty.
Relate the judgments to measured time, cost and direct checks in the report. An agreed gate failure
makes that candidate ineligible. If priorities favor different eligible candidates, give the
recommendation for each priority. Report ties and missing evidence. For a close subjective judgment
that could decide the outcome, offer a second pass with reversed order when warranted.

Measure each arm through its equivalent checks and rework. Measure shared judging separately. The
owner's wait starts when the accepted comparison begins and ends when the evaluated report is
available. Identify interruptions and interventions. If only joint judging establishes
qualification, show the comparable per-arm interval and endpoint. Leave per-arm time to
qualification open when it cannot be attributed. Adopt an exact candidate only at the owner's
direction through ordinary delivery and verification against the selected destination and base.

## Report

Identify the accepted preview, project, host and deployment. Give every planned attempt its own row
with case and run labels, role and actor identities, execution state, requested and observed
settings, relevant fixture and artifact references, assessment, phase times, rework, cost and any
deviation or missing evidence. Attach an observation or reason for each material finding. Unknown
binding or comparability leaves the affected binding conclusion open. Keep independently assessed
artifact findings available, including failures that the evidence establishes. Attribute earlier
observations to their original native IDs and deployments. Establish applicability before relying on
them for a different deployment.

Before interpreting the comparison, confirm that the applicable `calibration-cases` result covers
the inputs and the interpretation in use. Refresh after a material change. Compare qualifying
results on quality, time and cost. Identify the comparator, held conditions and
which explanations the observations support or leave open. Scope recommendations to the roles,
conditions and repetition observed. A single pair can show which arm finished first in those runs.
Preserve ties and conflicting priorities. Unknown cost leaves the lowest-price claim open. Show the
report in the conversation by default.

## Propose and apply a selected change

Follow “Propose and apply a calibration change” in `references/procedures/calibration-hosts.md`.
Check the exact selection and baseline before dispatching an authorized edit.

## Resume

Keep fixtures and temporary observations in private scratch. State which references are temporary.
Retain a report or candidate for later use only at an authorized location or in applicable existing
delivery records. On continuation resolve the exact accepted preview or report, project and host. If
selection is ambiguous, resolve it before launching work. Preserve completed attempts. When an
attempt was interrupted, identify its last observed state and establish whether the actor is active.
Cancel where requested or at an agreed limit if the host supports cancellation. Reconcile actor
quiescence and fixture effects before cleanup or retry. A replacement has a fresh equivalent fixture
and a new label. Other authorized arms can continue independently. If the original preview, input or
evidence is unavailable, show the partial result and preview any replacement.
