---
type: Dimension
title: Host integration
description: The hosts for which a configuration generates Centimane role and skill files.
refinement: Sketched
status: draft
---
# Host integration

A host is the agent tool in which Centimane roles and skills run. The
[Centimane intent](../../intent/harness.md#scope-and-external-constraints) sets the supported hosts.
A configuration selects one or more hosts for role and skill file generation. The options are
[Codex](../options/host-integration/codex.md) and
[Claude Code](../options/host-integration/claude.md).

Selecting a host changes where the generated role, skill and entry files are written and the format
that host reads. It does not change a role's write scope or decision authority
([fixed role instances](../invariants/fixed-role-instances.md)), and generating a host's files does
not establish that the host discovers or runs them
([scoped writes and observed host activation](../invariants/bounded-command-effects.md)).

Centimane supports the hosts named in its intent. If Centimane can generate something for one
supported host, it can generate it for every other supported host that can carry it. If a host
cannot carry something, the technical design names the host and lists the omission. If only one host
supports something, Centimane generates it for that host only. No workflow rule depends on something
only one host supports. A host counts as supported once Centimane generates everything it can carry
and the technical design lists the remaining omissions. These rules apply to shared Centimane
sources. A project's own additions may target only the hosts it uses.
