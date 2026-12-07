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
Codex and Claude definitions from those sources and produces the marketplace package and catalogs.
The maintainer checks the candidate before updating the owned marketplace files, then commits the
generated outputs alongside the corresponding sources. Release consumes that reviewed Git
candidate. CI builds and checks the public CLI. The composer belongs to the local maintainer build,
and users receive the generated package and the CLI for guidance and Planning.
[Marketplace delivery behavior](../../capabilities/delivery/harness-distribution.md) ·
[Local marketplace build](../../technical-design/runtime/local-marketplace-build.md)

The same canonical role supplies instructions, authority and skill dependencies across hosts.
The build emits one native definition for each canonical role on each supported host. The target
policy selects model and effort, potentially using task complexity and a model tier. The native
role selector stays fixed for assignments of that role. Projects enroll their own or team guidance and can supply discoverable
contributions. Changing their policy uses the same package.
This distribution target retires the offline starter archive and project renderer overlays.
[Role authority](../coordination/role-authority.md) ·
[Guidance-selected bindings](../options/model-selection/guidance-selected-bindings.md)

The build checks complete referenced inputs, dependencies, paths, content and executable modes.
Staging protects source and unrelated checkout paths. Updating the marketplace has an explicit
ownership boundary and follows the checked baseline. Equal effective inputs produce the same
paths, bytes and modes. Package production, release selection and native host activation have
distinct evidence.
[Scoped writes and observed host activation](../invariants/bounded-command-effects.md)

## Selection

For the former renderer, one configuration selected the source, hosts and native bindings.
It could replace a named source or add sources. The
[historical Format 2 renderer configuration](../../technical-design/runtime/renderer-configuration.md)
records that interface. The marketplace [maintainer build](../../technical-design/runtime/local-marketplace-build.md)
selects its source bundle through the native catalog and resolves model and effort separately at
dispatch.

A replacement or addition changes only the output of the configuration that declares it and
preserves the shared source and the canonical role's authority and write scope.
[Role authority](../coordination/role-authority.md)

## Shared deployment and source ownership

Ordinary adoption uses a shared Centimane distribution and repository-owned guidance. Project policy
lives in its owning repository or bundle. The shared roles and skills use it at the applicable
decision points. An adopter can configure the project without checking out Centimane's source repository
or taking ownership of shared sources.
[Project guidance selection](../coordination/skill-composition.md#select-project-guidance)

A distribution maintainer can own canonical sources and build a package. Users adopt the selected
package through native discovery and configure their own project policy.
[Distribution paths](../../technical-design/runtime/harness-distribution.md#distribution-paths)

## Rendering boundary

The former public renderer took a Centimane configuration, selected hosts and a new scratch destination
outside the target checkout. Successful rendering created a complete candidate and reported its
location. Preflight rejection preserved the destination. A write failure or interruption could
leave an incomplete candidate.
[Historical render command contract](render-command.md)

Applying a candidate follows the
[selected host output update design](../../technical-design/runtime/selected-host-output-updates.md).
Package installation, host startup and changes to existing permissions are separate operations.
Establish host discovery and execution through
[observation in the host](../invariants/bounded-command-effects.md).

## Generated output

Maintainers compare marketplace output against the intended source locally. Consumers discover
the committed package through the selected host. The former renderer checked checkout-local host
files against a fresh root render.
[Role authority](../coordination/role-authority.md) governs source changes.

The former renderer used [configured bindings](../options/model-selection/configured-bindings.md)
to expand a canonical role into several native names. Across either deployment, the actual
instance keeps its [fixed role](../invariants/fixed-role-instances.md) throughout execution.
