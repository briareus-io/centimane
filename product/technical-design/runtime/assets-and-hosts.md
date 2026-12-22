---
type: TechnicalDesign
title: Centimane assets and host deployment
description: >-
  Typed asset acquisition, resource delivery and native role and skill composition for
  the shared marketplace.
refinement: Sketched
realizes:
- /architecture/assets/composition
- /architecture/assets/inspection
status: draft
---
# Centimane assets and host deployment

The [local marketplace build](local-marketplace-build.md) composes the canonical asset bundle and
delivers a shared marketplace tree. The [distribution design](harness-distribution.md) owns
installation and release. This design owns the mapping from typed assets to shipped native
definitions and resource files.

## Resolve the source bundle

Read the maintained Format 2 profile at `package/harness.yaml`. It contains `format: 2`, a
`source.bundle` identifying a local registered bundle, and `hosts` with both `codex` and `claude`.
Each host specifies `layout: repository` and an entry fragment slot. The adjacent package catalog
resolves the asset bundle. The repository's own entry files are maintained in Git, separately from
generated marketplace outputs. The build rejects unrecognized configuration fields and host layouts.
No model, effort, role variant or project overlay selection belongs to the package profile.

The package contains a coherent copy of its canonical asset inputs. The packager checks the source
lock and interrupted operations before snapshotting and verifies input consistency. A separate
scratch copy supplies native OKF reads so transaction artifacts created during reads cannot enter
the shipped bundle. The build resolves the exact selected catalog registration, validates the
complete content and parses source frontmatter strictly. From the maintainer checkout, inspect the
sources with native OKF.

```sh
okf --bundle-id harness.assets bundle validate
okf --bundle-id harness.assets validate --profile bundle
okf --bundle-id harness.assets lint
okf --bundle-id harness.assets show roles/builder
```

## Compose typed assets

The [asset ontology](../../../package/harness-src/ontology.yaml) declares the source fields and
logical namespaces. The packager validates source types and raw YAML, including duplicate keys,
and requires nonempty bodies and the applicable metadata.

| Source type | Composition |
| --- | --- |
| `Role` at `roles/<slug>` | Canonical role identity matches the slot slug. Read the description, body, ordered includes, required skills, conditional skills and optional Boolean read_only. |
| `Skill` at `skills/<slug>` | Use the slug and description for host metadata. Compose fragments and body, skill dependencies and declared resources. |
| `Fragment` at `fragments/<slug>` | Literal Markdown body. Reject dependencies or resource mappings. |

An omitted `read_only` is true for Advisor and false for other roles. Concatenate included
fragment bodies in declaration order and the source body with blank lines between the parts,
using LF and a final newline. Apply the host-specific preload rules below. Render declared
required and conditional dependencies as applicable loading guidance, preserving the condition.
Package dependency skills separately. Reject missing or wrong-type dependencies and cycles.
Validate canonical roles and detect destination collisions, including file-directory conflicts.

### Deliver skill resources

A skill declares each resource by its logical slot `resources/<path>` in the asset bundle. The
maintained build delivers it in one of three forms. Delivered paths are relative to the plugin
root, and both hosts load the same plugin tree.

| Declaration | Delivered path | How the skill reaches it |
| --- | --- | --- |
| String `resources/<path>` | `skills/<skill>/references/<path>` | The skill names the delivered path relative to its directory. |
| Mapping with `destination` and optional `executable` | `skills/<skill>/<destination>` | The skill names the delivered path relative to its directory. |
| Mapping with `shared: true`, Markdown only | `resources/<path>`, once per package | A `{{resource:resources/<path>}}` marker, optionally with a `#<anchor>` fragment. |

Read the bytes from the contained source file through the native artifact interface. A Markdown
resource (`.md`) that the asset bundle reads as an OKF concept ships without its frontmatter. Remove
the block from the opening `---` line through the closing `---` line and the blank lines that
follow it. Keep the remaining bytes, including headings, anchors, links and the final newline. A
copied `Guidance` concept therefore starts at its body heading and has no `type: Guidance` header.
Markdown without a frontmatter block, YAML, scripts and other files ship byte for byte. The result
depends only on the source, so a resource that one skill copies and another shares ships the same
body. Use normal file mode unless the mapping declares executable mode. Never execute a resource.
Source provenance in a skill's `sources` contributes no files or runtime instructions.

Fail the build before it writes outputs when a Markdown resource opens with a `---` line but its
header does not parse as a YAML mapping with a nonblank `type`, or when only whitespace remains
after removing the header. An ordinary Markdown resource therefore cannot open with a thematic
break.

