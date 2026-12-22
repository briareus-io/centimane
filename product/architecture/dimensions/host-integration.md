---
type: Dimension
title: Host integration
description: >-
  Supported native hosts for the shared marketplace package and their integration
  differences.
refinement: Sketched
status: draft
---
# Host integration

A host is the agent tool in which Centimane roles and skills run. The
[Centimane intent](../../intent/harness.md#scope-and-external-constraints) sets the supported hosts.
A shared marketplace package supplies the native definitions for both options,
[Codex](../options/host-integration/codex.md) and
[Claude Code](../options/host-integration/claude.md). A project adopts the host or hosts it uses.

Host selection determines native discovery, role format, skill loading and launch mechanisms. Each
instance keeps the canonical role's authority and write scope
([fixed role instances](../invariants/fixed-role-instances.md)). Generating native definitions
establishes neither discovery nor execution
([scoped writes and observed host activation](../invariants/bounded-command-effects.md)).

The shared package delivers each canonical capability on every supported host that can carry it.
When a host cannot carry something, the technical design identifies the omission and its
consequences. A capability that relies on one host's native mechanism needs an equivalent path on
the other supported host where shared workflow behavior depends on it. Host support claims require
native evidence at the applicable scope. A project's own additions may target only the hosts it
uses.
[Native host serialization](../../technical-design/runtime/assets-and-hosts.md#serialize-native-outputs)
