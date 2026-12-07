---
type: Option
title: Claude Code host integration
description: Claude Code is a selectable host for Centimane roles and skills.
refinement: Sketched
dimension: /architecture/dimensions/host-integration
invariants:
- /architecture/invariants/fixed-role-instances
- /architecture/invariants/bounded-command-effects
status: draft
---
# Claude Code host integration

When a configuration selects Claude Code, Centimane generates role and skill files in the format
Claude Code reads. It also generates a repository entry file in that format if the configuration
selects one.

A configuration can select Claude Code alone or with [Codex](codex.md).

The shared rules for every host, including what Centimane generates for each, are in
[host integration](../../dimensions/host-integration.md).