Stripping relocates the header; it does not discard it. The plugin ships the asset bundle unchanged
under `harness-src/`, so `harness-src/<slot>` keeps `type`, `title`, `description` and `sources`
for every delivered file. A shared copy keeps its slot path: `resources/<path>` comes from
`harness-src/resources/<path>`. A copied resource follows its declaration in the shipped skill
source `harness-src/skills/<skill>.md`. Delivered files carry no provenance marker.
`harness-src/` remains the package's registered asset bundle and a valid OKF bundle for the package
catalog, consumer catalogs that register it, and the Codex adoption helper. Session helpers that read
a procedure section from `harness-src/` select it by heading and are unaffected. Skills and copied
references link to the delivered copies, not into `harness-src/`. Stripping inside `harness-src/`
was rejected because it would invalidate the bundle that those registrations select.

#### Shared guidance

For shared guidance, declare a mapping with a Markdown `source` slot and `shared: true`. The
shared form takes neither `destination` nor `executable`. Deliver each shared resource once per
package at `resources/<path>` under the plugin root, stripped as above. The delivered tree holds
exactly the resources that at least one skill declares shared. A relative link in a delivered
shared resource must resolve to another delivered shared resource, and the build fails otherwise.
A shared resource contains no `{{resource:...}}` marker. The declaration remains a logical
dependency of every consuming skill.

Put `{{resource:resources/<path>.md}}` where the packager should supply the runtime reference. A
marker may appear in the skill body or in a Markdown resource that the same skill copies. Replace
it with a relative link from the delivered file: `../../resources/<path>` from
`skills/<skill>/SKILL.md`, and `../../../resources/<path>` from
`skills/<skill>/references/<doc>.md`. For example, a marker in the Refine body becomes
`[the shared guidance](../../resources/procedures/project-guidance.md)`. Reject a marker that names
no shared declaration of that skill.

Every shared declaration needs at least one marker in the skill body or in that skill's copied
Markdown resources. A marker can add a fragment to name a section, as in
`{{resource:resources/procedures/handoffs.md#keep-the-handoff-record-bounded}}`. The packager
matches the slot before the first `#` against the skill's shared declarations, counts the marker
toward that declaration and keeps the fragment in the link. A resource mapping carries no reading
condition; the skill states when to read each resource in its own text.

The fragment must name a heading anchor of the delivered shared file, after its header is
stripped. Otherwise the build fails before it writes outputs. Anchors follow the GitHub style. Take
each CommonMark heading's inline text, including code spans; link destinations, images and raw HTML
contribute nothing. Lowercase the text, keep letters, marks, numbers, connector punctuation and
`-`, turn each space into `-` and drop every other character. A repeated slug gains `-1`, `-2` and
so on in document order. The packager percent-decodes the fragment before matching it. For
example, ``## Use `okf show` & check (again)!`` has the anchor `use-okf-show--check-again`.

A fragment, when present, must be nonempty. A bare `#` fails the build before it writes outputs,
even when the delivered file has a heading whose slug is empty.

Installed skills resolve these links from their own location, so they resolve under the Claude Code
plugin root and the Codex cached plugin directory without a catalog registration. The resource
locator supports reuse within a session. Actual retrieval depends on the host, available context and
the assignment.

#### Skill-local references

A skill-local reference is a Markdown resource that one skill declares and the build copies into
that skill's directory. Existing references keep the string form and ship at `references/<path>`,
for example `references/procedures/refine.md`. For a reference at `references/<doc>.md`, author the
source under `resources/procedures/<skill>/<doc>.md` and declare an explicit mapping:

```yaml
resources:
- source: resources/procedures/explore/entry-points.md
  destination: references/entry-points.md
```

The source directory names the owning skill, so references from different skills cannot collide with
each other or with shared procedures. The skill names the reference by its delivered path and states
the condition for reading it. A copied reference resolves relative links from its delivered
location, and the build verifies them there. Link it only to files delivered into the same skill
directory, and reach shared guidance through a marker.

#### Delivery checks

Build the package from the maintained inputs and check these outcomes:

- Every `.md` under `plugins/centimane/resources/` and `plugins/centimane/skills/*/references/`
  equals its canonical file in `harness-src/` with the header and the following blank lines
  removed, apart from substituted markers. None opens with a frontmatter block.
- `plugins/centimane/harness-src/` matches the source bundle byte for byte, and native OKF validates
  it through the package catalog. YAML resources and helper scripts match their sources in bytes and
  executable mode.
