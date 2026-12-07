---
type: Criterion
title: Session findings trace an intent correction to source turns
description: >-
  The user can inspect the evidence for a candidate intent correction and resolve how to
  treat the finding.
refinement: Sketched
manual: true
configurations:
- Codex
- Claude Code
capability: /capabilities/improvement/session-mining
status: draft
---
# Session findings trace an intent correction to source turns

The user directly asks the assistant to mine a selected recorded session for intent corrections.
That instruction suffices to inspect the selected session within available access. The session
includes a request to discuss design first and later implement the agreed result. The agent
recommends a guidance-only experiment, and the user repeats that implementation is the eventual
goal. The finding points to the original request, the agent's response and the user's correction, so
the user can inspect the sequence. It identifies loss of the eventual goal as a possible explanation
and leaves the cause open. The user can accept or correct the account or mark it as a one-off.

An account fails if it omits the original request, presents an inferred cause as observed, or
reports a finding from an unselected session. If a relevant turn is unavailable, the finding
identifies the missing evidence and the claim it limits. The user can tell what evidence remains
available to inspect the result or run the analysis again.
