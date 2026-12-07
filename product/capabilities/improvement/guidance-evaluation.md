---
type: Capability
title: Compare current and proposed development guidance
description: >-
  Run and refine guidance trials until agreed task outcomes are demonstrated or a
  stopping condition is reached.
refinement: Sketched
parent: /capabilities/improvement/skill-evaluation
intents:
- /intent/continuous-improvement
status: draft
---
# Compare current and proposed development guidance

A user can start with a task alone, with a prompt or skill, or with a prioritized intervention
from [session analysis](session-mining.md). They can specify the behavior to improve, how to select
scenarios, what an acceptable task outcome looks like, and the limits on the evaluation.

The workflow owns the comparison through its stopping point. It executes and assesses actual
baseline and candidate attempts under comparable conditions. For a comparison aimed at the effect of
guidance, it keeps the host, role, model and reasoning effort consistent where those settings can be
established. It checks the evaluated task through the agreed outcome. If an attempt misses that
outcome or leaves an important question open, the workflow uses the result to revise the candidate
or the test and runs the next eligible trial within scope and limits. It assesses a fresh relevant
case before concluding that the change meets acceptance.

The user can inspect the exact baseline and candidates, the assignments, what each trial changed,
its observable configuration and outcomes, and who produced and assessed the results. The record
retains the baseline and the evidence needed to explain subsequent decisions. It distinguishes
direct measures, such as intervention, rework and elapsed time or cost where available, from
judgments about response quality. It identifies native source references, relevant host and model
differences, unknowns and limits on reproducibility. Full transcripts stay outside the knowledge
base.

The workflow stops when the evaluated task outcomes and acceptance criteria are demonstrated, or
when an agreed limit, missing prerequisite or required human decision prevents further progress. If
acceptance remains open, the result reports the workflow as incomplete, with the attempted trials,
current evidence, specific stopping reason and what remains. A recommendation names the actual
proposed change and the cases the evidence covers. The user decides whether to adopt it.

Codex is the first delivery target. Completion requires observations for both Codex and Claude
Code, each scoped to its tested configuration. The [model calibration capability](model-calibration.md)
governs comparisons that vary model and effort. The [skill evaluation criterion](criteria/observed-evaluation.md)
governs attribution and distinguishes inspection, prediction and observed outcomes.
