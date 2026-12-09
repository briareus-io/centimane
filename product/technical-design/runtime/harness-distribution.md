---
type: TechnicalDesign
title: Centimane distribution and installation
description: >-
  Versioned marketplace packages and native CLI releases, repository-local setup, and
  safe updates.
refinement: Sketched
realizes:
- /architecture/assets/composition
status: draft
---

# Centimane distribution and installation

Centimane delivers a shared marketplace package for Codex and Claude Code and distributes the user
CLI separately. The maintained package comes from the local build. The target project's guidance
supplies model and effort at dispatch.
[Harness distribution capability](../../capabilities/delivery/harness-distribution.md)
[Local marketplace build](local-marketplace-build.md) ·
[Model selection from guidance](guidance-selected-model-selection.md)

## Distribution paths

For ordinary adoption, a project selects a shared Centimane distribution through the host, completes
the applicable discovery setup, and supplies any local guidance in its own repository or bundles.
It can use the shared defaults and add that guidance when a concrete decision needs a project rule.
This path requires no Centimane source checkout. The executable can be acquired independently from a
versioned release archive. Use the selected distribution channel's normal upgrade flow for shared
assets. For a marketplace installation, refresh any host-specific registration that the package
upgrade requires. Check discovery in a fresh host session for changed or retired roles.
When delivering plural project guidance, publish its reader, authoring assets and examples
together. The project guidance design defines its delivery compatibility.
[Project guidance compatibility](project-guidance.md#compatibility-and-verification) ·
[Marketplace installation](#marketplace-installation)

A team maintaining the Centimane sources uses a fork or another Git-tracked source tree. It
reconciles source changes in Git, builds the package locally, and confirms selection in the host.
Compare generated paths against the prior package and surface any local divergence that needs a
decision.
[Local marketplace build](local-marketplace-build.md)

## Release inputs and publication

Build the marketplace locally with `scripts/package-harness.py` from the inputs in `package/`.
Commit the generated `plugins/centimane/` tree and both marketplace catalogs with their source
changes. The catalogs at `.agents/plugins/marketplace.json` and
`.claude-plugin/marketplace.json` select the same plugin tree. The tree carries the native
manifests, shared skills and their resources, and each host's role definitions.
[Local marketplace build](local-marketplace-build.md) ·
[Resource delivery](assets-and-hosts.md#deliver-skill-resources)

Use the same version in `cli/Cargo.toml`, `cli/Cargo.lock`, the generated marketplace manifests
and the `v<version>` release tag, and describe it in `releases/<version>.md`. The locked CLI build
also embeds the canonical project guidance procedure. `rust-toolchain.toml` pins the compiler.

### Land changes on the default branch

Develop on a branch and land it on `main` as one squashed commit, or a few for unrelated or very
large changes. A landing that keeps the version publishes nothing. A landing that raises the
version is the release: its subject is `Release <version>: <delivered capability>`, and its
body follows the landing format in the repository guidance. The marketplace on `main` and the
CLI downloads for that version become available from the same commit.

Before landing a release, from the candidate checkout:

1. Raise `version` in `cli/Cargo.toml`, update `cli/Cargo.lock`, and rebuild the marketplace with
   `python3 scripts/package-harness.py` so both native manifests carry the version.
2. Write detailed `releases/<version>.md` notes: behavior changes, upgrade or migration
   guidance, and supported targets, host and OKF versions.
3. Run `python3 scripts/release.py validate`, `python3 scripts/package-harness.py --check`,
   the Python tests, `cargo fmt`, Clippy with warnings denied and the locked CLI tests.
4. Qualify the package in the intended hosts, then land the commit on `main`.

### Validate and release workflow

The **Validate and release** workflow runs on pull requests, pushes to `main` and manual
dispatch. Every run validates release metadata, marketplace parity, the Python suites, formatting,
Clippy and the CLI tests with the minimum supported native OKF. Pull requests and publishing runs
then test, build and smoke-test an extracted archive on each of the four native targets.

A push to `main` publishes only when the workspace version has no published release. The workflow
serializes runs per ref. On publication, it signs and notarizes both macOS binaries before
packaging, creates the `v<version>` tag at the exact workflow commit, uploads the archives,
`SHA256SUMS` and the standalone `install.sh` to a draft, and publishes the draft as the latest
release after every upload succeeds. A push at an already published version only validates.
Manual dispatch publishes only from `main`.

The workflow never moves a tag or modifies a published release. Retry a failed publication with
**Re-run failed jobs** on the same commit; an existing tag must select that commit. If the source
must change after the tag exists, release a new version. A draft without a tag requires manual
inspection. Enable release immutability for the repository.

The publishing job needs `contents: write`, and tag rules must permit its `v*` tags. macOS
publication requires the `MACOS_CERTIFICATE_BASE64`, `MACOS_CERTIFICATE_PASSWORD`,
`MACOS_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_TEAM_ID` and `APPLE_APP_SPECIFIC_PASSWORD`
Actions secrets. Only publishing builds on `main` import them; pull request builds stay unsigned.
`scripts/sign-macos.sh` signs with a secure timestamp and hardened runtime in a temporary keychain
and requires `Accepted` notarization. Standalone executables cannot carry a stapled ticket, so
Gatekeeper may need network access to check notarization.
[Current CLI](cli.md)

### Distribution choices

Separate per-host packages would allow different release dates and host-specific payloads. One
package gives teams a single source tree, version and marketplace checkout to test and maintain.
Separate native manifests and role formats preserve compatibility, and a common rendered skill tree
keeps the same user-facing procedure on both hosts. For Codex, a directory link keeps ownership with
the package and removes retired role paths in a single refresh. Copying each TOML would require a
separate lifetime and cleanup policy for every copied role.

### Package contract

Both marketplace catalogs point at the same `./plugins/centimane` directory in the selected Git
tree. Use `plugins/centimane/.codex-plugin/plugin.json` and
`plugins/centimane/.claude-plugin/plugin.json` as the native manifests for version 1. The plugin root
also includes `skills/<skill>/SKILL.md` with that skill's resources, `agents/<role>.md` for
Claude, and `project-roles/<role>.toml` for Codex. A generated skill resource keeps the
path its rendered skill uses. Both hosts use the same rendered skill tree. Compare the package
paths, bytes, and executable modes against the local build. Codex's optional
`skills/<skill>/agents/openai.yaml` configures that skill's metadata. The role adapter consumes
only the packaged role TOMLs.

The Centimane plugin root carries the following package inputs and the shared skill resources.

| Path | Content |
| --- | --- |
| `centimane-package.json` | A JSON object with `format: 1` (integer) and `version` (the release version string without the tag's `v` prefix). |
| `harness.yaml` | Format 2 distribution configuration and native host layouts. |
| `okf-catalog.yaml` | Package registrations, including the configured asset bundle as a local directory. |
| `harness-src/` | The canonical asset bundle manifest, ontology, concepts, resources, and supporting files. |
| `resources/` | Shared skill resources, each delivered once at its slot path `resources/<path>` without its OKF header. Skills link to them as `../../resources/<path>`. [Resource delivery](assets-and-hosts.md#deliver-skill-resources) |

Keep the package inputs portable and self-contained. Resolve selected asset bundle and
package-supplied file references within those inputs. The package may carry regular files
within `harness-src/` to support those references. Existing consumer registrations and
overrides keep their original project-relative meaning.

A Centimane release provides `centimane-<version>-<target-triple>.tar.gz` for each selected
target and `SHA256SUMS`. A binary archive has an executable `centimane`, `LICENSE` and `README.md` at
its archive root.
The checksum file names each archive exactly once and associates the SHA-256 of its raw download
bytes. Each line contains 64 lowercase hexadecimal digits, two spaces, and the archive basename.
The tag is `v<version>`.

The release matrix targets `aarch64-apple-darwin`, `x86_64-apple-darwin`,
`aarch64-unknown-linux-musl`, and `x86_64-unknown-linux-musl`. Linux binaries are statically
linked, and macOS binaries target macOS 13.0 or later. Publish a target as supported
only after a runner for that target has executed the extracted binary and exercised its smoke
checks using native OKF. Publish the tested host, runtime, and OKF versions and any narrower verified
platform scope.

## Release qualification

Use OKF 0.7.0 or later for the native CLI and any OKF host plugin used with Centimane. CI pins the
minimum version across the test and release matrix. The archive smoke checks the extracted version,
guidance selection, one declared cross-bundle heading in standalone WorkItem context, and dispatch
preparation with that passage and a checked base. Apply the additional compatibility checks in the
WorkItem context design when applicable.

Check published archives and integrity information for each claimed target. Verify project guidance
through the target's enrolled rules on each claimed fresh host and deployment route. Record the
selected package and binary, actual reader and host versions, and exact checks performed.

[WorkItem context](../knowledge/work-item-context.md#request-and-retrieval)

## Marketplace installation

Select the published package in the owner-approved native installation scope and confirm the
actual origin, concrete version and discovered skills and roles. Claude Code loads plugin
skills and native definitions directly. Use qualified packaged role IDs such as `centimane:builder`
and `centimane:surveyor`. Codex loads plugin skills and discovers the package role TOMLs through
the registration link below the selected project or personal `agents/` directory. Use `builder`
and `surveyor` from the approved registration. A project-scoped link shares its layer with
project TOMLs, so reject collisions before changing registration.

On upgrade, verify the replacement package and preserve unrelated skill and role definitions,
settings and guidance. Repeat the Codex registration refresh in the same approved scope. On both
hosts, check the selected origin and complete native role inventory in a fresh session. Stale
separately owned definitions require owner reconciliation. Move active callers off the retired
names and preserve old evidence at its original scope. Verify policies still resolve the intended
pair after a selector migration.
[Native role migration](guidance-selected-model-selection.md#native-role-identity-and-migration) ·
[Dispatch selection](../../architecture/coordination/workflow.md#select-an-agent-for-dispatch)

Adopt's owner-approved setup adds `.okf-transaction.lock` to the `.gitignore` at the target's Git
root when that repository contains a registered OKF bundle root. OKF 0.7.0 creates the empty file
in each bundle root it examines, even for a read, and the entry keeps an ordinary `git status`
clean after guidance discovery and other native reads. Add the entry once and preserve the
existing entries. Report an existing pattern that already covers the file instead of adding
another. A bundle root in another repository follows that repository owner's choice. If the
owner declines the change, leave `.gitignore` unchanged and report the recommendation.
[Discovery repository state](project-guidance.md#repository-state)

### Package and role discovery paths

When adoption records a stable local path for repeat operations, that path refers to the selected
plugin package root. The project's OKF catalog may then point to its `harness-src/`, and the
Codex discovery link below the selected `agents/` directory points to its `project-roles/`.
Keep these destinations distinct. Catalog reads and the role loader have different directory and
ownership requirements. This allows a single verified package-root change to move both readers
to a new release. A project can also register a concrete versioned asset directory when it
intends to keep that version.

Scope adoption to the exact `plugin@marketplace` identity and native destination selected by
the owner. An equivalent display name from a different marketplace is a different origin.
Report an existing owner or a same-layer role collision before changing the path. A source
switch requires an explicit selection. If a cache upgrade removes the old package, a dangling
managed path remains eligible for repair with the verified replacement for the recorded identity.
Report a missing selected replacement and preserve an unrelated path, including another
marketplace's link. Test a successful refresh when the old version directory is absent.

Claude Code's dispatch adapter hands the discovered qualified ID to the native Agent tool.
Resolve the package's skill preloads and nested skill references using the installed plugin
identity. For a fork, use that plugin's identity. For unmodified role IDs and skills in a
repository install, keep repository routing and preload names. For Codex, the native
`spawn_agent` path should use the registered role ID. In codex-cli 0.173.0 on darwin, one trusted
main checkout with a project-scope role link exposed an optional `agent_type` listing the
registered roles, and a `surveyor` child reported that role. Two untrusted temporary fixtures
with fixture-scoped project registration exposed no `agent_type`, and their children reported no
role. Trust or registration state as the cause is not isolated, so native role binding remains
unqualified for untrusted or differently registered projects. A skill's metadata directory
`skills/<name>/agents/` carries no role in this design. Use the existing role and skill
source declarations, so default and customization paths agree about the selected
instructions, references, and binding.

For a Claude Code local directory marketplace, establish the expected package tree from the
selected marketplace registration and checkout. When the native plugin list does not expose
an `installPath`, check the loaded skill's base directory and linked resource and the native
role's reported source in a fresh session. Match them to the selected tree and compare that
tree with the intended candidate. A successful package comparison establishes tree parity.
The loaded paths establish which tree the fresh host session used. If the host cannot identify
the sources or they disagree, leave the origin unresolved.

For cached installations, use the reported `installPath` when available and compare its
files against the selected package. An unchanged version can still leave stale files in the
cache. Identify the mismatch before any owner-approved refresh or reinstall, then check
loaded paths in a fresh session. Preserve the existing installation scope, settings and
registrations. A missing `installPath` alone does not establish that the selected plugin is absent.

## Select repository-local development

Select one package origin for a development session. Match the package loaded by the host to
the maintained checkout and refresh the corresponding role registration when it changes.
Disabling a Codex plugin does not remove a separately registered role link. Check each
discovery layer for same-name roles and confirm the source the fresh session uses.
[Local marketplace build](local-marketplace-build.md#development-and-distribution-boundary)

In the former Git-owned renderer workflow, a host could disable the installed plugin and still
discover a checkout's rendered definitions. The following probes describe that workflow and its role
precedence. A fresh Claude Code 2.1.331 fixture loaded a user-enabled plugin and repository
definitions. Either project settings file could disable the plugin's qualified skill and agent while
leaving their local equivalents available. A Codex CLI 0.172.0 fixture with a seeded plugin and an
isolated personal role link suppressed the plugin skill through project configuration. The linked
role stayed discoverable and spawned with its personal fixture instructions. A separate Codex probe
observed same-ID project precedence. These fixtures exercise local discovery and dispatch. Verify
the full workflow with a native marketplace installation before claiming release acceptance.

## Repository-local setup

Select the committed marketplace package from the intended Git checkout. Build or install the
matching CLI, load the selected package in a fresh host session, and use Adopt to check its
origin and roles. Consult the repository's Codex or Claude Code setup instructions. A
maintainer editing canonical assets uses the local marketplace build and compares its outputs
before testing the revised package.
[Local marketplace build](local-marketplace-build.md)

## Implementation and acceptance

`scripts/package-harness.py` builds the marketplace. `scripts/release.py` validates release
metadata, installs native OKF for CI, archives and smoke-tests each native binary, and publishes
from the exact workflow commit. `scripts/install.sh` is the standalone installer. The Python
release fixtures exercise metadata parity, archive layout, installer failure preservation, tag and
draft guards, partial upload retry and macOS signing outcomes.

Exercise each implementation increment on disposable clones or worktrees selected from these
consumer setups. Run final acceptance on the release artifact or marketplace revision the user would
actually install. Use later pilot repositories that the owner selects and authorizes.

| Consumer setup | Observable check |
| --- | --- |
| Fresh repo with Claude plugin defaults | Install from the published Git catalog, invoke a skill with a packaged reference, and spawn a qualified plugin role with the intended model and effort. Compare the checkout before and after. |
| Existing repo with the Codex plugin | Link the packaged defaults in an isolated personal scope. Spawn a linked role, then spawn the same ID with a trusted project override and verify the selected instructions and binding. Compare checkout and personal destinations with the planned effects. In a separate project scope, place a same-ID project agent and attempt to add the defaults link. Verify a collision report and preservation of the existing agent. |
| Plugin package upgrade on both hosts | Move to a package that retires a role and changes a skill or resource. Check fresh role discovery and the target's selected binding. Exercise Codex link refresh through the intended adoption path. |
| Ambiguous or retired marketplace package location | Two marketplaces provide the same plugin name. Adopt the chosen identity and preserve any unrelated link or role. Remove the previously selected version's package directory, validate a replacement for that identity, and verify refresh in a fresh host process. |
| Interrupted release publication | Fail an upload after the tag and draft exist. Re-run the failed jobs on the same commit and verify that the draft completes, the tag stays at that commit and the published release serves every archive. |

Before the public CLI was integrated, exploratory component probes used Claude Code 2.1.331, Codex
CLI 0.172.0, and native OKF 0.6.11. Local provider stubs captured native child requests with the
selected instructions, model, and effort. Separate native CLI startups observed changed package
directories. Tests also rendered from external bundle paths and compared repository-local sources
and generated outputs after an archive change.

Use the combined candidate checks below to assess native marketplace installation and host-managed
upgrade alongside the extracted release binary. Pilot acceptance and public publication have their
own checkpoints.

### Reproducible candidate checks

Build the executable from the exact integrated revision, extract its candidate archive, and use the
extracted binary for consumer invocations. Build reproducible disposable release variants from the
same packager, with different markers in a skill, a referenced resource, and a role. Retire a role
in a later variant and exercise distinct bindings through the target's enrolled policy. Keep the
source recipe and commands with the implementation tests so a fresh session can recreate them.

The coordinating session runs these checkpoints itself on the integrated candidate and records
results at the applicable milestone.

1. Create disposable Git repositories for the fresh, existing, and mixed installation cases.
   Use distinct fixture host configurations or isolated homes. Capture the starting repository
   files, catalog selection, tool versions, baseline host discovery, and candidate revision.
   Keep the active coordinating session's actual role and bindings attributable to that session.
2. Exercise the local marketplace build and committed package comparison in the maintainer
   checkout. Exercise native installation, adoption and upgrade in consumer fixtures. Compare
   both the caller and selected checkout when they differ. Inspect the actual files and host
   settings for each authorized effect.
3. Start consumer host processes from the same coordinating session, such as Claude's native
   Agent dispatch and Codex's native subagent spawn in a fresh trusted fixture. Use unique
   role IDs or markers, different parent and child bindings, and a control with the package
   absent. Verify the skill reference's marker and the child's instructions, requested model,
   and effort. The absent-package control must fail to find the packaged role. For Codex role
   binding, record the trust state and whether `spawn_agent` exposes `agent_type`, and have the
   child report its role. A fixture where `agent_type` is absent does not qualify binding;
   isolating trust from registration needs an owner-approved trust change. Include a
   same-name project override and check that it changes the child request. A loopback provider
   stub can establish host request assembly. A real authenticated inference run is a separate
   observation for an authorized configuration.
4. Check already running session behavior separately from fresh discovery. Inspect the active
   session's available roles or do a bounded dispatch when the host exposes it, before and
   after the isolated apply. An unchanged or unavailable active inventory records a limit,
   not a failure of a fresh host check. Do not treat a new subprocess, rendered file, or native
   startup inventory alone as proof of live reload, executable dispatch, or completed inference.

Save exact invocations, selected release and source revision, observed host outputs and after state,
and any unavailable targets. Use a reproducible control rather than depending on a previously
configured user plugin. Distinguish actual marketplace install from a seeded cache or session-loaded
package, and use only the scope authorized for the fixture or pilot. A separate Verifier checks the
same candidate and repeatable cases. The coordinating session's own smoke sequence remains part of
candidate acceptance.
