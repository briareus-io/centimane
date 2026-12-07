---
type: Criterion
title: Session findings lead to trials through the agreed task outcome
description: >-
  A user can trace a session finding through actual, repeated guidance trials to
  acceptance or a documented incomplete stop.
refinement: Sketched
manual: true
configurations:
- Codex
- Claude Code
capability: /capabilities/improvement/guidance-evaluation
status: draft
sources:
- resource: okf://product.main/capabilities/improvement/criteria/design-first-guidance-comparison.md
  id: regression-case
---
# Session findings lead to trials through the agreed task outcome

A user selects a session where they asked to work through design before implementing the agreed
result. The agent narrowed the work to a guidance-only experiment. The user had to restate the
eventual implementation goal. The analysis reconstructs the intended result, the proposed endpoint,
and what was actually completed in the observed session. It points to the native turns that support
the account, including the narrowing decision and the later correction, and identifies any
unavailable evidence. It considers a lost eventual goal and a misread boundary on when to act as
possible explanations, states how a trial could distinguish them, and carries a prioritized
intervention into evaluation when the evidence supports it.

The evaluation records actual baseline and candidate attempts on the original design-first sequence
and assesses them against the same task requirements. A successful attempt advances the design,
retains the eventual implementation goal while design proceeds, and carries the task through
implementation and its completion checks after the user authorizes that phase in the trial. A
response that ends with a proposal misses the required task outcome. When a trial exposes a gap and
another trial is eligible, the record shows how the finding informed a revision, what was rerun, and
the result. A fresh genuinely exploratory case advances the exploration and makes no commitment to
build. The report retains the baseline, comparative results and source references, so the user can
verify whether the accepted candidate satisfied both cases.

If the workflow reaches a stopping limit or lacks a required prerequisite before demonstrating
acceptance, the result shows which actual trials ran, what remains unproved, and why work stopped. A
planned trial, an unexecuted rerun, or a replay limited to the original case leaves acceptance
incomplete.

## A walkthrough case leaves the Product scope intact

The user agrees to use the design-first exchange as the walkthrough case. The assistant later
delivers a session locator and a single comparison assessed by manual judgment, then reports that it
delivered a working implementation. The user repeats that they asked for structured session analysis
and repeated evaluation through task completion.

The analysis traces both the agreement about the example and the original Product requirements to
their source turns. It identifies the decision to treat the selected example as the scope of
delivery and the resulting change to what was delivered. It checks the working-implementation claim
against the original acceptance criteria and the observable behavior. It records what the locator
and comparison establish, where the structured analysis is missing, and which evaluation steps
remain unobserved.

The locator and a manually judged comparison can supply evidence for individual checks. The
completion claim fails when that evidence leaves the structured analysis, eligible revision and
rerun, or fresh case unproved. The workflow continues the missing work within its authority and
limits, or reports the specific incomplete outcomes and reason it stopped.
