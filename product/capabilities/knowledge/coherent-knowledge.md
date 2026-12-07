---
type: Capability
title: Maintain coherent current Product knowledge
description: >-
  The owner and agents can find agreed definitions, trace unexpected effects to the
  decisions behind them, and use current guidance for dependent work.
refinement: Sketched
intents:
- /intent/coherent-knowledge
consumers:
- /intent/consumers/owner
- /intent/consumers/harness-agents
status: stable
verified:
- by: human:owner
  at: 2026-11-21T11:38:38Z
---
# Maintain coherent current Product knowledge

Agents and the owner can find the agreed Product definition needed for their work and distinguish
what it requires, what has been implemented, and what the available evidence demonstrates. They can
tell whether a statement describes intent, a requirement, architecture, a technical choice, or
execution. An implementation detail or a passing structural check cannot by itself change an agreed
outcome or show that the outcome was achieved in use.

When a contradiction or repeated fixes reveal an unexpected consequence, the owner and agents can
trace it to the decision that produced it and see which intended outcomes are affected. Current
Product knowledge retains the decision, its brief rationale, and the references needed for active
work. Tracing does not depend on a separate history of earlier decisions.

When an agreed definition changes, the guidance people or agents use for an affected decision
reflects the change before they rely on it. If a material effect of the change is still unresolved,
they can tell which decision remains open and which work depends on it. A requested comparison
across a wider scope is covered by the [semantic-audit capability](semantic-audit.md).
