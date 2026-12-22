---
type: Criterion
title: Ingested claims keep the standing and strength the sources support
description: >-
  Documents, code, tests and releases establish different facts, inferred layers are
  hypotheses, and commitments keep their modal force.
refinement: Sketched
capability: /capabilities/knowledge/bring-existing-product-into-knowledge
status: draft
---
# Standing and strength

Each ingested claim is stated at the standing its source supports: documentation as stated or
proposed, code as implemented structure or mechanism, a test as exercised, a release as delivered.
Architecture, behavior or intent inferred upward from lower-layer evidence is marked as a hypothesis
for the owner of the receiving layer. A commitment keeps its modal force and its constants, and a
design that violates it does not satisfy the written wording. A commitment is never deferred: it is
written now at its supported standing or surfaced now for an owner decision. Code-derived
architecture and technical design are `status: draft` with `implementation` no higher than the
evidence supports, and state that they are observed implementation proposed as the target until the
Architect and owner accept them. For the general rules see
[knowledge meaning and status](meaning-and-status.md).

Passing example: a specification proposes scheduled exports of sets of reports while the code
implements only on-demand export of a single report. Product records the observed implementation and
the proposed capability at their supported standing. A source requires every export download link to
expire within 24 hours. Product states that as a requirement, and a link still valid after 24 hours
would fail it.

Failing examples, each rejected:

- A description says the earlier product shipped scheduled exports because a brief described them.
- Code is presented as tested or released without a test or release record.
- Intent is written as agreed fact because the code behaves that way, without owner agreement.
- Architecture inferred from code is presented as the accepted target before the Architect and owner
  accept it.
- A commitment appears as a preference, or its constant is dropped, so a design with download
  links valid for more than 24 hours would still satisfy it.
- The strength is raised above what the source or owner supports and presented as agreed.
