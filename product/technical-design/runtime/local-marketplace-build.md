---
type: TechnicalDesign
title: Build the marketplace package locally
description: >-
  Proposed Python and native OKF build for maintainer-local marketplace assembly and
  CLI-only CI.
refinement: Sketched
realizes:
- /architecture/assets/composition
status: draft
---

# Build the marketplace package locally

Maintainers author one canonical set of roles, skills, fragments and resources under
`package/harness-src/`. The local package build derives Codex and Claude files and the two
marketplace catalogs. A maintainer tests the packaged form in the selected hosts, reviews the diff,
and commits the generated package alongside its source changes. A fresh development session loads
the selected package. The owner selected local plugin builds, CI builds for the user CLI, and an
unpublished renderer. The Python packager derives the maintained marketplace outputs through native OKF.
[Maintainer package build](../../capabilities/delivery/harness-distribution.md#maintainer-package-build) ·
[Source composition](../../architecture/assets/composition.md) ·
[Distribution](harness-distribution.md) ·
[Historical renderer](../../architecture/assets/render-command.md)

## Advisor consultations

Both role definitions restrict [Advisor](../../architecture/coordination/role-authority.md#advisor-requests)
to the supplied brief. Prefer inline content and preload Advise or include its text in the handoff.
Claude exposes only Read for a designated brief file. Codex relies on instructions for tool limits.
The single-file boundary relies on instructions on both hosts. The caller handles project lookups
and returns any clarification in the same exchange.

## Development and distribution boundary

Maintain the Centimane checkout's own repository entry in Git. It names the local marketplace catalogs
and explains how to select the committed package, obtain the user CLI and OKF, and invoke packaged
Adopt for the selected host. The first setup starts with the committed package from the clone.
Adopt checks discovery and identifies or sets up owner-approved model selection for the checkout. Existing
model selection guidance remains usable unless the owner chooses a change. Codex registers the packaged role
directory for native discovery. Claude Code invokes the installed package's qualified names. The
maintainer restarts or reloads the selected host and verifies the intended package, version, skill,
resource and role origin. A check with an older cached plugin uses distinguishable instructions in
the older and newly built versions. Retire the duplicate checkout-local installed role and skill
trees after observing the replacement on both hosts.
[Marketplace installation](harness-distribution.md#marketplace-installation)

Dispatch uses the target checkout’s guidance to select model and effort. Changing a
project's bindings, model tiers or complexity criteria remains a project change, while editing a role or skill calls for
a package build. Maintainer calibration can compare bindings against the same package under
equivalent conditions. Skill or role instruction comparisons use separately built and selected
packages. [Model selection from guidance](guidance-selected-model-selection.md)

CI builds and smoke-tests the Rust user CLI. Its shipped operations are `guidance` and `plan`, with
help and version. A tagged release consumes the committed marketplace tree. CLI archives carry
the user executable, and marketplace publication serves the committed package and catalogs. The
release drops the standalone offline starter archive. Checksums and build receipts cover the
remaining downloads.
The maintainer renderer is an internal part of the local package build. Compare sources and
package locally. Release preparation and collection use the committed package and test extracted
CLI operations through the public `guidance` and `plan` paths with native OKF. Existing tag, scope,
checksum and publication checks apply to the remaining release artifacts.

Before the release candidate is tagged, run the maintainer comparison against the exact clean
candidate and check the selected package in the host. Tie those observations to that revision in
the existing release or Planning evidence. PR and tag CI exercise the user CLI and collect only
its binary artifacts. Publication serves the package committed at the tagged revision. An
extracted CLI smoke checks the binary artifact. Package comparison and host discovery each
establish a different part of release readiness.
[Distribution and release paths](harness-distribution.md#release-inputs-and-publication)

## Proposed build interface

Keep `scripts/package-harness.py` as the maintainer command. Python calls native OKF for bundle
discovery and batched reads and composes the files through an importable module beside the
packager. Use the existing assembler's staging and owned-output conventions. Prefer direct
composition into the shared packaged skill paths and each host's generated role paths. Existing
consumers find the manifests and relative references under `plugins/centimane/`.

Within the package, emit shared skills under `skills/`, native Codex role TOMLs under
`project-roles/`, and qualified Claude role Markdown under `agents/`. Include the package-local
resources and host manifests that these paths use. Preserve the package inputs required for
relative references and verify that every such reference resolves inside the candidate. Omit
model and effort from both role formats. Remove the Centimane tier-to-binding defaults from the
distributed configuration as part of the same change. Check the whole package inventory, since
inspecting role headers alone would miss a surviving runtime default map.

From the Centimane checkout root, the proposed local commands are:

```sh
python3 scripts/package-harness.py
python3 scripts/package-harness.py --check
```

The first command derives a complete candidate in private scratch space, validates it and updates
only the declared marketplace outputs in the checkout. The normal version comes from a single
release input agreed with the user CLI version. The comparison command builds the same candidate in
scratch and reports missing, extra and changed paths, bytes and executable modes against the package
and catalogs in the working tree. A maintainer can check freshly generated files before committing
them. A clean checkout checks the committed files. A mismatch or failed build gives a nonzero
status. Review the working-tree diff after a rebuild. Invoking either proposed form requires a
supported Python installation with the declared maintainer dependencies and native OKF. Use `--help` for the maintainer dependencies and isolated output options.

The generated ownership boundary covers `plugins/centimane/`, `.agents/plugins/marketplace.json`
and `.claude-plugin/marketplace.json`. Build from an isolated view of the intended inputs and check
for outstanding native journals before copying. Native OKF reads can create a lock in their input
tree, so use a private read tree separate from the files copied into the package. Parse and validate
the complete candidate before changing the checkout. Refuse an escaped path, a portable name
collision, an unresolved dependency or a divergent destination. Remove a stale generated file only
when its ownership and prior state are established. Check the baseline immediately before applying
the selected changes. From a clean checkout, the tracked generated files supply that baseline.
Before another build in the same working tree, a maintainer can review and stage the previous
generated paths to make their indexed bytes the next baseline. An already matching candidate
requires no change. Preserve a working file that differs from the selected baseline and the new
candidate until the maintainer reconciles it. If application stops partway, report which changes
landed and reconcile the actual paths against the candidate and prior baseline before retry. A
repeat build from the same inputs should agree in paths, bytes and executable modes.
[Selected output ownership and recovery](selected-host-output-updates.md)
· [Bounded command effects](../../architecture/invariants/bounded-command-effects.md)

## Composition and validation

The retained work is source validation, shared fragment and dependency composition, Codex TOML,
Claude Markdown with qualified skill preloads, and relative links and permissions for resources.
The local build accepts the maintained distribution inputs and writes the declared marketplace
paths. Retirement of the standalone renderer also removed arbitrary checkout destinations and
project overlays of renderer sources. Consumer projects choose model tiers and host bindings through
model selection guidance in the target checkout. Emit one native definition per `roles/<slug>` slot
per host, using the slug as the native definition name. The package configuration retains source and host
layout selection. Drop tier and binding fields in maintainer configuration and drop role tier
metadata from the source schema. Check that both host inventories agree with the canonical slots,
including a single Builder and a single Surveyor and zero retired aliases.
[Native role migration](guidance-selected-model-selection.md#native-role-identity-and-migration)

Use native OKF to acquire source bodies and projected fields, then validate the complete result and
inspect raw frontmatter with a strict loader. A duplicate `read_only` field was collapsed by OKF
projection in a scratch trial and rejected by the existing Rust renderer. Preserve dependency
checks for required and conditional skills, missing resources, fragment types and cycles. Verify
the actual host formats by parsing generated fields and comparing their values, including
multiline instructions, Unicode, quoting, preload names and read-only capability settings. The
Python standard library can parse TOML with `tomllib`. Select a maintained writer or test a
deliberately limited emitter against parsed outputs. Pin the maintainer serialization dependencies
to make the package reproducible, and keep binary and executable resource bytes separate from
text serialization. The active build entry is `scripts/package-harness.py` and composition lives
in `scripts/package_render.py`. Check the parsed Codex and Claude outputs and both package
inventories through the maintainer build.

Use an ordinary role edit and a shared resource edit to verify propagation through the proposed
build. Exercise a missing dependency, invalid frontmatter, an escaping resource, and a stale
or divergent destination. Rebuild unchanged sources, run `--check`, and verify stale-path removal
and preservation of unrelated files. Test the package in fresh Codex and Claude sessions using the
installed candidate, including direct resource access, native named roles and guidance-selected
dispatch. Confirm CI compiles the user CLI without rebuilding the marketplace or invoking a
renderer. Check the published download inventory, checksums and build receipts against the
remaining release artifacts, and exercise the extracted CLI help and commands.

## Alternatives and observations

Pure OKF remains the source acquisition and workflow discovery mechanism. Its workflow/template
probe exposed declared inputs and resources without substituting them or emitting host files. A
prepared host tree can serve fixed contents until the next build. It stayed stale through a
canonical role or binding edit. Authoring native files directly was ruled out by the owner. A split
private Rust helper is a viable fallback while the Python build earns acceptance. Its scratch
prototype reproduced package output and kept the renderer out of the user CLI, with a cost in
separate build tooling and a Rust compiler for local package builds.

A package-only Python prototype used existing package assembly with batched OKF acquisition and
matched 196 files in paths, bytes and modes, including 129 marketplace files. An Advisor role edit
and a shared procedure edit propagated to the same seven paths. Omitting the binding fields changed
only those fields in 26 generated role files while keeping all existing role IDs. The median paired
full build was about 313 ms for the Python prototype and 498 ms using the optimized Rust renderer
with the same Python packager. The prototype also changed the read strategy. The elapsed times
characterize those builds, with no isolated language comparison. A nonexistent conditional skill
passed the prototype and failed the Rust renderer. Native dispatch and release qualification remain
separate acceptance checks. Two Python versions emitted different compressed bytes for the same
uncompressed starter tar data in a scratch comparison. The artifact was part of the comparison with
the current build.

## Cutover

The marketplace build and user CLI replace the standalone starter and project-owned rendering
paths. Keep their earlier contracts as historical material. Calibration uses the selected package
and the project's model selection policy. Confirm that the committed plugin, checkout bootstrap,
supported consumer setup and active role selectors agree at cutover.
[Historical renderer configuration](renderer-configuration.md)
