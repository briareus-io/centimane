---
type: Intent
title: Centimane purpose and scope
description: >-
  Centimane purpose, intended products, consumers, supported host scope and four outcome
  areas.
refinement: Sketched
status: stable
---
# Centimane purpose and scope

## Purpose

The aim is to help agents develop software quickly and safely, with parallel work when useful, while
keeping product meaning coherent and leaving consequential decisions under human control. Agents can
confuse concepts, drift from design, leak implementation details into higher-level knowledge and
require micromanagement. Centimane addresses those problems with usable product knowledge and
proportionate development work.

Centimane supports software development across different product domains, including its own
development.

## Consumers

The [human owner](consumers/owner.md) directs product intent and makes consequential decisions.
Specialized [Centimane agents](consumers/harness-agents.md) use shared product knowledge and scoped
procedures to develop the target software.

## Outcome areas

| Child intent | Purpose |
| --- | --- |
| [Coherent knowledge](coherent-knowledge.md) | Keep definitions usable, current and consistent without duplicating history |
| [Proportional delivery](proportional-delivery.md) | Refine and coordinate enough to deliver safely, including useful parallel work |
| [Human direction](human-direction.md) | Help the owner make informed decisions while agents carry routine work forward independently |
| [Continuous improvement](continuous-improvement.md) | Use development experience to decide which Centimane practices to keep or change |

Each child owns its detailed goals, consumers and non-goals. A child intent is a distinct purpose;
architectural mechanisms and shared decision priorities have their own typed definitions.

[A lighter development harness](lighter-harness.md) describes the goal of keeping Centimane easy
to understand, maintain and extend as it evolves.

## Scope and external constraints

Centimane roles and skills are intended to run in Codex and Claude Code. Product development uses
the requested implementation scope and resolves material definition conflicts before dependent work.
The child intents bound coordination, owner involvement, retained history and improvement work.

## Decision priorities

The reusable Intent principles are
[refine what’s needed next](principles/refine-whats-needed-next.md),
[give each shared rule one definition](principles/give-each-shared-rule-one-definition.md),
[clear names](principles/clear-names.md), and
[prefer the simplest approach that meets the need](principles/simplest-sufficient-approach.md).
These priorities remain meaningful across architectures.
