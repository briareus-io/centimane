---
type: Intent
title: Coherent product knowledge
description: Keep product meaning coherent and usable throughout development.
refinement: Sketched
parent: /intent/harness
status: stable
---
# Coherent product knowledge

## Purpose

Give agents a precise shared conceptual model so they can distinguish product intent, requirements,
architecture, technical choices and execution. Agents should be able to retrieve the relevant
meaning without letting implementation detail redefine higher-level commitments.

## Consumers and goals

[Centimane agents](consumers/harness-agents.md) and the [owner](consumers/owner.md) need to be able to
tell what has been agreed, what has been implemented, and what the available evidence establishes.

When a contradiction or a series of fixes reveals an unforeseen consequence of an agreed decision,
the owner and agents should be able to trace it back to that decision and see which intended
outcomes are affected. This gives the owner a basis for reconsidering the trade-off before further
work depends on it. When an agreed definition changes, the guidance that depends on it should
reflect the change before anyone relies on it for the affected decision.

For each decision, give the responsible person or agent the current governing meaning, including the
qualifications needed to apply it and any uncertainty that leaves the decision open. Keep the
material concise enough to use. As a program grows, a team should be able to use its own knowledge
and the shared knowledge its work depends on within the right decision scope.

A requested semantic audit should show which claims conflict within the selected scope, which
differences the applicable cases justify, and what the evidence leaves unresolved.

## Non-goals

Living knowledge is not a duplicate of development history. Retain concise outcomes and references
needed by active work; do not maintain a running history ledger or separate archive tree. Record the
current design and brief rationale rather than every rejected alternative.
