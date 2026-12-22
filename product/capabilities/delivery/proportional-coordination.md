---
type: Capability
title: Coordinate software delivery proportionately
description: >-
  Carry a change from request to a checked result, adjusting coordination and
  verification to its effects.
refinement: Sketched
intents:
- /intent/proportional-delivery
- /intent/lighter-harness
consumers:
- /intent/consumers/owner
- /intent/consumers/harness-agents
status: stable
---
# Coordinate software delivery proportionately

The owner and agents can carry a change from request to a checked result with effort that matches
its risk and coordination needs.

Agents judge a change by what depends on it and which guarantees it could affect. When they can make
and check the change directly within their authority, they proceed without asking the owner to
choose a workflow. A guarantee is shared when people or agents rely on it for work outside the
change. When work depends on a decision about a shared guarantee, that decision is settled within
accountable authority before the work proceeds. If wider effects emerge during delivery, agents
adjust coordination and verification before dependent work continues.

For a Centimane change, the owner and agents can identify the affected parts and the guarantees
people or agents rely on. Whoever decides whether to adopt or keep an extension, including a
project-specific skill or knowledge bundle, can weigh the work it saves or enables against the
effort of maintaining it.

Agents report the change’s actual effect, the checks performed and the remaining uncertainties.

## Delegation and model selection

Keep work in the main session when its fixed role, assignment, host capabilities and available
checks suffice. Delegate a bounded assignment when it requires a different eligible role or an
independent judgment, or when another eligible actor can contribute expertise or capacity that
justifies the handoff. The main session can still carry the work within its own scope.

Run assignments concurrently when their prerequisites are satisfied, their scopes and resources
permit concurrent work, and the benefit justifies the handoff and integration effort. For subagent
dispatch, use the launching session's permitted host capability and available capacity.
Independently arranged sessions have their own execution limits. Apply any shared resource and
coordination constraints across them. Sequence assignments when one needs another's result or the
costs or limits of concurrent work make sequencing more suitable. An
[independent review](../coordination/variants/independent-review.md) can be a single assignment
after production. Its independence depends on who produced and who assessed the candidate.

Choose the delivery route based on the coordination the work needs. Select an eligible role and
actor for each delegated assignment. Before the child starts, select the model and effort the
target project has authorized. Projects can choose one pair for the host or use a complexity
assessment to select a model tier and host pair. A project can adopt shared defaults and use any
exception the team permits for that assignment.
[Model selection acceptance](criteria/complexity-aware-model-selection.md)

A planned or managed result can use sequential work, and parallel Increments can use separately
arranged sessions. When an eligible role, required binding, independent reviewer or other
prerequisite is unavailable, report what depends on it and continue eligible work. Use an available,
authorized route if it satisfies the same requirements. Scoped handoffs and actual reports make
clear who did the work and who performed the checks that support the result.

Each WorkItem fits one fresh executing session at the intended model and effort, including its
local check. A small, fully known group of source areas or related changes can fit when its total
scope and checks are bounded and applicable project sizing requirements allow it. The plan
details upcoming work when contributors need it and enough is known to define the assignments. A
coordinating session can oversee several WorkItems in sequence or across independently arranged
sessions. Its rollover prompts a reassessment of remaining work and execution capacity. When an
executing assignment turns out larger than its session can finish and check, or the direction
changes, the Planner or owner splits, converts or supersedes it in place while its dependents
keep waiting on the outcome they need.
[Session-sized replanning acceptance](criteria/session-sized-replanning.md)
