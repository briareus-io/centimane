---
type: GuidanceRule
title: Select models and reasoning effort for Centimane development
decisions:
- model-selection
skills:
- orchestrate
- calibrate
owner: Centimane maintainers
applies_when: >-
  A managed Codex or Claude Code assignment targets the Centimane checkout,
  including a calibration routing preview.
effect: obligation
rule_refs:
- locator: okf://guidance.project/task-complexity
description: Model tiers and host-specific model and effort choices, with an Advisor exception.
---
# Select models and reasoning effort for Centimane development

## Model and effort

Choose the fixed role by responsibility and write scope. Use the assessment from
[task complexity](task-complexity.md) to select the default model tier for the assignment.
Use the same rules for calibration previews.

| Assessed complexity | Model tier | Codex model / effort | Claude Code model / effort |
| --- | --- | --- | --- |
| Low | Fast | `gpt-6.1-terra` / medium | `claude-sonnet-5-5` / low |
| Medium | Balanced | `gpt-6.2-sol` / medium | `claude-sonnet-5-5` / medium |
| High | Deep | `gpt-6.2-sol` / high | `claude-opus-5-5` / high |

## Dispatch rules

- Use Deep for independent verification and for critical recovery or authority work.
- For Advisor, use `gpt-6.2-astra` at medium effort on Codex and `fable` at medium effort on
  Claude Code.
- Apply an explicit model and effort override from the owner or an authorized human delegate within
  the named assignment. If the required role or pair is unavailable, report it before dispatch.
