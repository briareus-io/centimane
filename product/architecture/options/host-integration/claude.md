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

The shared marketplace supplies Claude Code skills and qualified native roles. The native plugin
loader discovers them, and the host preloads directly required skills by their qualified names.
Conditional skills remain available on demand. The dispatcher supplies model and effort from the
target's guidance. Read-only role tool allowlists and role instructions apply within inherited
permissions.
[Marketplace installation](../../../technical-design/runtime/harness-distribution.md#marketplace-installation) ·
[Native host serialization](../../../technical-design/runtime/assets-and-hosts.md#serialize-native-outputs)

The shared [host integration](../../dimensions/host-integration.md) obligations also apply to
[Codex](codex.md).
