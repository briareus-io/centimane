---
type: Guidance
title: Consult a role on the other host
description: >-
  Launch a read-only consultation with a Centimane role on the other host and confirm its
  origin and applied binding from host records.
---
# Consult a role on the other host

Use this when a Claude Code session needs a Codex role's read-only answer, or the reverse, such as
a second Advisor opinion from another model family. It covers Advisor, Explorer and Surveyor
consultations. Route writing assignments and judged comparisons through Calibrate's native
launches.

## Check discovery and parity

The other host must discover the selected package's roles.

- Codex discovers packaged roles only through the role link that Adopt registers. If a fresh
  `codex exec` session exposes no Centimane roles, register them with Adopt at the approved scope.
  Compare the installed cache with the selected package using `diff -rq` before each consultation.
  Refresh a stale cache with `codex plugin add <plugin>@<marketplace>` in the approved
  configuration. The registered role link follows the refreshed cache.
- Claude Code uses its installed plugin. To consult the selected checkout's package without
  changing that installation, load it for one process with `--plugin-dir "$package_root"` and
  disable the installed copy with
  `--settings '{"enabledPlugins":{"<plugin>@<marketplace>":false}}'`.

Resolve the role's model and effort for the other host from the target's model-selection policy,
as in “Resolve model selection for a managed assignment” in the project-guidance procedure.

## Write the briefs

Prepare the role's brief as you would on your own host. For Advisor, follow “Prepare an Advisor
consultation” in the project-guidance procedure. State the assigned pair in the brief. Ask the
role to state the model and effort it can observe. When origin matters, also ask it to quote a
sentence that appears only in the selected package's role instructions.

Wrap it in a controller brief. Tell the controller to do nothing except dispatch the exact native
role with a fresh context and the explicit pair, wait for its final response and return it
verbatim. A Codex `exec` session cannot start as a packaged role, so its controller dispatches the
role. Keep both briefs in private files outside the target.

## Launch

From Claude Code, use the lowest model tier for the controller and run:

```sh
codex exec --cd "$target" --sandbox read-only --model "$controller_model" \
  -c model_reasoning_effort="$controller_effort" --json \
  --output-last-message "$reply" - < "$controller_brief" > "$events"
```

The controller calls `spawn_agent` with the role name, such as `advisor`, `fork_turns` set to
`none`, and the role's `model` and `reasoning_effort`. It waits with `wait_agent`.

From Codex, run:

```sh
(cd "$target" && claude -p --model "$controller_model" --effort "$controller_effort" \
  --allowedTools Agent --output-format stream-json --verbose \
  < "$controller_brief" > "$events")
```

Add the `--plugin-dir` and `--settings` options above when consulting the checkout's package. The
controller calls `Agent` with the qualified role, such as `centimane:advisor`, and the role's model
alias and effort.

## Confirm origin and binding

The role reports a setting it cannot observe as unknown. Confirm the applied pair from host records
before relying on it.

- **Codex**: the `spawn_agent` item in `$events` names the receiver thread. In that thread's
  session file, `session_meta.source.subagent.thread_spawn` gives the `agent_role` and parent
  thread. Its `turn_context` gives the applied `model`, `effort` and sandbox.
- **Claude Code**: the `system` `init` event lists the loaded plugin paths and qualified agents.
  The `Agent` tool-use input shows the requested role, model and effort. Assistant events whose
  `parent_tool_use_id` matches that call report the child's model. Effort remains the requested
  value unless child metadata or a hook observes it.

If the role, its origin or an observed setting differs from the selection, treat the response as
unattributed and hold decisions that depend on it.

## Use the response

Treat the reply as advice from the named role and binding. Weigh it with your own evidence and
record any resulting decision within existing authority. Keep the briefs, events and session
history private, and remove the temporary files after use.
