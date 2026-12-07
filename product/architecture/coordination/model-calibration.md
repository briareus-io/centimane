---
type: Contract
title: Controlled model and task comparison
description: >-
  Keep trials and one-task solution assessments comparable and tie applications to
  observed evidence.
refinement: Sketched
depends_on:
- /architecture/coordination/evidence
- /architecture/coordination/role-authority
- /architecture/assets/inspection
status: draft
sources:
- resource: okf://product.main/capabilities/improvement/model-calibration.md
  id: calibration-capability
- resource: okf://product.main/capabilities/improvement/compare-task-solutions.md
  id: task-comparison-capability
---

# Controlled model and task comparison

Owners explicitly request project calibration or a comparison of solutions for one selected task.
The coordinator proposes or receives cases, records the selected comparisons and arranges producer
and assessment assignments, and reports findings. Each actor retains its
[fixed role](../invariants/fixed-role-instances.md). The agreement applies to Centimane development and
consumer projects, and to either Centimane host where the necessary operations and evidence are
available. Identify the selected repository or package origin and the effective role definitions.
Scope the comparison and its evidence to that deployment. [Calibration behavior](../../capabilities/improvement/model-calibration.md)

## Preview and execution

The owner can inspect and adjust a trial plan before launch. It identifies the project and host,
case inputs and starting state, why a case represents the relevant work, required outcomes and
permitted rework, and the bindings and number of attempts to be tried. For calibration, include the
applicable current project binding as a baseline. Separate the work under assessment from shared
project state. A trial assignment uses only information and authority that would normally be
available at the same point in the work. Expected answers, history from other attempts and
evaluator-only material stay with the evaluator. When a conclusion depends on excluding accessible
files or prior solutions, establish that input boundary for the affected trial or leave the
conclusion open.

A fixed-role comparison uses the selected eligible canonical role in every arm and preserves the
role's ordinary authority. The current configuration and an owner-authorized candidate binding may
use different disposable environments with otherwise comparable conditions.
Binding-only trials use the same packaged role in every arm. The
dispatcher uses the trial-scoped guidance or a supported native override for the selected pair.
When a comparison varies role instructions or skills, select the corresponding packages and
hold the other material conditions equivalent.
[Guidance-selected bindings](../options/model-selection/guidance-selected-bindings.md)

An alternate model or effort must be supported on the selected host. Use the
[override rules](../dimensions/model-selection.md) and confine any override to the chosen
trial. Record the request and the observed host binding. Preserve a pair-wise comparison's
other material conditions, including role instructions, tools, permissions and the checking
method. Compare different trade-offs using a separate group when one group cannot isolate the
decision of interest. Record material deviations and which findings they affect.

A binding experiment assigns the role and binding under controlled conditions. A routing experiment
starts with ordinary user input and records the model and effort selected under the project's
guidance. It captures which signals were available at dispatch or became available later. If the
owner requests an advice comparison, use an equivalent routing case and vary whether the owner
explicitly asks for advice. A fixed-role outcome can inform which work a binding can handle. A claim
about the harness's routing must identify what decision was observed and under which conditions it
was made.

## Evidence and recommendations

Use the [evidence agreement](evidence.md). A result records per-case outcome, actual contributors,
binding observations and assessment coverage; how far each attempt proceeded; elapsed intervals;
and available cost observations or estimates with provenance. Use the same quality requirements
across arms. Retain deviations, partial results and infrastructure failures. A result remains
inconclusive for a binding when its identity, comparability or required quality cannot be
established. A run that reaches a substantive failure can support a finding about that failure.
A failed or unknown attempt cannot qualify as a successful result. If an interrupted attempt's
effect is unknown, reconcile its execution and fixture state before retrying or reusing the
fixture.

Compare acceptable results on quality, time and cost and show trade-offs within the tested scope.
Keep observations and owner hypotheses attributable. Evidence for binding suitability and evidence
for task complexity criteria or model selection guidance support different conclusions. Scope each
recommendation to the roles, cases, conditions and repetition observed. An assessment of the
artifact can remain valid when an unobservable binding leaves model attribution inconclusive.

## Selective application

Applying an owner-selected model selection result changes the project policy
and checks a fresh managed dispatch against the same package. Applying a package source change
uses the owning maintainer's build and delivery path.
[Marketplace composition](../assets/composition.md#marketplace-build-and-delivery)

The report gives each actionable recommendation a selector and shows its exact proposed
source change, baseline, affected roles or guidance, and affected host outputs. Identify which of
those effects are supported by the comparison and which extend beyond its evidence. A change
to a shared model selection rule can affect assignments outside the comparison. An application
identifies the project-owned source and deployed destination it is authorized to change. A shared
package remains a comparison input. An owner choice
authorizes only that proposal and its disclosed effects. If a proposed change depends on another,
the owner sees that dependency before choosing. Preserve unselected proposals. Use ordinary
assignment and write authority for the selected change and the
[selected host output agreement](../assets/inspection.md#selected-output-comparison) for generated
files. Detect drift before writing and return a fresh preview when the proposal no longer applies
as shown. Record the effects of interrupted writes before resuming. Report source application,
generated output comparison and observed host activation as distinct outcomes. Rendering and
installed bytes establish only their own effects.

## Compare solutions for one selected task

A one-task comparison produces separate candidate solutions and assesses them on the dimensions
agreed with the owner. A complexity assessment and current binding are optional for this request.
Identify which dimensions are required quality gates, which admit qualitative trade-offs and which
priorities the owner supplied. Keep the implementation brief and private assessment inputs within
the boundaries of the ordinary assignment.

A distinct, eligible LLM judge applies the same rubric to the identified candidates. Record the
judge's binding and its evidence, the selected criteria and per-dimension findings, including the
artifacts or observations supporting them. Keep judged interpretation attributable and distinguish
it from direct measurements and reproducible checks. Preserve ties, incompatible trade-offs, missing
evidence and reviewer limitations. A recommendation can identify a suitable model and effort for
this task or expose which choice depends on the owner's priorities.

The report identifies and preserves each candidate separately from the recommendation. A
preference for a candidate or binding grants no project write authority. When the owner
requests adoption of a candidate, use the ordinary delivery and verification rules for that
exact solution. When the owner requests a configuration change, use the selective application
agreement. [Compare solutions for one task](../../capabilities/improvement/compare-task-solutions.md)
