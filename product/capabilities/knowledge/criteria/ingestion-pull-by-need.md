---
type: Criterion
title: Dependent work pulls only the ingestion it needs
description: >-
  Dependent work names the areas it pulls and waits on them; unrelated ingestion does not
  block it unless the owner decides so.
refinement: Sketched
capability: /capabilities/knowledge/bring-existing-product-into-knowledge
status: draft
---
# Pull by need

Dependent work, whether a first build or ongoing development, lists the areas it requires. Within
one Planning bundle, the dependent Increment includes the covering ingestion WorkItems as members,
or its WorkItems depend on them through `depends_on`. Across Planning bundles, the receiving team
checks a handoff that identifies the prerequisite and its recoverable outcome before proceeding.
Unrelated ingestion leaves the work eligible unless the owner decides it should wait. Write a
commitment found at any layer at its supported standing or surface it for an owner decision. The
owner can see which work is waiting on which ingestion.

Passing example: a feature increment names the three areas it needs in one service, ingests them,
and builds. The other service's areas keep their triage disposition, and the owner can see which are
deferred.

Failing examples, each rejected:

- A first build cannot start because the queue of low-priority areas is not closed, though the
  owner never required that.
- Work depends on behavior with no area ingested for it, so the builder reads the source directly
  and Product never learns it.
- A commitment found at some layer is deferred, and is neither written now nor surfaced for an
  owner decision.
- The needed areas are missing, the same-plan prerequisite is absent, or the receiving team
  proceeds without checking the cross-plan handoff.
- The owner cannot tell which work is waiting on ingestion.
