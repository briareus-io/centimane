---
type: Capability
title: Find intent corrections in selected development sessions
description: >-
  Reconstruct outcomes and decisions from selected sessions, test explanations and
  prioritize improvements worth evaluating.
refinement: Sketched
intents:
- /intent/continuous-improvement
status: draft
---
# Find intent corrections in selected development sessions

Session mining begins when the user explicitly requests a search or review of recorded development
sessions and identifies the sessions or scope they want examined. A direct instruction in the
conversation is sufficient. The user can specify places where they had to clarify, correct or repeat
intent, or another pattern such as a skill that failed to activate when expected or an instruction
the agent followed although evidence then available contradicted its premise. The analysis
identifies the sessions examined and where missing inputs limit coverage.

A request for ordinary development, a checkpoint, an evaluation or a lesson leaves session mining
off unless the user also requests it. The workflow can analyze conversation content, excerpts or
other evidence already supplied for the task without discovering, listing, opening or searching
session logs to supplement it.

For each material finding, the analysis reconstructs the user's intended outcome and the outcome
actually reached. It traces the request, subsequent steering, agent decisions that narrowed or
changed scope, the effects of those decisions, and any correction or recovery. The user can inspect
the original source through native session and turn references. The analysis distinguishes what the
source establishes from inferences, including what the agent could have known when it acted.

For a finding worth investigating, the analysis considers plausible competing explanations and
identifies evidence or a test that can distinguish them. It prioritizes a specific intervention to
evaluate, explains when the observed exchange warrants treating it as a one-off, or records that
the evidence is insufficient and what would resolve the gap. The user can inspect or correct the
account and its disposition. A prioritized intervention can carry its findings and proposed tests
into [guidance evaluation](guidance-evaluation.md).

Review stays within the user's selection and access. Full transcripts stay outside the knowledge
base. Retained lessons preserve the findings and source references needed for inspection and
follow-up. Codex is the first delivery target. Completion requires observations for both Codex and
Claude Code, each scoped to its tested configuration.
