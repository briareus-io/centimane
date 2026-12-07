---
type: Criterion
title: Each ingestion area has a readable disposition that governs skipping
description: >-
  A later session skips an area only when its closed or deferred disposition and reason
  are readable; the working record lives in Planning and is retired at close.
refinement: Sketched
capability: /capabilities/knowledge/bring-existing-product-into-knowledge
status: draft
---
# Dispositions and skipping

A reader of the working record can tell, for every row, whether it is queued, partial, needs a
decision, ingested, consolidated, evidence only, historical only or deferred, and for the closed and
deferred dispositions, why. The closed dispositions are ingested, consolidated, evidence only and
historical only. These row dispositions are distinct from the area triage dispositions in the plan.
Authors return them in their handoff and the Orchestrator records them in the Planning working
artifact. A later session skips only rows whose closed or deferred disposition and reason it can
read there. An owner-accepted deferral counts toward a checkpoint; an unaccepted deferral stays open
against it. The record is kept in Planning by default and retired when ingestion closes.

Passing example: an area is consolidated into a named Product concept that already states its
claims, so a later session skips it. An area marked partial lists what remains, so the next session
continues from it. A deferred area states why and is not required work until something pulls it.

Failing examples, each rejected:

- A session skips an area whose disposition is queued, partial or needs a decision.
- An area is marked ingested with no Product concept that carries its claims.
- A row is deferred with no reason, or a deferral the owner has not accepted is counted as resolved.
- A closed disposition has no reason, so a later session cannot tell why it was skipped.
- After the project retires migration provenance, it keeps a replacement ledger of retired source
  paths, or the retired record remains as a history archive. A working record kept during ingestion
  is allowed and is not what this rejects.
