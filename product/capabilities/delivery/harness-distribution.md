---
type: Capability
title: Install and update Centimane
description: >-
  Adopt, upgrade, and locally build the Centimane marketplace package for Codex and
  Claude Code.
refinement: Sketched
intents:
- /intent/harness
- /intent/lighter-harness
consumers:
- /intent/consumers/owner
- /intent/consumers/harness-agents
status: draft
sources:
- resource: okf://product.main/intent/harness.md
- resource: okf://product.main/intent/lighter-harness.md
---
# Install and update Centimane

A repository owner can adopt Centimane skills, guidance, and subagents for Codex, Claude Code, or both
through the marketplace. The project continues to own its guidance, knowledge bundles, and optional
skills. A project can adopt the package directly through its host and keep project knowledge and
skills under its own control.
The separately distributed Centimane executable supports project guidance and Planning workflows.
[Use project-specific skills and knowledge](../knowledge/project-specific-skills-and-knowledge.md)

## Marketplace installation

The owner selects a package through the host's marketplace and completes the setup required for
packaged role discovery. A team can distribute a compatible package through its own marketplace. In
a fresh session the host can invoke a packaged skill, load its references, and identify the packaged
roles. An eligible in-session workflow can produce a result while the owner chooses model and effort
settings.

Before the first managed dispatch, Adopt helps the owner reuse project guidance or shared defaults
or record a choice for the selected host. The owner or an authorized delegate can choose one model
and effort for all assignments in scope. A project can also select by role or map assessed task
complexity to model tiers and host bindings. Packaged roles carry no default model or effort. If a
managed assignment lacks a usable choice, the coordinator explains the gap and offers the same
authoring path.
Revisiting Adopt reuses an applicable choice and preserves existing settings and registrations.
[Delegation and model selection](proportional-coordination.md#delegation-and-model-selection) ·
[Model selection acceptance](criteria/complexity-aware-model-selection.md)

On upgrade, a fresh session uses the intended package and the project's applicable guidance. Roles
retired by that package cease to resolve through that installation. The project's assets, settings,
and bundle registrations remain available under their existing ownership.

## Maintainer package build

A Centimane maintainer edits the canonical role, skill, or resource and builds the marketplace
package locally. One change to a shared role or skill reaches both packaged host forms. The
maintainer can compare the result with the checkout, open a fresh session using the built package,
and check its role, skill, and references. The Centimane development checkout uses the packaged
paths. A project can change the model selection guidance and exercise the new choice using an
unchanged installed package.

The maintainer commits the package output with the corresponding source changes. Continuous
integration builds the user CLI, and the release uses the committed marketplace package. The public
distribution consists of the user CLI and marketplace package. Offline starter archives, consumer
rendering, and project-owned renderer overlays retire with the corresponding delivery change.

## Release upgrade guidance

For releases that require consumer changes, guidance identifies the starting package versions or
bundle states, the required changes, and how to check the result. It identifies settings that need
review and any older role that could still be discovered. The owner can review edits in Git and make
applicable ontology and concept changes with native OKF. Adopt compares each bundle's ontology with
the packaged one and its own original copy, so a packaged extension is applied while local
customizations are carried forward and reviewed by the owner. After an upgrade the owner can check
the installed package, its role discovery, and project-selected models and effort.

## Acceptance across consumer repositories

Exercise the relevant paths in isolated fixtures, then in selected consumer repositories with their
owners' authorization.

| Starting point | Observable result |
| --- | --- |
| Fresh repository without model selection guidance | On each supported host, select the package and invoke a skill with a bundled reference. Complete an eligible in-session task. To delegate, choose one model and effort in Adopt and observe a child using the named packaged role and selected pair. A repeat Adopt reuses the choice. |
| Existing repository with project guidance, skills, and an OKF catalog | Upgrade the shared package to a release that changes a skill and retires a role. In a fresh session ensure the updated skill, references, and expected native role resolve. Verify project guidance governs the observed dispatch, the retired role is absent from the installation, and unrelated settings and registrations survive. |
| Centimane maintainer checkout with a competing cached package | Change a canonical role and a shared resource, build the marketplace package locally, and activate the candidate in a fresh session. Check that the role and resource actually used come from the candidate on each host. Repeat the build without input changes and compare package paths, bytes, and executable modes. |
| Release from a selected source revision | CI builds the user CLI. Exercise guidance and Planning through the extracted executable. Check that release publication uses the committed marketplace package, and that the released CLI exposes guidance and Planning. Inspect the release inventory for the user CLI and marketplace package. |

Record the package, executable and host versions, the setup scope, and the observed results. Native
discovery and use in fresh sessions establish release acceptance for the applicable host paths.
