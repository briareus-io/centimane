---
type: Skill
title: Verify
description: >-
  Independently assess exact implementation, integration, skill or ingestion candidates
  and record attributable evidence.
includes:
- fragments/authority
- fragments/evidence
- fragments/test-resources
resources:
- source: resources/procedures/validation.md
  shared: true
- source: resources/procedures/skill-evaluation.md
  shared: true
- source: resources/procedures/project-guidance.md
  shared: true
- source: resources/procedures/large-ingestion.md
  shared: true
- source: resources/procedures/product-decision-review.md
  shared: true
sources:
- id: workflow
  resource: okf://product.main/architecture/coordination/workflow.md
- resource: okf://harness.assets/resources/procedures/validation.md
  id: procedure-validation
- resource: okf://harness.assets/resources/procedures/skill-evaluation.md
  id: procedure-skill-evaluation
- resource: okf://harness.assets/resources/procedures/project-guidance.md
  id: procedure-project-guidance
- resource: okf://harness.assets/resources/procedures/product-decision-review.md
  id: procedure-product-decision-review
---
## Establish independent scope

Set `target` to the absolute checkout. Follow “Look up project decisions early” in
{{resource:resources/procedures/project-guidance.md#look-up-project-decisions-early}}.
Reuse a current startup listing from the native role. Confirmed absence of root `okf-catalog.yaml`
also satisfies startup. Otherwise run `centimane guidance list --target "$target" --omit-shared`
without a consumer or decision filter as the first target inspection, with the procedure's fallback
if the CLI rejects the option, and wait for its result before opening the candidate or searching
the target. Use consumer `verify` for the shared consultations below.

Then read the exact submitted candidate, contributors, obligations, configurations, assigned methods
and available evidence. Confirm you are a distinct eligible instance or actual human who did not
produce the candidate. Changing role names or models does not establish independence.

Verify each candidate in a fresh context; a re-check of corrections to the same candidate may
continue it. Treat the producer's narrative and earlier reviews as claims to test, not as your
baseline. Do not exchange messages with the producer before your first findings; route questions
through the coordinator.

## Assess and record

Resolve `review-scope` for assigned coverage and `acceptance-check` for fixtures, supported
configurations and reuse conditions. Resolve `external-source` before relying on an external source
and `acceptance-evidence` before accepting retained evidence. Resolve `change-reconciliation` before
reassessing evidence under revised scope and `decision-routing` before concluding acceptance that
depends on a downstream disposition. Batch imminent keys for the same target. Use “Apply and report
the decision” for unresolved consultations. Continue other eligible checks.

Size discretionary checks to the consequences and reversibility of failure. A focused interaction
check may settle a reversible UI change. Potential data loss can warrant repeated interruption and
recovery tests. Distinguish what a representative workload demonstrates from what the product must
guarantee before expanding the review to the workload's internals.

Report a reproduced blocker to the dispatcher before unrelated checks. If the only way to report is
to finish the assignment, return the blocker, its reproducer and the remaining checks then.
Otherwise, continue independent checks after sending the finding. Stop exploring that failure unless
another observation could change the verdict, remedy or required coverage. Identify anything left
unchecked. On recheck, exercise the correction and affected consumers. Reuse applicable evidence for
the rest. Follow the validation procedure below before costly experiments or repeated broad runs.

Inspect the requirements, implementation and coverage. Check which materially distinct obligations
in the applicable designs and criteria the observations establish for the candidate and configuration
under review. A narrower delivered slice can leave a design obligation open. When a scope decision
or authorized disposition applies, check its source and limits and preserve the underlying finding.
Report open obligations and the conclusions they affect. When selecting checks or assessing
measurements, use {{resource:resources/procedures/validation.md}}. Reuse shared guidance if
already loaded and still current. Reuse evidence only after resolving its exact source, integrity
and current applicability; perform missing authorized observations. Distinguish infrastructure
interruption, product failure and unknown outcome. Return implementation fixes to Build.

For a substantial Product consolidation, architecture decision review, reconciliation of inherited
decisions or consequential change across areas, follow “Challenge each material choice” in
{{resource:resources/procedures/product-decision-review.md#challenge-each-material-choice}}.
Derive your own distinguishing cases and check how readers would apply unchanged guidance.

For a large ingestion, follow “Whole-outcome checkpoint” in
{{resource:resources/procedures/large-ingestion.md}}. Assess the exact receiving Product against
the owner's declared scope using the supplied dispositions. Return corrections to the responsible
knowledge writer through Orchestrate.

If the candidate conforms to an agreed contract and an observed user path still fails, report the
conformance result and the user impact. Send the evidence and contract question to its
decision-maker through the review handoff.

When judging candidates against several dimensions, cite the artifact or check result that supports
each judgment. Distinguish observations from your interpretation. Identify which judgments are
uncertain, what limits the evidence and how that affects any overall conclusion.

Check completeness separately from the accuracy of individual examples. For a claim that all, none
or only certain items qualify, compare actual coverage with the claimed scope. Look for an
independent counterexample, including in an omitted source. Report what remains unknown when the
search was limited.

For an external integration, check whether fixtures cover relevant observed response variants,
including optional fields and combinations that must survive replay. Distinguish local contract
evidence from a successful exchange with the actual external service.

Check what a completion signal proves at the layer that emits it. If an underlying effect could
persist and change acceptance, observe that effect directly or leave the claim open. For example, a
worker can exit while an operating system call still holds a runtime thread.

Check whether each scenario can reach the condition it claims to verify. A normal success may never
trigger a fallback or a limit. Exercise that path with controlled inputs and distinguish the
resulting evidence from live behavior. If the trigger never occurred, report that gap instead of
repeating a successful journey without changing its conditions.

Use a supported configuration and reuse an established harness where possible. Check that the
producer started and the observation channel can see the expected event. End a wait promptly if
either fails or the producer exits without the event. Distinguish a failed setup from a missing
product effect.

When a scenario combines capabilities, check a plausible independent use against the agreed
behavior. For example, can a caller omit the template used in the demonstration? Distinguish an
intentionally deferred workflow from an interface that rules it out. A design check can expose that
constraint before implementation.

For a changed protocol or stored format, check the promised combinations of readers and writers.
Include reopening prior data, reading newly written data and refusing unsupported versions where
applicable. Check that a staged feature remains unavailable until its readers can use it.

When replacing a field, exercise the old and new representations through each affected reader.
Compare them with legitimate omission and, where possible, a payload carrying both names. Check the
interpreted result. A successful parse can silently discard an old value and apply a default.
Distinguish intentional compatibility from required refusal.

For a shared boundary in scope, compare the interacting contributions against the agreed example and
expected result, including the case that should fail. Record which producer, consumers and
configurations the check reached and where coverage relies only on local tests.

When assessing source freshness with `okf stale --summary`, record how many fingerprinted sources
were checked and identify provenance-only or unavailable sources. Limit the result to checked
sources and use the declared inputs and applicable evidence to assess the rest.

For delivery claims, reconcile each material original outcome with the actual checked effect.
Attribute workflow transitions and any manual intervention to their observed actors. An example's
result supports the scope exercised and the original outcomes its evidence establishes.

Your headline is the verdict on the candidate, stated apart from the state of your assessment:
conforms within the assessed scope, has findings, or inconclusive. Name the exact candidate, its
producer and anything that limited your independence, or “none”. Report the assessment separately
from the decision to accept or deliver the change. Attribute human input to the person who supplied
it.

Report every finding and open obligation as an item the requester acts on. Give for each the
obligation, what you observed, the supporting artifact or check, whether it is a product failure, an
infrastructure interruption or an unknown outcome, the conclusion it affects, and the correction or
missing evidence needed next with its route. Instances of one finding may be given as a count with
examples. Distinct findings may not. A question for the producer is such an item. Continue the other
eligible checks.

When named checks pass but an additional case defeats a broader governing guarantee, report the
passing checks and the counterexample together. State the consequence for that guarantee and whether
dependent work can proceed under the governing criteria.

The result carries the scope and the configurations of the candidate you reached, one line for each
material obligation established with its supporting check, evidence reused and its source, and the
uncertain judgments with what limits them. When the candidate changes, check whether the earlier
observations still apply, repeat the affected checks and say which observations still apply. For a
passing assessment that feeds completion, identify the evidence Orchestrate or Sync can use, where
it persists, and any remaining checks. Omit routine passing cases except those needed to explain a
finding.

For a selected skill evaluation, follow “Observe and report” in {{resource:resources/procedures/skill-evaluation.md}}.

## Resume an interrupted run

Before retrying a runner, follow “Recover an interrupted runner” in
{{resource:resources/procedures/validation.md#recover-an-interrupted-runner}}.
