---
type: Intent
title: Proportional software delivery
description: Develop software quickly and safely with refinement and coordination sized to the work.
refinement: Sketched
parent: /intent/harness
status: stable
---
# Proportional software delivery

## Purpose

Enable fast, safe software delivery, including parallel contributions where they help. Refine the
next implementation slice early enough to reduce integration rework and repeated discovery. Settle
the shared decisions and retain the code context contributors need so agents at the intended model
and effort can carry out bounded work from a fresh session. Later work may remain sketched.

## Consumers and goals

[Centimane agents](consumers/harness-agents.md) and the [owner](consumers/owner.md) need planning,
coordination and verification effort sized to actual coordination needs and correction risk.
Agents assess what work a request needs by looking at its expected effects, including what depends
on the change and which guarantees it could affect. When they can make and check a change directly
within their authority, they proceed without asking the owner to choose a workflow. If the work
reveals wider effects, they adjust the coordination and verification before dependent work proceeds.
Parallel delivery relies on sufficient shared definitions before dependent work.

Apply [the simplest approach that meets the need](principles/simplest-sufficient-approach.md) to
coordination. Add a process step when it changes a decision, coordinates work that depends on it,
or protects a required outcome.

## Non-goals

Do not require full upfront design or mandatory planning ceremonies for every change. Centimane
coordinates product and harness execution, evidence, product-linked backlog and defects; it is not
personnel or financial administration, unrelated task tracking, or mandatory external-tracker
synchronization. Optional scheduling and diagnostic metadata and execution limits remain allowed.

[Refine what’s needed next](principles/refine-whats-needed-next.md) guides when to refine or revisit a definition that affects the next change. Specific workflow gates belong to their owning
Product definitions and the applicable skill procedure.
