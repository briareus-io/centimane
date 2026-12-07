---
type: TechnicalDesign
title: Centimane assets and host deployment
description: >-
  OKF source composition and native Codex and Claude serialization into a scratch
  candidate.
refinement: Sketched
realizes:
- /architecture/assets/composition
- /architecture/assets/inspection
- /architecture/assets/render-command
status: draft
---

# Centimane assets and host deployment

The former standalone renderer composed the selected repository's canonical sources and generated
host files in a scratch candidate. It used ordinary Git and file tools for
[selected host output updates](selected-host-output-updates.md).
The [distribution design](harness-distribution.md) describes marketplace packaging and
repository-local setup and updates from sources maintained in Git.

This design records the former renderer and examples of its output. The maintained
marketplace build derives the package and catalogs from canonical sources and uses a single
[packaged definition per role and host](guidance-selected-model-selection.md#native-role-identity-and-migration).
[Local marketplace build](local-marketplace-build.md)

## Resolve the source bundle

The [format 2 configuration](renderer-configuration.md) specifies a bundle ID. Select
that ID in the native `okf-catalog.yaml` next to the configuration file. The catalog resolves
registrations relative to its own location. Explicit bundle selection makes the renderer independent
of the catalog default and the caller's working directory. Reject a missing catalog or an
unavailable, ambiguous, or unsupported registration before writing the candidate. The renderer
reads locally registered directory bundles.

The renderer checks for an interrupted native operation and holds a shared lock when the source
bundle already has an OKF transaction lock. It copies selected inputs to private scratch and uses a
scratch catalog for native OKF content reads, which can create a transaction lock. Before using the
composed inputs, it rechecks the source lock and interrupted operations. This keeps OKF content-read
effects outside the source bundle and the target checkout.

For checkout rendering, pass the root `harness.yaml`. Its adjacent catalog resolves `harness.assets`
to `package/harness-src/`. For distribution rendering, pass `package/harness.yaml`. The adjacent
`package/okf-catalog.yaml` resolves `harness.assets` to `harness-src/` relative to the package.

From this repository, check the source bundle and inspect an example role with native OKF.

```sh
okf --bundle-id harness.assets bundle validate
okf --bundle-id harness.assets validate --profile bundle
okf --bundle-id harness.assets lint
okf --bundle-id harness.assets show roles/builder
```

The [source composition agreement](../../architecture/assets/composition.md) owns the logical
source map. Enumerate the role, skill, and fragment namespace concepts with native OKF and read
the complete frontmatter and Markdown bodies. Use exact OKF concept paths such as
`roles/builder` as slots. Resolve additions and replacements first, then validate the effective
slot and type. An addition must name a new slot and a replacement must name an existing slot.
Reject a replacement Role that changes its canonical role identity. Read separate file locators
relative to the configuration file and concept locators through the same catalog. Retain only
local source paths within their resolved roots.

## Compose typed assets

Use the [asset ontology](../../../package/harness-src/ontology.yaml) for the source fields.
Validate the parsed YAML field types and reject duplicate keys. Require a nonempty Markdown body
for each composed definition. Before serialization, resolve each effective slot as follows:

| Source type | Composition |
| --- | --- |
| `Role` at `roles/<slug>` | Read the canonical `role`, title, description, body, ordered `includes`, required `skills`, conditional skill declarations, and `read_only` (an optional Boolean). Read `tier` and `tiers` for [agent selection](renderer-configuration.md#expand-selected-roles) and use the configuration for model and effort. |
| `Skill` at `skills/<slug>` | Use the slot slug and description for host metadata. Compose ordered fragments and the skill body. Resolve required and conditional skill dependencies and declared resources. |
| `Fragment` at `fragments/<slug>` | Use the literal Markdown body. Reject includes, dependency fields, or resource mappings on a fragment. |

An omitted `read_only` resolves to `true` for the canonical Advisor role and `false` for other
roles. This preserves the Advisor tool allowlist for older bundles and replacement sources,
including when the configured native agent ID differs from the canonical role name. An explicit
Boolean sets the effective value.

Apply the host-specific composition rules below, then concatenate included fragment bodies in
declaration order, followed by the source body, with a blank line between parts. Keep body text
and Markdown structure. Use a consistent LF serialization with a final newline. Package each
referenced skill as a separate native skill. Reject missing, wrong-type, or cyclic skill
dependencies. Include conditional dependencies in the candidate and keep their named runtime
triggers in the instructions. After the source body, add loading
guidance from declared skill dependencies that the host header does not express. List required
skills and conditional skills separately, preserving declaration order and each condition. For
an explicit entry root, emit the selected Fragment body as `AGENTS.md` for Codex or `CLAUDE.md`
for Claude.

### Deliver skill resources

For a short `resources/<path>` declaration, use `references/<path>` under the installed skill
directory. For an explicit mapping, use its declared skill-relative destination and executable
bit. Resolve local bundle paths through the native artifact interface and read the bytes from
the contained source file. This resource read copies opaque bytes, including any Markdown
frontmatter. A copied `Guidance` concept therefore retains its `type: Guidance` header. Use
normal file mode for resources unless the mapping declares executable mode. Never execute a resource.
Source provenance in `sources` contributes no files or runtime instructions.

For shared guidance, declare a resource mapping with a Markdown `source` slot and
`shared: true`. The shared form takes neither `destination` nor `executable`. Use
`{{resource:resources/<path>.md}}` in the skill body where the renderer should supply the
runtime reference. The renderer rejects undeclared markers and shared declarations without a
corresponding marker. It resolves each source from the effective configuration, including project
replacements. The declaration remains a logical dependency of every consuming skill.

In historical repository renders, each shared resource was delivered once per selected host. Its
path was under a renderer-owned shared resource directory in `.agents/` for Codex or `.claude/`
for Claude Code. The file retained the rest of its logical slot after `resources/`. Use its logical
resource slot to locate the delivered file and supply a relative Markdown reference from each
consuming skill. Resolve the effective asset bundle and each replacement during rendering.
Installed skills resolve the delivered file from their own location. Ordinary consumers need
only their own catalog registrations. A renderer uses its selected source catalog when composing
an editable harness.

In the former marketplace assembly, the packager invoked the standalone renderer on its staged
starter with `--plugin`.
The renderer points each skill to the effective file under the plugin's existing `harness-src/`
tree with a relative Markdown link, such as
`../../harness-src/resources/procedures/split-repository-example.md`. Preflight rejects targets
outside that tree. The packager places the rendered skills at `skills/<skill>/SKILL.md` for both
hosts. The plugin resolves the same packaged source from each skill without requiring the
consumer's catalog to register the package. The resource locator supports reuse within a
session. Actual retrieval depends on the host, available context, and the assignment.

## Trace source impact

For a change to a canonical Centimane source, start with its exact logical slot or resource source
path. Use native OKF metadata selectors to find candidate consumers in the selected asset bundle,
then confirm the relevant fields in their declarations. For an include, inspect roles and skills.
For a skill, check required and conditional dependencies and record the conditions. For a resource,
inspect both string declarations and mappings, including the resolved destination or shared
reference. Follow affected dependencies through their role and skill consumers.

```sh
okf --bundle-id harness.assets search --full-scan \
  --facet-filter 'includes[] = "fragments/authority"' --columns '$id'
```

The query returned 21 direct consumers in the bundle examined during the OKF 0.6.11 review.
Ordinary backlinks cover declared knowledge relationships and references. Slot fields, package
selections and resource mappings require inspection of the declarations and relevant build
inputs. Sync uses the shared procedure for the scoped trace.
[Trace change impact](../../../package/harness-src/resources/procedures/trace-change-impact.md) ·
[Source impact agreement](../../architecture/assets/inspection.md#source-impact)

To establish generated effects, compare fresh marketplace candidates built from identified
before and after sources. Check additions, removals, bytes and executable modes for the selected
host outputs and shared package paths. A transitive dependency can exist with identical output
bytes. Record missing inputs or baselines as limits on the affected observation. Use the selected
host when discovery or use matters.
[Local marketplace build](local-marketplace-build.md#composition-and-validation)

The former renderer supported project replacements. In an isolated two-host fixture, an edit
to the shared authority fragment left all 102 rendered paths identical when the fixture selected
a replacement. Forty-eight outputs contained the replacement. With the shared fragment selected,
48 outputs contained the changed shared text. This established masking in that fixture. The
maintained marketplace build uses the canonical package inputs.
[Marketplace composition boundary](local-marketplace-build.md#composition-and-validation)

The standalone source impact report is deferred. Reconsider it when repeated maintenance shows a
costly or error-prone trace or comparison on the maintained package path. Compare the same edges,
triggers, destinations, output changes and unknowns against the direct workflow, including manual
decisions and underlying invocations.

## Apply project contributions

A project adds a local Skill or selects a replacement through its own Centimane configuration. The
effective role can declare a required or conditional skill dependency where appropriate for the
assignment. Use the project’s catalog to register and select its technology knowledge bundle.
The actor reads that bundle’s applicable guidance and definitions under the assignment’s existing
authority. Host discovery checks whether the effective role and skill are available, and a
representative task checks whether their use changed a consequential choice or check.
[Project contribution criterion](../../capabilities/knowledge/criteria/project-contributions-in-use.md)

### Observed project contribution

A selected Claude Code run used the rendered project skill and read the receiver contract in a
separately registered bundle through native OKF before editing the CSV export. The resulting CLI
preserved the default output bytes and used the receiver’s encoding for the new opt-in field. The
same check rejected the generic serializer. The assignment used the existing Builder authority and
shared sources from the former renderer. The observation covers this Claude Code configuration and
assignment.

## Serialize native outputs

| Output | Codex repository | Claude Code repository |
| --- | --- | --- |
| Skill | `.agents/skills/<skill>/SKILL.md` | `.claude/skills/<skill>/SKILL.md` |
| Agent | `.codex/agents/<agent-id>.toml` | `.claude/agents/<agent-id>.md` |
| Entry selected explicitly | `AGENTS.md` | `CLAUDE.md` |

For each `SKILL.md`, write YAML frontmatter with the skill slot slug as `name` and its
`description`, then the composed Markdown instructions. Keep copied references under the skill's
directory. For example, `skills/survey` becomes the native `survey` skill in each host. Its
`resources/procedures/semantic-audit.md` appears as `references/procedures/semantic-audit.md`
in each host's `survey` directory.
[Codex skills](https://learn.chatgpt.com/docs/build-skills) ·
[Claude Code skills](https://code.claude.com/docs/en/skills).

For Codex, serialize the agent ID as `name`, the selected description, the resolved `model`
and `model_reasoning_effort`, and the composed role instructions as `developer_instructions`.
Use a TOML serializer that preserves the parsed instruction string, with multiline strings where
suitable. Package the role's required and conditional skills, and include a short dependency list
and loading guidance in the instructions. Codex inherits skills from the parent. The renderer
retains every role include in `developer_instructions` and emits no preload list for Codex.
[Codex custom agent schema](https://learn.chatgpt.com/docs/agent-configuration/subagents#custom-agent-file-schema).

When the model reads a core skill that shares the role's fragments, the dispatch carries the
fragments in both the agent instructions and the tool output. Centimane keeps them in the agent
instructions so they are available before any skill read, which depends on the model's choice. In
Codex CLI 0.172.0, three fresh dispatches without forked history each of `explorer`, `builder-fast`,
and `advisor` read their core skill on demand. The `explorer` and `builder-fast` rollouts showed the
authority and evidence markers in one developer message and in the core skill's tool output. The
`advisor` control showed zero markers. This evidence is limited to the CLI's rollout records, with
raw model requests unavailable for inspection.

For Claude Code, serialize YAML frontmatter with `name`, `description`, `model`, `effort`, and
`skills` for the role's directly declared required skill slugs. Follow the frontmatter with the
composed role body. Omit an empty preload list. Package conditional skills without including
them in that list. Preserve the role's and skills' guidance for loading on demand. The Claude Code
preload limit is enforced by render preflight, which rejects agent lists with more than 32 distinct
skill names. Native preload still depends on the skills being available and enabled in that host.
Omit from the Claude Code agent body any fragment included by a directly preloaded skill. The
preloaded skill carries the fragment. Includes unique to the role stay in the agent body.
[Claude Code subagent frontmatter](https://code.claude.com/docs/en/sub-agents#frontmatter-reference) ·
[Claude Code preload behavior](https://code.claude.com/docs/en/sub-agents#preload-skills-into-subagents).

For the canonical [Advisor role](../../architecture/coordination/role-authority.md#advisor-requests),
both hosts carry the read-only instructions and the same interaction limits in the composed role
and Advise skill.

Codex keeps shell access for native OKF reads. Centimane emits no tool list or sandbox setting for Codex
custom agents. They inherit the parent's sandbox and approval policy, so read-only behavior is
advisory and relies on role instructions. In one owner probe on Codex CLI 0.171.0, a spawned custom
agent inherited its parent's workspace-write sandbox despite a `sandbox_mode` of `read-only` in the
agent definition.
[Codex custom agent schema](https://learn.chatgpt.com/docs/agent-configuration/subagents#custom-agent-file-schema).

For each Claude Code agent whose effective `read_only` is `true`, emit a `tools` allowlist
containing `Read`, `Glob`, `Grep`, and `Bash`. The bundled Advisor, Explorer, and Surveyor
definitions enable this allowlist. Omit `permissionMode` so subagents inherit the session's
permission mode. Bash can run native OKF and can write when effective permissions allow it. The
role instructions govern which Bash commands the subagent may use.
[Claude Code permission modes](https://code.claude.com/docs/en/sub-agents#permission-modes).

On either host, working-tree OKF queries can create a transaction lock. For committed knowledge,
Advise uses native OKF with the selected bundle and a local Git revision. It reads selected evidence
at that revision, using Git to read committed files if OKF cannot open them. For uncommitted
knowledge, Advise reads the current files directly.

These examples show the native representations for `builder-balanced` with a shortened role
body. A real render includes the full composed instructions. The Codex path is
`.codex/agents/builder-balanced.toml`:

```toml
name = "builder-balanced"
description = "Write code and tests for the assigned change; Centimane source assets, generated host files and configuration when the assignment names them."
model = "gpt-6.2-sol"
model_reasoning_effort = "medium"
developer_instructions = """
Your canonical fixed role is Builder. Load the build skill for your assignment.
"""
```

The Claude Code path is `.claude/agents/builder-balanced.md`:

```yaml
---
name: builder-balanced
description: >-
  Write code and tests for the assigned change; Centimane source assets, generated host files and
  configuration when the assignment names them.
model: claude-sonnet-5-5
effort: medium
skills:
  - build
---

Your canonical fixed role is Builder.
```

The renderer emits native agent and skill fields from these allowlists. Source-only fields such
as `type`, `includes`, and `sources` have no native agent or skill header representation. It writes
one candidate per destination. Several agents may use the same role and share the same skill files
and resources in a host. Emit each effective skill once per selected host. Reject distinct outputs
that collide at the same destination, including filesystem aliases and file-directory conflicts.
No role variant changes canonical authority or host permissions.

## Rendered candidate

The candidate contains repository-relative paths, exact bytes, and applicable executable modes.
Validate configuration, source types and dependencies, bindings, serialization, and destination
containment before writing. Identical stable inputs and selections produce the same candidate. Write
its files in path order.

<a id="proposed-repository-render-command"></a>

## Repository render command

Preflight resolves the format 2 configuration and catalog, composes the complete candidate in
memory, and checks destination containment and path collisions using the scratch filesystem's
name comparison rules. The writer uses directory-relative operations and exclusive creation.
The full candidate lets the Builder select authorized checkout updates after rendering and carry
the required dependencies with them.
[Centimane render command contract](../../architecture/assets/render-command.md) ·
[Selected output update walkthrough](selected-host-output-updates.md#command-walkthrough)

### Implementation and checks

The command owner starts at `parse_invocation` and `preflight` in `cli/src/main.rs`.
Configuration and source resolution supply the typed assets and host bindings. The composition
owner starts at `Candidate::compose`, which produces the repository-relative file map consumed
by `write_candidate`. Write only after preflight succeeds. The scratch owner uses
`Directory::create_dir`, `Directory::write_file` and `Directory::verify_path` in
`cli/src/scratch.rs` to retain the destination boundary across the handoff.

Run `cargo test --locked --manifest-path cli/Cargo.toml --test render`. For command changes start
with `cli_help_version_and_usage_without_configuration`. For composition changes start with
`renders_native_hosts_reproducibly_from_outside_checkout`. For scratch identity changes include
`protects_a_scratch_parent_replaced_during_native_okf_reads`. The integration check reverses host
order and compares file paths, bytes, and modes from both renders. It also compares the checkout
before and after. A candidate assembled using the invocation directory's catalog, or a writer
that recreates a replaced scratch parent, fails the corresponding public command test.

After an authorized edit to the Survey skill, use the root configuration to generate a candidate for
both hosts.

```sh
repo=$(git rev-parse --show-toplevel)
scratch=$(mktemp -d)
candidate="$scratch/candidate"
cargo run --manifest-path "$repo/cli/Cargo.toml" -- \
  render --config "$repo/harness.yaml" --host codex --host claude --output "$candidate"
```

Continue only on exit `0`. This example leaves out `--entry` because the correction concerns a
skill. The scratch preview includes the generated and explicit agents from the root configuration.
Apply only the assigned Survey files through the selected output workflow.

## Acceptance scenarios

- Render with this catalog and the root configuration from outside the repository. Confirm that
  the renderer selects `harness.assets`. A mis-typed slot or a missing bundle fails without output.
- Parse both native agent formats from that render. Compare the Builder and Surveyor IDs with
  their advertised tiers. Verify that the variants share
  canonical instructions and dependencies, with one `build/SKILL.md` and one copy of each
  file-delivered Build resource per host. Check that `architect` is unsuffixed and uses the shared
  `balanced` binding. Verify that `advisor` has its configured bindings and carries the read-only
  instructions and single clarification limit in each host. Check that Claude Code omits
  `permissionMode` and that its `tools` allowlist applies to Advisor, Explorer, and all Surveyor
  variants.
- Compare the role includes in generated Codex and Claude Code agents. Check that fragments shared
  with a directly preloaded skill appear in the Codex agent and the Claude Code `SKILL.md`, and are
  omitted from the Claude Code agent. Check that role-only includes appear in both agent files.
- Discover a role with both tier fields absent, a singleton whose tier is disabled, and a
  multi-tier role with no enabled tiers. Verify those roles supply no implicit agents. In a
  separate fixture, override a singleton with an explicit declaration for the same ID and
  role, using literal pairs. Verify the explicit agent renders when the replaced tier has no
  host pairs. Then map the tier and change the explicit ID. Verify that the singleton and
  the explicitly named agent both render.
- In a fixture listing only Builder and enabling only `balanced`, verify expansion produces only
  `builder-balanced`. In a fixture with `roles: []` and no `tiers` list, verify a literal-bound
  agent renders. Replace the empty list with an explicit request to expand Builder and check that
  preflight fails before output writes.
- Compare two successful renders for path, byte, and mode equality. With one host selected,
  only its files appear. Verify entries are absent by default and included with `--entry`.
- Add a project tier such as `routine-review` to the fixture and map it in each host. Resolve it
  for an explicit agent whose role has no advertised tier limit. Compare the native fields with
  the two configured literals.
- Check missing host pairs, undefined tiers, duplicate YAML keys, unknown keys, missing dependencies,
  escaping paths, and collisions between generated names or between a generated name and an explicit
  ID. Each fails before output writes. Force a scratch write failure and check that it produces no
  success path and leaves the checkout untouched.
- For adoption, observe discovery, the role and effective model settings in fresh host sessions.
  Record gaps when host policy, account access, or fallback changes what actually ran.
