---
type: Guidance
title: Native calibration launches
description: >-
  Launch named roles in disposable Codex and Claude Code fixtures, observe their applied
  bindings, and propose or apply calibration changes.
sources:
- resource: okf://product.main/technical-design/runtime/model-calibration.md
  id: comparison-design
---
# Native calibration launches

Use the authorized profile and selected deployment in the accepted preview. Inspect project and
managed settings, hooks, enabled plugins and permissions relevant to the launch. Confirm the exact
role, tool availability, working root and applicable read and write boundaries. Keep the live
project and shared installation outside trial writes. A fresh process and working directory
establish context and root. Check filesystem access separately. Follow Orchestrate’s role origin,
working checkout and read-only context checks before consequential child action.

## Prepare a scoped override

Use the same package and native role in each arm when comparing models, reasoning effort or
model selection policies. Use `builder` or `surveyor` for those roles on Codex and the selected plugin's
qualified names on Claude Code. Begin each trial with the same relevant inputs and permissions. Use an isolated
guidance revision with the trial pair, or pass the explicit owner-selected trial pair through the
native launch. Identify the scope and source of the pair and check the requested and effective
settings for that arm. Keep the project-owned policy and shared package outside trial writes. For a
comparison of changed instructions or skills, select separate built package candidates.

For ordinary Claude Code Agent dispatch, use a supported alias and pass effort on the call. For
an exact-version trial on a host that supports it, set `CLAUDE_CODE_SUBAGENT_MODEL` to the
authorized literal child model and `CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1` in that controller
process's environment. Use a fresh isolated process with one child per arm, since these settings
affect every child in the process. Pass effort on the Agent call, keep the controller binding
comparable and confirm the literal model and effort for the attributed child. If the host cannot
carry the required pair with the selected role and scope, leave the affected comparison
unresolved.

## Hand off a prepared launch

If the current shell cannot start the selected controller under the authorized host profile, give an
authorized launcher the prepared fixture root, private controller brief with only the needed
instructions, exact native role and attempt label from the accepted preview. Return the launch and
completion state and only the attributable controller and child observations needed to resume that
preview. Include working root, effective settings, observed intervals and artifact references where
available.

Before handoff, cleanup or reuse, check the controller, child, outstanding tool workers and fixture
effects. An acknowledged interruption or idle child can leave a fixture tool running. Scope any
cancellation to the identified worker when authorized, then verify that it stopped and inspect its
effects. Preserve partial results and effects while execution remains uncertain.

If no controller started and the fixture is intact, continue the same prepared attempt. Otherwise
reconcile the prior execution and its effects before any replacement. Preserve completed results and
use a fresh fixture and label for a replacement. If a permitted launch remains unavailable, report
the affected case as unexecuted or partial according to what occurred.

## Shared host steps

Before a launch, check that the controller's host discovers the selected package's roles and that
its installed copy matches that package, as in “Check discovery and parity” in the cross-host
consultation procedure linked from Calibrate. Its “Confirm origin and binding” section lists the
basic records each host keeps for a dispatched role. The host sections below add the fixture launch
and the attribution that a calibration claim needs.

## Codex

Use the selected package's discovered role.
When native dispatch cannot supply the child's root, launch a fresh fixture controller with an
authorized profile that discovers the intended role. With
`controller_brief` a private file containing only the instructions the controller needs, run:

```sh
codex exec --cd "$fixture" --json - < "$controller_brief"
```

Have the controller discover and dispatch the exact named role, wait for its return and surface
the native dispatch identity and completion. Pass both model and reasoning effort. Use a fresh
child context. Set `fork_turns` to
`none` when `spawn_agent` exposes it.

Match the native receiver thread ID to the evaluated child turns in authorized session history.
If streamed events omit the receiver ID, match the
controller's native spawn call to the child's `session_meta.source.subagent.thread_spawn`. Check
the parent thread ID, native role, task identity and role path where available. Read model and
effort from matching child `turn_context` records and examine reroutes and fallbacks.
A dispatch event can establish a launch observation. Use applied turn evidence for claims about
the work itself. Retain only the necessary observations and their provenance. Keep session history
private.

## Claude Code

Use a new controller process in the fixture. Select the discovered Orchestrator with `--agent`.
For an installed marketplace fixture, use the qualified agent from the selected package. With
`orchestrator` the exact ID and `controller_brief` a private file, use:

```sh
(cd "$fixture" && claude -p --output-format stream-json --verbose \
  --agent "$orchestrator" < "$controller_brief")
```

Print mode does not prompt for project trust. Inspect the actual settings sources before launch.
Have the controller call native `Agent` with the exact selected child role and a fresh
context. Pass both settings using the selected alias or exact-version trial path.
The controller's `--model` and `--effort` set its own binding.

Verify the child's origin and checkout before consequential action. Use Orchestrate's read-only
context check when needed.

Link the session and native `Agent` call to the selected child ID and type. Use child request
metadata, the selected child transcript or matched native hook fields as available. For example,
when supported, add `--forward-subagent-text` and match the assistant event's `parent_tool_use_id`
to the `Agent` tool-use ID to identify the child model. Match that call to `task_started.task_id`,
then to `agent_id` in a fixture-scoped `PostToolUse` or `SubagentStop` hook. Retain the session, child
identity and type, working root and `effort.level` needed for attribution. A completion hook
observes its own event. Establish applicable alias mappings and check for effort clamps, model
changes or fallbacks during evaluated work. Apply the same attribution to a named Verifier. If
evidence cannot establish the pair for the work, record the affected finding as inconclusive.

A usable `total_cost_usd` is a client estimate within its reported session. `modelUsage` can break
it down by model. Costs per actor or effort stay unavailable when the controller and child share a
model and no attributable observation exists. Keep compared scopes equivalent, avoid counting
cumulative usage twice after continuation and leave incomplete crash totals open.

## Propose and apply a calibration change

Give each actionable proposal a selector, evidence and rationale, exact old and proposed source text
and paths, dependencies, and any affected host outputs. For model selection guidance, identify the
owning project source, applicable scope and routing evidence. For each affected role and host show
the resolved old and new settings and the source of each binding. Identify affected model tiers and
exceptions. Identify the owning task-complexity rule when the proposal changes classification
criteria. Mark effects outside the tested scope and offer a narrower edit when supported.

Resolve the exact owner-selected proposal and its checked baseline. Establish the project-owned
writable source, any affected deployed destinations and ordinary writer assignment. Apply binding
changes to the owning model selection policy. Use Adopt for authorized enrollment or customization.
Keep the shared installation outside application scope.

Apply through ordinary delivery. For each selected path, apply the intended change only from the
trusted baseline, skip an exact candidate match and preserve divergence. If the preview no longer
applies, show actual effects and make a new preview. After interruption, check which changes already
took effect before continuing. Preserve unselected proposals.

- For a project rule that is read directly by the workflow, compare the owning source with the
  checked baseline and route the edit to its authorized writer. After application, repeat the
  routing counterexample through ordinary model selection in a fresh session using the same
  package. Record the source and actual decision.
- For changed generated outputs, compare their bytes and executable modes with the checked
  baseline before writing and keep the destinations inside the authorized root. Record source
  application, output installation and fresh host activation separately. Check the usual named
  native child route in a fresh session, attributing the discovered role, model and effort to that
  execution.

Report mismatch or missing evidence at the affected scope.