- Every `SKILL.md` keeps its host header with `name` and `description`. Shared links target
  `../../resources/<path>`, and no skill or copied reference links into `harness-src/`.
- A mapping to `references/<doc>.md` ships at that path, stripped. A marker in a copied reference
  resolves to the shared copy. A marker with a fragment keeps the fragment in its delivered link
  and satisfies its declaration; repeated and Setext headings, code spans and punctuation yield
  the anchors of the slug rule.
- Separate fixtures fail before output writes: a header without `type`, a header-only concept, an
  undeclared marker, a shared declaration without a marker, a marker inside a shared resource,
  a shared resource linking to an undelivered file, a fragment naming no delivered heading and a bare
  `#` fragment.

The checks must reject a package that keeps the old links into `harness-src/` while also shipping
stripped copies. The agent would still read the header. They must also reject stripping that
changes a `SKILL.md` header, a YAML file or a script. In fresh Claude Code and Codex sessions with
the package installed from a local-directory marketplace, a skill's shared link and a skill-local
reference resolve from the loaded skill directory and show no frontmatter.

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

Ordinary backlinks cover declared knowledge relationships and references. Slot fields, package
selections and resource mappings require inspection of source declarations and the build inputs.
Compare before and after marketplace candidates by path, bytes and executable mode. A transitive
dependency can exist with identical output bytes. Use the selected host when discovery or use
matters.
[Source impact agreement](../../architecture/assets/inspection.md#source-impact) ·
[Trace change impact](../../../package/harness-src/resources/procedures/trace-change-impact.md)

## Apply project contributions

Projects register technology knowledge bundles using native OKF and add local skills at native
host-discoverable paths. A shared workflow learns about a project-specific consultation from the
target's enrolled guidance and skill declarations. Its agent uses the declaring skill and the
applicable governing rule within the existing assignment authority. A missing skill or unresolved
rule leaves the dependent decision open. A project can also use its own technology skill directly.
[Project guidance selection](project-guidance.md) ·
[Project contribution criterion](../../capabilities/knowledge/criteria/project-contributions-in-use.md)

A representative task needs to establish which project rule or technology definition the agent used
and its effect on the resulting choice or check. Package inspection establishes only the delivered
shared instructions and resources. Host discovery identifies which skills are available. A project
rule change uses the existing package.

## Serialize native outputs

Both hosts consume one shared skill tree. The packager emits the following paths relative to the
plugin root.

| Output | Path and fields |
| --- | --- |
| Skill | `skills/<slug>/SKILL.md` with YAML name and description and composed body. |
| Codex role | `project-roles/<slug>.toml` with name, description and developer_instructions. |
| Claude Code role | `agents/<slug>.md` with name, description, applicable tools and directly required qualified skills in YAML frontmatter, followed by the body. |

Omit model and effort from native roles. Each role has one definition per host. For Codex retain all
role fragments and include the loading guidance in the agent instructions since skills are inherited
from the parent and loaded on demand. The packager emits no Codex tool list or sandbox setting.
Read-only behavior relies on instructions under inherited permissions. The instructions remain
available before a skill read, at the cost of possible repetition when that skill shares a fragment.

Claude Code receives directly required skill names qualified by the package identity and preloads
them. The build rejects more than 32 required skills per role. Conditional skills are packaged and
loaded on demand. Omit from the Claude role body fragments included by directly preloaded skills and
keep role-only fragments. For read-only roles, emit the Read, Glob, Grep and Bash tool allowlist.
Advisor has only Read for its designated brief; the role limits its use to that file. Omit
permissionMode so the host's effective permissions govern tool effects. Bash can write when
permissions allow it, so the role instructions remain an authority boundary.

Both native formats preserve the parsed instruction text, quotes and Unicode. Source-only metadata
such as ontology fields and provenance remains in the shipped source bundle. The package build
parses generated headers and validates values before applying the candidate.
[Role authority](../../architecture/coordination/role-authority.md) ·
[Native role identity](guidance-selected-model-selection.md#native-role-identity)

## Implementation and checks

`scripts/package_render.py` owns source acquisition, validation, composition, resource delivery,
link verification and native serialization. The local marketplace build owns candidate assembly
and application. Exercise the public maintainer build and its Python tests, including the resource
delivery checks above. Use parsed native files to verify canonical role identities, dependencies,
preload qualification and exact instruction values. Native discovery, tool availability and
effective execution settings require fresh-host observations.
[Local marketplace validation](local-marketplace-build.md#composition-and-validation)
