---
type: TechnicalDesign
title: Private OKF feedback capture and export
description: Map on-demand feedback guidance to private drafts and user-approved exports.
refinement: Sketched
realizes:
- /architecture/coordination/skill-composition
status: draft
---
# Private OKF feedback capture and export

The common authority fragment directs agents to the `okf-feedback` skill when they encounter
OKF friction or receive a request to prepare or export feedback. The renderer includes that skill
in each selected host's effective skill set. The skill uses the installed `okf:feedback` plugin skill
when available, with native `okf learn` commands as the fallback.
[Role and skill composition](../../architecture/coordination/skill-composition.md#role-dependencies-and-loading) ·
[Feedback skill](../../../package/harness-src/skills/okf-feedback.md)

## Draft preparation

For automatic capture, a writable actor checks `okf learn status` and drafts only when the user has
enabled collection. Report unavailable status. An explicit preparation request can proceed while
collection is off. Consult the native draft command's help and prepare the fictional draft in the
conversation if the command is unavailable. A read-only actor hands the fictional observation to
the coordinator.

Compose the draft from a blank fictional scenario. Include the relevant setup, inputs, minimal
steps, expected and observed outcomes, workaround and intended improvement. Say which steps or
results were actually observed. Include any known missing prerequisites that prevented reproduction.
Keep real project details, identifiers and logs out of both the initial draft and later edits.

## Export

An export starts with the user's request and destination. Review the selected draft for privacy and
usable reproduction details before preview, even when it was created earlier. Replay supplied
synthetic steps when feasible and report missing prerequisites or unverified outcomes. Stop before
preview if the draft contains private material. A fresh fictional draft can supply the intended
report.

Native `okf learn export DRAFT --output DESTINATION` previews the selected draft and destination.
Give the user the complete preview and destination. After they approve those contents, use the
same command with `--confirm DIGEST` from the preview. The exported artifact goes to the
user-selected destination. The workflow ends there.
