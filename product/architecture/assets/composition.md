---
type: Contract
title: Centimane source composition agreement
description: >-
  How canonical role, skill, fragment and resource sources become a host-native
  marketplace package.
refinement: Sketched
depends_on:
- /architecture/knowledge-model/principles
status: draft
---
# Centimane source composition agreement

## Sources

Centimane sources are role, skill and fragment definitions and the resources skills use. Each source
has one logical name. A fragment holds text that several roles or skills include. The
[role and skill composition agreement](../coordination/skill-composition.md) defines what a role or
skill declares. A selected Centimane source bundle identifies canonical typed sources. Resolve its
registration through the native OKF catalog.

## Marketplace build and delivery

Maintainers own the canonical role, skill, fragment and resource sources. The local build composes
Codex and Claude definitions from those sources and produces the shared marketplace package and
both catalogs. The maintainer checks the candidate before updating the owned marketplace files, then
commits the generated outputs alongside the corresponding sources. Release consumes that reviewed
Git candidate. CI checks marketplace parity and builds and checks the public CLI. The composer
belongs to the maintainer build, and users receive the generated package and the separate CLI for
guidance and Planning.
[Marketplace delivery behavior](../../capabilities/delivery/harness-distribution.md) ·
[Local marketplace build](../../technical-design/runtime/local-marketplace-build.md)

The same canonical role supplies instructions, authority and skill dependencies across hosts. The
build emits one native definition for each canonical role on each supported host. The target
policy selects model and effort for each managed dispatch, potentially using task complexity and a
model tier. The native role selector stays fixed for assignments of that role.
[Role authority](../coordination/role-authority.md) ·
[Guidance-selected bindings](../options/model-selection/guidance-selected-bindings.md)

## Shared deployment and source ownership

Ordinary adoption uses a shared Centimane distribution and repository-owned guidance and skills.
Project policy lives in its owning repository or bundle. Shared roles and skills consult it at the
applicable decision points. A project can add host-discoverable skills and register its own
knowledge bundles. It can change its guidance without rebuilding Centimane.
[Project guidance selection](../coordination/skill-composition.md#select-project-guidance)

A distribution maintainer can own canonical sources and build a package, including a team fork.
Users select the package through native discovery. The package build has no project overlay
interface. Shared role or skill source changes require a maintained package build.
[Distribution paths](../../technical-design/runtime/harness-distribution.md#distribution-paths)

## Candidate boundary

The build checks referenced inputs, dependencies, paths, content and executable modes. It stages
a complete candidate outside the source checkout and applies updates only within the declared
marketplace ownership boundary. Equal effective inputs produce the same paths, bytes and modes.
The maintainer checks prior generated state before updating, preserves divergent destinations and
reconciles any partial application against the candidate and baseline before retrying. A preflight
failure leaves owned destinations untouched. A successful candidate establishes package contents.
Native installation, discovery and execution each require their own observations.
[Scoped writes and observed host activation](../invariants/bounded-command-effects.md) ·
[Apply the reviewed candidate](../../technical-design/runtime/local-marketplace-build.md#apply-the-reviewed-candidate)
