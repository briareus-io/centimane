---
type: Capability
title: Audit selected knowledge for semantic consistency
description: >-
  Expose contradictions, justified differences and unknowns within an explicitly
  requested scope.
refinement: Sketched
intents:
- /intent/coherent-knowledge
consumers:
- /intent/consumers/owner
- /intent/consumers/harness-agents
status: stable
verified:
- by: human:owner
  at: 2026-11-21T11:39:08Z
---
# Audit selected knowledge for semantic consistency

The owner or an agent can request a comparison of selected claims within or across Product, Planning
and the skills agents use, even when no source has recently changed. The report identifies what was
examined and cites the claims behind each finding.

Where claims conflict, the report explains how they give different answers for the same case. Where
a difference is justified, the report identifies the circumstances that make each claim applicable.
Where the sources do not settle whether claims conflict, the report states the missing fact or open
question. Conclusions apply only to the scope actually examined.

The audit is read-only. For a finding that calls for a correction, the report identifies the person
or role authorized to make it. The report establishes what the examined sources say. It does not
itself verify implementation, show that a skill works in use, or grant approval. An audit counts as
an independent assessment only when it meets [independent
assessments](../coordination/independent-assessments.md).
