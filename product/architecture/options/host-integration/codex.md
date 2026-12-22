---
type: Option
title: Codex host integration
description: Codex is a selectable host for Centimane roles and skills.
refinement: Sketched
dimension: /architecture/dimensions/host-integration
invariants:
- /architecture/invariants/fixed-role-instances
- /architecture/invariants/bounded-command-effects
status: draft
---
# Codex host integration

The shared marketplace supplies Codex-discoverable skills and native role TOMLs. Adopt registers
the selected package's role directory in the approved native scope. Codex uses the canonical role
slug for managed dispatch and the host's inherited skill discovery and permissions.
The dispatcher supplies model and effort from target guidance. Role instructions govern authority
and read-only limits under the inherited sandbox.
[Marketplace installation](../../../technical-design/runtime/harness-distribution.md#marketplace-installation) ·
[Native host serialization](../../../technical-design/runtime/assets-and-hosts.md#serialize-native-outputs)

The shared [host integration](../../dimensions/host-integration.md) obligations also apply to
[Claude Code](claude.md).
