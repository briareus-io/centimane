---
type: TechnicalDesign
title: Renderer configuration and agent bindings
description: >-
  Format 2 design for expanding project tiers into native agents and configuring named
  exceptions.
refinement: Sketched
realizes:
- /architecture/assets/composition
- /architecture/options/model-selection/configured-bindings
status: draft
---

# Renderer configuration and agent bindings

Format 2 selects an OKF source bundle and defines which native agents the renderer generates.
The renderer discovers roles and uses their frontmatter to generate agents. Projects declare
individual agents for specific dispatch names or bindings. The root `harness.yaml` configures this
checkout and `package/harness.yaml` configures the distribution. Both use format 2 and select
`harness.assets` from the adjacent catalog. See [repository rendering](assets-and-hosts.md) for
source resolution.

This design records the former Format 2 renderer and its tier-expansion rules. The marketplace
uses target-owned guidance and the maintained package inputs described in
[Native role identity and migration](guidance-selected-model-selection.md#native-role-identity-and-migration).
[Model selection from guidance](guidance-selected-model-selection.md) ·
[Local marketplace build](local-marketplace-build.md)

## Configuration shape

| Field | Format 2 meaning |
| --- | --- |
| `format` | Required integer `2`. |
| `source` | Required mapping with one `bundle` key, the exact ID of a locally registered OKF bundle in the selected catalog. |
| `hosts` | Required nonempty mapping with keys `codex` and/or `claude`. Each host requires `layout: repository` and may declare `entry` and `bindings`. |
| `hosts.<host>.entry` | Optional `fragments/<slug>` slot to use for the host's entry file when requested. |
| `tiers` | Optional list of distinct project-enabled tier slugs. Omission or an empty list enables no named tiers. |
| `hosts.<host>.bindings` | Optional mapping from project-enabled tier slugs to literal model and effort pairs. Omission means an empty map. |
| `roles` | Optional list of distinct `roles/<slug>` slots to expand across their enabled tiers. Omit to discover effective role slots. Set `roles: []` to use explicit agents only. |
| `agents` | Optional mapping from exact native agent ID to an explicit declaration. Each declaration requires `role` and `binding` and may set `description`. |
| `additions`, `replacements` | Optional maps from asset slots to explicit file or concept source locators. Resolve files relative to the configuration directory and concept locators through the selected catalog. |

The resolved configuration must produce at least one agent. A slug matches
`^[a-z][a-z0-9]*(-[a-z0-9]+)*$`. A native agent ID uses that shape and becomes both the
file stem and host dispatch `name` verbatim. Every agent uses its canonical role's
instructions, authority, and declared dependencies. An explicit agent's optional one-line
`description` supplies a routing hint. Otherwise use the canonical role description. The renderer
assembles agent definitions.
The [dispatch agreement](../../architecture/coordination/workflow.md#select-an-agent-for-dispatch)
owns how the dispatcher selects an agent by ID for the assignment.

## Expand selected roles

The configuration's `tiers` list enables named tiers for the project. When `roles` is omitted,
discover all effective `roles/<slug>` slots after resolving additions and replacements. Each
discovered role supplies agents according to its frontmatter.

- A nonempty `Role.tiers` takes precedence over `Role.tier`. Generate one agent named
  `<role-slug>-<tier>` for each advertised tier enabled by the project. For example, enabling
  only `balanced` generates `builder-balanced` when Builder advertises `fast`, `balanced`,
  and `deep`. An empty intersection generates zero agents for the role.
- With absent or empty `Role.tiers` and a project-enabled `Role.tier`, generate one agent named
  `<role-slug>` using that tier. An explicit declaration replaces this agent when its ID
  is `<role-slug>` and its `role` names the same canonical role slot. An explicit declaration
  with a different ID adds a separate agent.
- With absent or empty `Role.tiers` and a missing or disabled `Role.tier`, the role is available
  through `agents`.

The [shipped asset ontology](../../../package/harness-src/ontology.yaml) lists `fast`, `balanced`,
and `deep` for the singleton `Role.tier` field. The renderer accepts any valid tier slug there if
the configuration enables it and supplies the necessary bindings. A custom singleton slug can
therefore render and still be reported by OKF lint against the shipped ontology.

When `roles` is present, expand only the listed slots. Each listed role requires a nonempty
`Role.tiers` and at least one project-enabled tier from that list. An empty `roles` list
selects no roles for expansion.

Each generated agent resolves its tier in every configured host's `bindings` map. Enabled tiers
may omit unused host pairs, including a singleton's unused default binding when its explicit
declaration supplies a different binding. A host binding key outside the project-enabled list is
an error.

## Resolve explicit agents

A literal binding has exactly two nonblank string fields, `model` and `effort`. An explicit
agent's `binding` accepts either of these shapes:

- A single project-enabled tier slug. Resolve that tier in each configured host's binding map.
- A map with exactly one key for every configured host. Each value is either a project-enabled
  tier slug resolved in that host's binding map or a literal pair for that host.

A named tier for an explicit agent must also appear in the canonical role's advertised list if that
list is nonempty. A role with no advertised tiers can use any enabled tier explicitly. An explicit
literal pair supplies an individual exception without expanding the advertised list or changing the
role. With no project-enabled tiers, every explicit agent must specify a literal pair for each host.

Reject unknown fields, duplicate YAML keys or list values, unconfigured host keys, unknown role
slots, undefined tier references, missing host pairs, invalid literals, and agent-name collisions
before writing the candidate. All resolved agent IDs must be distinct across generated and explicit
agents. Replacing a singleton removes its implicit ID before collision checking. Every tier
variant enters collision checking. The first adapters accept `low`, `medium`, `high`, `xhigh`,
and `max`.
The Codex adapter also accepts `ultra`. The renderer emits the configured model string as given,
with no substitution or probing of account access. Model and client support for an effort level
remains a native host check.
[Codex configuration reference](https://learn.chatgpt.com/docs/config-file/config-reference) ·
[Claude Code effort values](https://code.claude.com/docs/en/sub-agents#choose-an-effort-level).

## Example

The root `harness.yaml` defines the checkout's host tier mappings and both entry replacements.
With `roles` omitted, the renderer discovers Builder and Surveyor and generates
`builder-fast`, `builder-balanced`, `builder-deep`, `surveyor-fast`, and `surveyor-balanced`.
Ordinary roles with a single enabled `tier` keep their unsuffixed names. The explicit
`advisor` supplies the binding for the same role and ID.

The distribution uses the canonical entry fragments and discovers `advisor` with the role's
`balanced` tier. The Claude `deep` tier uses `claude-opus-5-5` with `medium` effort in the
distribution and `high` effort in the checkout.

OpenAI lists `gpt-6.2-astra` and its medium effort option. Claude Code resolves `fable` through
its provider and account context, and that alias may move across model versions. Rendering a
binding establishes the requested setting. Observe the effective model and effort in a fresh
host session before reporting that the agent ran with them.
[OpenAI model catalog](https://developers.openai.com/api/docs/models) ·
[Claude Code model configuration](https://code.claude.com/docs/en/model-config).

## Inspect effective bindings

Use operation `effective-host-bindings` in the prototype exchange. Supply one `scope` entry with
`config` and optional `host`, and optionally `input.agent_id`. Omit `host` to list bindings
across that configuration's configured hosts. Identify the config and host for each examined
selection in the coverage. Accept `input.observations` entries with unique `id`, `agent_id`,
an evidence `source`, `kind` (`definition` or `session`), and any observed `role`, `model`
and `effort`. The observation's `host` may be omitted if the scope selects exactly one host,
including a configuration with one configured host. Associate an explicit observation host only
when that host is in scope. Use the same rule for the inventory and assignment override. Supply an observed
alias-to-runtime-model mapping when needed to compare identities. An optional `input.inventory`
supplies discovered `agent_ids`, evidence `source` and Boolean `complete` for the selected host
and configuration. An assignment override carries the `agent_id`, expected model and effort, and
its authorization reference in `input.override`.

Return `result.agents` keyed by host and native ID with `role`, `configured` model and effort,
and `binding_source` from the implicit tier or explicit declaration. An authorized assignment
override changes `expected` values only. Add `discovery` (`present`, `absent`, or `unobserved`)
and `comparisons`, keyed by observation and field. Each field supplies a `match`, `mismatch`,
or `unobserved` finding and its evidence or reason. Preserve unavailable fields with their
reasons, including an alias whose resolution is unavailable. When an observation or inventory
cannot be associated with a host, report the evidence locator and reason in
`result.unattributed_evidence`. The affected host comparisons remain unobserved. An observation's
model name or absence of an agent from another host does not establish its host. Reject an
override that cannot identify the selected assignment's host, agent or stated authorization source.

Start at `Config::resolve_agents` and `Agent` in `cli/src/config.rs`. The resolution owner
keeps binding origin beside the resolved values as it expands tiers and applies explicit
declarations. Reuse the effective asset input from `assets::load` and pass configured selections
to the comparison owner. The comparison consumes explicit observations without invoking
the host. Reuse the format 2 fixture and `resolves_only_enabled_tiers_or_explicit_agents` in
`cli/tests/render.rs` for the configuration and serialization boundary.

Compare this report with the existing render inspection and host observation workflow. Exercise a
tier binding, explicit per-host binding, observed mismatch, omitted observed effort, a missing
definition in a complete inventory and an incomplete inventory. Include a model alias without
verified resolution. Check that the report exposes each missing or conflicting observation and
that it leaves configuration and host files unchanged. Evaluate reuse in adoption and dispatch
when authoritative observations are supplied by those workflows. Compare the number of manual
lookups and comparisons against the same outcome with current tools.
If adopted, use a configured-only selection without a host for the flag and JSON equivalence check.
Exercise the observed mismatch and unavailable effort through the JSON input in both output formats.
[Effective host bindings agreement](../../architecture/assets/inspection.md#effective-host-bindings) ·
[Public input and output checks](cli.md#equivalent-inputs-and-reports)

Use `builder-balanced` in the existing two-host render fixture. For Codex the configured pair is
`gpt-6.2-sol` and `medium`, and for Claude it is `claude-sonnet-5-5` and `medium`.
With no host selected, expect both configured bindings. Supply a session observation with explicit
host `codex`, role Builder, this configured model, and no effort. Expect
matching role and model, with effort unobserved even though the configured value is known. In a
separate request supply a complete inventory excluding `builder-balanced` and expect absent
discovery for its identified host. Mark the inventory incomplete and expect unobserved discovery.
Omit the observation's host while both hosts are in scope and expect unattributed evidence.
Copying the configured
effort into observed facts, or reporting a discovery absence from a partial list, fails the fixture.

## Format 1 migration

When migrating a configuration that uses the
[format 1 schema](../../architecture/knowledge-model/schemas/harness-config.schema.yaml), start with
a copy. Select the bundle registered for the source directory and preserve entry slots, source
overrides, project tiers and host tier mappings. Discovery preserves an unsuffixed ID and binding
when the canonical role has only one enabled `tier`. When a role advertises `tiers`, retain a
previously installed unsuffixed ID explicitly if an existing caller still uses it. Declare custom
names and differing bindings under `agents`, using per-host bindings where needed. If a legacy named
tier falls outside a role's advertised list, preserve the binding as a literal pair for each host.

Format 2 exports each declared agent on all configured hosts. For a profile previously present
on one host only, decide whether to add a counterpart or leave it out of the shared configuration.
Use `roles: []` for an explicit-only comparison that reproduces a fixed legacy agent set. Include
`--entry` when comparing the repository entry files. Update relevant dispatch instructions and
callers before removing a compatibility name. Format 1 requires `Role.tier` on the roles it
selects. Keep installed outputs in place until the rendered candidate is ready for authorized
updates. Migration is an explicit operation.
