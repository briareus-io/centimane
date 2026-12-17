---
type: TechnicalDesign
title: Discover and apply project guidance
description: Resolve and combine typed project guidance from explicitly selected consumer bundles.
refinement: Sketched
realizes:
- /architecture/coordination/skill-composition
status: draft
---

# Discover and apply project guidance

Shared workflows find the guidance that governs the target repository and current decision. The
[selection contract](../../architecture/coordination/skill-composition.md#select-project-guidance)
defines the discovery boundary. The [common discovery design](#common-discovery-design)
describes browsing for maintainers and agents. Ordinary shared workflows use the listing for
an [early lookup](#early-lookup-in-shared-workflows) of project-declared decisions. The
[consumer definition](#consumer-definition) and [structural checker](#invoke-the-structural-checker)
describe the delivered authoring check and lookup for known decisions. The authoring check
validates enrolled definitions and reports its checked scope.
[Guidance naming compatibility](#guidance-naming-compatibility) covers the schema update.
[Observed delivery](#observed-delivery) records the earlier repository-local Codex exercise and
the later discovery and early-lookup checks.

## Common discovery design

### Candidate lookup and exact reads

Browsing starts with a target and any known decision facts. A maintainer adding a previous-reader
check can find the shared `acceptance-check` consultation before authoring their first rule.
A Planner can use the same view to see a consultation declared by a project skill,
its declaring source and its enrolled candidates. Two rules with the same local ID stay separately
addressable through their owning bundle IDs, effective sources and versions. If one bundle is
unavailable, a reader can still navigate to a candidate from a readable bundle and see the coverage
gap. That incomplete view can guide an investigation. The affected workflow decision needs all
potentially governing sources resolved or an authorized fallback.
[No-key discovery criterion](../../capabilities/knowledge/criteria/applicable-project-guidance.md#discover-guidance-without-a-decision-key)

The delivered checker uses a target, one consulting skill and known keys for runtime lookup.
Its structural result is unusable for deciding defaults if validation is unresolved. The
[consultation results](#consultation-results) describe that interface. The same command offers a
keyless listing with the same validation and per-bundle coverage. Browsing and targeted lookup
keep separate coverage guarantees.
[Browse consultations and candidates](#browse-consultations-and-candidates)

A bundle can offer facets for a consultation, skill or role, affected path, or technology stack when
a consumer needs those distinctions. For example, a repository can offer a stack facet for checks
unique to one toolchain. With a known stack, retain unscoped rules and rules scoped to that stack.
With an unknown stack, retain potentially governing candidates and resolve the stack only where it
can change the decision. For a path facet that uses target-relative directories, test the file or
directory and its descendants. If a bundle supplies no facet, search that bundle's broader candidate
scope. Check explicit empty or invalid metadata under the bundle's own definition. Partial
examination or unavailable inputs leave coverage unresolved.

After shortlisting, the caller reads the full applicable rule and any inherited conditions.
Resolve each governing reference in its owning context and read its exact named section with
native `show --section` where specified. A failed exact read leaves the dependent choice open
unless the governing source permits a fallback. Discovery carries the source identity needed
by the next role. A Planning handoff can cite governing Product concepts using the selected
Planning bundle's normal link rules and assignment write scope.
[Resolve governing references](#resolve-governing-references) ·
[Assignments and handoffs](../../architecture/coordination/workflow.md#assignments-and-handoffs)

### Browse consultations and candidates

`centimane guidance list` is the documented entry point for discovery without a key. It is a
read-only form of the existing `guidance` command. It reuses the checker's catalog parsing,
effective root checks, scoped native census, strict header checks and decision vocabulary.
Native OKF remains the route for exact reads and for optional bundle-owned filters.

No native read lists the shared consultations, and the known-key checker can only confirm a skill
and key pair it is given. Its unresolved result also withholds healthy candidates. A native census
lists enrolled rules and project consultations without validating routing, and the reader must join
it with the shared vocabulary by hand. Without a listing, a fresh maintainer reached the shared
consultation only through a skill link and opened unrelated rule bodies on the way. The listing
closes these gaps within the existing executable.

```sh
centimane guidance list --target "$PWD"
centimane guidance list --target "$PWD" --decision acceptance-check --json
centimane guidance list --target "$PWD" --consumer build --consumer verify
centimane guidance list --target "$PWD" --omit-shared
```

#### Listing request

`--target` takes the absolute repository root, as for `check`. `--consumer` and `--decision` are
optional and repeatable here, and either can appear without the other. Repeated values of one
flag select any of them. Using both flags selects the consultations and rules that satisfy both.
A consumer filter keeps the consultations of that skill and the rules with a decision it consults
whose `skills` admit it. A decision filter keeps that key's consultations and the rules that list
it. `--expect-root` and `--json` keep their `check` meaning.

`--omit-shared` takes no value and leaves out the consultation rows whose `source` has
`kind: shared`. Everything else is unchanged: the bundle rows, project consultations, candidates,
instructions, findings, `status` and exit code. It names the rows left out rather than the project
rows kept, which is why it is not `--project-only`; that name would suggest that candidates or
bundles are filtered. It combines with each other flag without changing their meaning.
`--consumer` and `--decision` select rows as before and are validated against the full vocabulary,
so a shared consumer or key stays valid and an unknown one stays invalid, exit 2 in a complete
scope. They then drop the shared rows from the result, so `--omit-shared --decision
acceptance-check` lists that key's candidates and no consultation row. `--json` and `--expect-root`
apply as before. Repeating the flag is harmless.

With both flags, a rule is kept only when one requested consumer is admitted by the rule's
`skills` and consults one requested key that the rule lists. The match is pairwise, as in `check`,
so a rule that admits one requested skill and lists a different requested key that skill does not
consult is not kept. Candidate rules use the checker's vocabulary rule that Advise can request any
built-in key, so the Advise consumer keeps any rule that admits it and lists a requested built-in
key. A consultation row matches on its decision and on its own declared `skills`, which never
include Advise for a key that the table does not assign to it, so that wildcard does not widen
consultation rows.

A relative target or the same value given twice is an invalid invocation. So is a requested key or
skill that no declaration in a completely examined scope defines. When coverage is incomplete, the
listing reports an unknown requested key or skill as a finding instead, because an unexamined bundle
could declare it.

A target that is not an existing directory, such as a missing path or a file, is not an invalid
invocation, because the request is well formed and the world is unavailable. The listing reports
status `partial` with a finding coded `target`, no bundle rows, the shared consultations (unless
`--omit-shared` is given) and exit 1.
The checker treats the same input as `unresolved` with code `target` and exit 1. Only a relative
or duplicated `--target` is exit 2 for both commands.

#### Listing result

JSON mode writes one object with `status`, `target`, `bundles`, `consultations`, `candidates`,
`instructions` and `findings`. The listing delivers no rule bodies.

| Field | Rows |
| --- | --- |
| `bundles` | One row for each enrolled ID with `id`, `root`, `version` and `coverage`. Coverage is `complete`, `unavailable`, `incomplete` or `invalid`. An ID that could not be examined keeps its configured root and has a null version. |
| `consultations` | One row for each declared decision with `decision`, `skills`, `when`, `source` and `candidates`, the number of listed candidates with that key. |
| `candidates` | The `check` row fields `bundle`, `id`, `decisions`, `applies_when` and `paths`, with the rule's `skills`, `effect` and `rule_refs`. `decisions` lists every key on the rule. Absent optional fields are omitted. |
| `instructions` | The applicable native instructions, in the `check` row form. |
| `findings` | `code` and `message`, with `bundle` and `id` when known. A gap in coverage always names its bundle. |

Shared consultations appear, unless `--omit-shared` is given, for every target, including a
target without a catalog or guidance registration. They have zero candidates where none is
enrolled. Their `skills` are canonical skill IDs and `when` is the consultation point from the
[shared declaration](#consultation-declaration-and-terms). Their `source` has `kind: shared`, the
package-relative `resource` path `resources/procedures/project-guidance.md`, and the Centimane
`version` that supplied them. A project consultation has `kind: project` with the `bundle` and `id`
of its `SkillConsultations` concept, the declared host skill identity and a null `when`. The
declaring project skill documents its consultation point.

The `bundle` and `id` of a candidate or project consultation form its qualified identity. They
pass unchanged to `okf --catalog "$target/okf-catalog.yaml" --bundle-id "$bundle" show "$id"`.
The matching bundle row supplies the effective root and version. OKF 0.7.0 rejects joined
`bundle:/id` and `okf://` forms as the `show` argument, so keep the fields separate.

| Exit | Status | Meaning |
| --- | --- | --- |
| 0 | `unenrolled` | The target has no root catalog or no `guidance.*` registration. Shared consultations are listed with zero candidates unless `--omit-shared` is given. |
| 0 | `ready` | Every enrolled bundle was examined completely and validated. The candidates can be empty. |
| 1 | `partial` | An enrolled bundle is unavailable, incompletely examined or invalid, a root is unexplained, or the catalog is unreadable. Validated rows from readable bundles remain listed. Findings name each gap. |
| 2 | None | Invalid invocation. Standard error explains it and standard output has no result object. |

A concept with invalid routing metadata is omitted from the rows and reported with its bundle and
ID, and its bundle's coverage is `invalid`. The listing resolves governing references as the
authoring check does, so a `rule_refs` locator or heading that does not resolve omits that rule
and makes its bundle `invalid` with a `governing-reference` finding. A bundle's coverage keeps the
most severe state, so invalid never hides an unavailable or incomplete bundle. An effective root
that native OKF reports without an authorized expectation leaves the bundle `unavailable` with a
finding coded `root`. The row keeps the configured root and a null version.
An unreadable catalog leaves enrollment unknown, so
the result has no bundle rows and still lists shared consultations unless `--omit-shared` is
given. A complete result with zero
candidates exits 0 and is distinguishable from a partial result.

The human form reports the same outcome and scope. It gives a status line with the target and one
line for each bundle with its coverage. It groups consultations by decision with their skills,
source, candidate count and indented `when` text. Each candidate line has bundle and ID as
separate fields, then its decisions, skills and `applies_when`. Instructions and findings follow.
`centimane guidance --help` lists `check` and `list` with their synopses. `list --help` says that
shared consultations come from the installed Centimane vocabulary and gives the native exact-read
command.

With `--omit-shared`, JSON keeps `consultations` as an array of the project rows, empty when there
are none, and adds no field. The text form leaves out the shared groups and ends the consultation
section with the line `Shared consultations omitted`, so an omitted row is not read as absent.
On an `unenrolled` target, which makes no native call, the result is that status with empty
`consultations` and exit 0. On a `partial` listing the status, findings, exit 1 and the rows of
readable bundles are unchanged, and a target that is not a directory has no consultation rows.
Omission never changes a status, so it never turns a `partial` result into a usable one. `list
--help` says that the option omits only shared consultation rows, that they remain known from the
shared procedure, and that candidates and findings are unaffected.

#### Authority and freshness

A listing is a navigation and authoring aid. It grants no default and does not replace the
known-key consultation. A workflow decision still uses `check` with its consulting skill and
imminent keys, whose `unresolved` outcome clears candidates. A reader can use a partial listing to
investigate a candidate from a healthy bundle and to continue independent work. A `ready` listing
establishes the authoring check's structural validation for the listed scope at that time. Like
the checker, the listing keeps no cache and reflects working-tree edits when it is run again.
Shared workflows run it early under the same limits.
[Early lookup in shared workflows](#early-lookup-in-shared-workflows)

The listing reports only the starter routing fields. It neither applies nor reports bundle-defined
facets. To narrow by a facet, run a native search over every enrolled ID with an explicit guard that
also admits rules without the field. Check the scope line for unavailable IDs. A bundle without the
facet then contributes its broader candidate set. The candidates still need the listing or check for
validation.

```sh
okf --catalog "$target/okf-catalog.yaml" --bundle-id guidance.exporter \
  --scope-bundle guidance.team --guidance off search --full-scan --type GuidanceRule \
  --field decisions=acceptance-check --facet-filter 'stack absent OR stack = "rust"' \
  --project '$bundle' --project '$id' --project decisions --project stack
```

Without Centimane, the native catalog, an unfiltered projected census, a `SkillConsultations`
search and the installed procedure table give a navigable view. That view validates no routing.
Within an enrolled scope it cannot establish a default.
[Invoke the structural checker](#invoke-the-structural-checker)

#### Reusable code and cost

The listing and checker share their parsing, vocabulary and native handling. A maintainer extending
either starts from these anchors.

| Anchor | Role |
| --- | --- |
| `rules::parse_table` in `cli/src/guidance/rules.rs` | Parses the embedded decision table with the grammar the package build enforces. |
| `Vocabulary` in `cli/src/guidance/rules.rs` | Holds shared and project-declared keys and answers whether a skill consults a key, including the Advise and `external-source` rules. |
| `cli/src/guidance/list.rs` | The `list` request, scan, coverage merge and human and JSON output. |
| `cli/src/guidance.rs` and `cli/tests/guidance.rs` | The checker, its native stream handling and the integration scenarios for both commands. |

Native calls are batched across the healthy bundles for context, lint and census. A per-bundle
fallback call occurs only when a failure cannot be attributed to a bundle, so a failed bundle is
named without discarding the others. The checker adds one such probe on its failure path, when
native OKF rejects the batch without a scope record, for example for a missing primary bundle.
Neither command makes extra calls on a fully healthy scope. A fixture with a few bundles used six
native calls and about 7.6 KB of JSON for a keyless listing. An unvalidated native browse used three
calls and about 31 KB. These figures show the order of cost on one host and fixture.

#### Repository state

Discovery and consultation leave tracked files, the Git index, HEAD, refs, bundle content and
Planning records unchanged, and they leave no pending native transaction. OKF 0.7.0 creates an
empty `.okf-transaction.lock` mutex in each examined bundle root, even for a read. That stable
operational file is outside this guarantee. A `.okf-transaction/` journal or any other new file
counts as a change. The lock file stays outside the guarantee whether or not the target ignores
it. Adopt adds `.okf-transaction.lock` to the target's `.gitignore` during an owner-approved setup,
so an ordinary `git status` stays clean after discovery.
[Adoption setup](harness-distribution.md#marketplace-installation)

### Evaluated scenario-table design

A scenario table and listing fallback for skills, which had replaced an earlier skill-menu
proposal, was evaluated against the current skill text and not adopted. The owner kept the current
skill text. The [listing](#browse-consultations-and-candidates), the
[structural check](#invoke-the-structural-checker) and the
[early lookup](#early-lookup-in-shared-workflows) keep their contracts.

### Consultation declaration and terms

The decision table in the installed project-guidance procedure is the one maintained declaration
of shared consultations. Each row gives the decision key, the canonical IDs of the consulting
skills and when they consult. The `include_str!` in `cli/src/guidance/rules.rs` embeds the entire
`package/harness-src/resources/procedures/project-guidance.md` file in the executable at build time.
The executable derives its built-in vocabulary and the `when` text of shared listing rows from
the table. The checker, the listing and the delivered procedure therefore agree for one build.
The CLI tests reject a malformed row, an unknown skill ID or a repeated key. At run time the
executable checks only that a table skill is a valid slug. It validates the IDs against the package's
skill files in its tests and in the package build, so a build that names an unknown skill fails before
release and an installed executable need not carry the package skill list. The checker code keeps
two rules that the table does not encode. Advise can request any built-in key on an advice
assignment, and a declared project skill can consult `external-source`.
[Workflow integration](#workflow-integration) ·
[Resource delivery](assets-and-hosts.md#deliver-skill-resources)

No resource is generated. A structured source with a rendering step would add a format, a
renderer and a check for one table that the executable can read directly. Each consuming skill
keeps its authored consultation sentence at the point where it consults. A change to a key or its
skills updates the table, the affected skill sentences and the
[Product workflow table](#workflow-integration) together. Build and Verify can share an acceptance
decision with different timing while reading the same owning rule. Keep project-specific decisions
in the `SkillConsultations` concepts of the project skills that use them.

The whole procedure is a build input. A prose change can change the executable bytes while
preserving the parsed vocabulary and behavior. Release installation selects the executable and
package from the same revision. For a candidate check, establish which executable the intended
shell or host resolves through PATH, compare it with the selected build artifact, and record
the observed behavior separately. Version output can be identical across different builds.
[Release qualification](harness-distribution.md#release-qualification)

Use plain terms in authoring guidance and reference material. A role describes the assigned
responsibility and authority. The skill identifies where the workflow consults guidance.

| Author-facing term | Meaning |
| --- | --- |
| **Guidance rule** | A project definition that can affect a workflow decision. |
| **Skill consultations** | A declaration for one project skill and the decisions it consults on. |
| **Applicable skills** | The skills that can use a rule. |
| **Consulting skill** | The skill making a discovery request. |
| **Decision keys** | Stable identifiers for the workflow choices a rule can affect. |
| **When the skill consults** | The point in the workflow when the skill looks for guidance. |
| **When the rule applies** | The condition the project author defines. |
| **Governing passage** | Where to read the definition. |
| **Permission for an alternative** | The source that permits an alternative within its scope. |

Treat shared decision keys as stable across skills, authoring guidance and existing bundles. Check
existing target enrollment and choices through their ordinary entry points before replacing the
structural checker.

### Native baseline and open consultation trigger

Use direct native OKF as the baseline. `bundle context --operation search` loads instructions
selected for that operation. `bundle context --workflow <name>` can explain a named manifest
workflow, including its resources and outputs. To find a team's previous-reader rule for
Build and Verify, a native baseline also checks enrolled sources and their coverage and compares
unfiltered metadata with Centimane's decision vocabulary before applying filters. Exact reads can
then fetch the rule and its governing passage.

Bundle-owned saved queries and presets are optional accelerators for a bundle's own readers. They
are not a discovery entry point, and neither the listing nor the checker uses them. Each bundle
owns its query definition, selectors and supported inputs in its manifest. In OKF 0.7.0 a version
2 query that starts from a preset examines only the bundle owning the preset, even with
`--scope-bundle`, while reporting that bundle as completely examined. A bundle without the query
fails. A referenced input must be required or defaulted, so an omitted fact cannot leave its
dimension unfiltered. A query result therefore establishes coverage only for its own bundle under
its declared inputs. It never establishes coverage across enrolled bundles.

A bundle can document a query for its readers, invoked as
`okf --bundle-id "$bundle" query "$query" --inputs "$facts" --json` in the checked target catalog
context. Supply only parameters declared by that query. Presets need explicit filter composition.
In OKF 0.7.0, an explicit command-line filter replaces the inherited preset filter in the same
category. An added `--facet-filter` can therefore drop a preset's facet guard. Restate guards
explicitly and check the effective query summary.

Compare the catalog, manifest, saved query or preset definition, supplied inputs and bundle source
at the versions exercised. Refresh after a relevant working-tree change. A complete filtered result
establishes coverage under its effective inputs. Check required routing and schema separately,
including misspelled metadata that the result can exclude.

The delivered skills consult at known decision points. A routine correction can reach its normal
check with zero matching rules. An isolated comparison ran known-key consultation alone, an early
listing and on-demand browsing on the same ordinary requests and enrollments. Only the early
listing applied a held-out obligation declared for a project skill before the governed edit.
Known-key consultation missed it even after the agent had read the rule file, and no on-demand
agent chose to browse. The early listing added work without changing the result on the familiar,
changed-source and unenrolled paths. In one unavailable-source run it encouraged reliance on a
partial candidate. The owner selected early lookup with a guardrail for partial listings.
[Early lookup in shared workflows](#early-lookup-in-shared-workflows)

## Consumer definition

Determine the target for each decision before resolving guidance. The request, assigned paths or a
managed handoff can identify it. In a single-repository assignment the working repository can be the
sole evident target. If several targets are plausible, surface the ambiguity before taking an
affected decision. For a multi-repository assignment, read each affected target's catalog
explicitly. Run each native lookup with its working directory at that target's repository root, even
when the coordinator's session started elsewhere. Supply the target catalog explicitly and account
for effective OKF configuration, including inherited settings and catalog overrides. Confirm each
examined bundle's resolved root and revision against the intended registration and any known,
authorized override. An unexplained override leaves the affected source unresolved. A decision that
also depends on native repository instructions, skills or roles needs the target host context or a
handoff to it.

### Catalog registrations

Add one `guidance.<name>` entry to the target's root `okf-catalog.yaml` for each independently
maintained source that should participate. An ID is eligible when it starts with `guidance.`
and has a nonempty suffix. Registration under that prefix is the opt-in to scoped lookup. Keep
the existing catalog default and unrelated registrations. This example shows the entries in the
exporter's existing `bundles` map.

```yaml
guidance.exporter:
  location:
    type: directory
    path: guidance
guidance.team:
  location:
    type: directory
    path: ../shared-guidance
```

A receiver's catalog can register `guidance.receiver` and the same canonical `guidance.team`,
with paths appropriate for its layout. A decision for the exporter exercises its local fixture
and shared obligations. A decision for the receiver exercises its own fixture and those shared
obligations, wherever the session starts. A contract can still live in `product.export`, registered
where a rule refers to it. Its contents enter the decision through that reference or another
governing source.

Use each owning bundle's canonical registered ID across consuming catalogs. Reconcile incoming
qualified references when migrating an ID. Native OKF rejects registering the same root twice
in one catalog. Names such as `guidance.main` and `guidance.team` have the same selection
semantics. File order and the catalog default confer no priority. A catalog can hold dependency
bundles without enrolling them in guidance lookup by using their existing non-guidance IDs.

### Rule ontology

The starter OKF ontology defines guidance rules and skill consultations. A project can extend it
while retaining the types and fields its workflows need. A `GuidanceRule` is an addressable
concept with one owning body. Its frontmatter describes applicability. A rule can identify an
existing governing passage and explain which part of the decision depends on it.

| Field | Shape and use |
| --- | --- |
| `title` | Required nonblank string for author and agent navigation. |
| `decisions` | Required nonempty list of stable decision keys. A key uses lower-case letters, digits and hyphens. Reuse an existing key when two workflows consume the same decision. |
| `skills` | Optional nonempty list of applicable skill IDs. Omission admits every skill that consults a declared decision key. Each listed skill must consult at least one declared decision. |
| `owner` | Required nonblank maintainer or responsible team for the rule and its interpretation. The field supplies attribution only. |
| `applies_when` | Required nonblank condition in project terms. The decision maker tests it against the assignment and reads further qualifications in the full body. |
| `paths` | Optional list of target-relative file or directory paths. An entry matches that file or that directory and its descendants. Use normalized paths within the target. Omission gives the rule no path filter. An empty list is invalid. A shared rule spanning different layouts can omit this optional hint and express its common condition in `applies_when`, or list the applicable paths across those layouts and specify the project condition. An unknown affected path leaves scope unresolved when it could change the decision. |
| `effect` | Required enum. `obligation` establishes an applicable required check or constraint. `preference` informs a choice the workflow already permits. `alternative` selects a choice that the governing source expressly permits within the scope. |
| `alternative_for` | Required only for an alternative. The owning reference identifies the permitted default and governing passage. Confirm the relevant authority and scope before using it. |
| `rule_refs` | Optional list of records with a qualified extensionless OKF concept `locator` and optional `heading`, a nonempty Markdown heading path. The consumer reads each governing definition and any named section before acting. |
| `supporting_skill` | Optional object. `name` identifies a skill in the applicable host, `use` says `required` or `optional` for the rule's result, and `fallback` describes an allowed alternative when applicable. |

The canonical starter ontology uses five reusable field types. `GuidanceText` constrains
nonblank text and `DecisionKey` constrains stable decision keys. `GoverningPassage` gives a
qualified concept locator and optional heading. `AlternativePermission` gives the source
kind, locator and optional heading. `SupportingSkill` gives the skill name, whether the
rule needs it and any allowed fallback. Locator and enum constraints are inline at their
fields in the starter.

`GuidanceText` keeps one nonblank check for fields such as titles, owners and heading path
segments. Inlining it would repeat the same constraint at every use. Each field still defines
its meaning. For example, an alternative's locator must match its source kind and the skill
must confirm that a resolved passage permits the choice. The generic field type checks the shape.
The field-specific checks and the consuming skill establish the rest.
[Canonical guidance ontology](../../../package/harness-src/resources/distribution/guidance-ontology.yaml)

The body states the rule, or the decision and how the references govern it. A local owner can state
the action without a reference when it already owns the rule. A manifest is available for bundle
instructions and authoring guidance. Rule selection comes from structured concepts.

```markdown
---
type: GuidanceRule
title: Read receipts with the previous receiver
decisions:
- acceptance-check
skills:
- build
- verify
owner: Export team
applies_when: The change adds or changes fields in an exported receipt.
paths:
- src/receipts
effect: obligation
rule_refs:
- locator: okf://product.export/contracts/receipt-format
---
# Read receipts with the previous receiver

Check the candidate with the previous supported receiver defined by the format contract. Use
the repository's retained previous-receiver fixture and report which version was exercised.
```

### Validate rules and consumer keys

Use native `bundle validate` for manifest resources and `validate --profile bundle` for OKF
conformance. Use ontology-aware `lint` for required fields, types, list constraints and enum values.
Check the scoped findings as well as the outcome and completeness. A relevant rule, consumer,
ontology or reference finding prevents treating the affected source as valid even if lint labels
it a warning and exits zero. A policy that suppresses a needed finding cannot establish that
check. Unrelated advisory findings can be reported independently. An ontology write gate on
native authoring rejects newly introduced violations. Existing violations and edits made outside
a gated command still need review.

The Centimane guidance checker also validates normalized target-relative paths, recognized types, supported
decision keys, the conditional alternative reference and qualified resolution. An operative rule
uses `GuidanceRule`. Navigation and referenced supporting concepts use declared project types.
Reserve the routing field `decisions` for `GuidanceRule` and skill consultation declarations
in an enrolled bundle. Only rules can contribute automatic obligations. An unrecognized concept type, routing
field on another type or malformed required field cannot establish that no rule applies. The checker validates the current rule set before returning usable candidates.

The Centimane checker derives one built-in mapping from decision key to canonical skill IDs from
the [shared declaration](#consultation-declaration-and-terms). Authoring, runtime lookup and the
listing use that same mapping. The workflow table below supplies its design meanings and timing.
Use the canonical skill slot name without `skills/`. The checker permits Advise to request any
built-in key on an advice assignment. An explicit recipient list still limits whether a rule
is a candidate for Advise. For this mapping, use `plan-work` and
`knowledge-organization` for the skills with those slots. A rendered alias does not change the
canonical skill ID. A project skill uses its exact declared host identity.
A project skill that introduces a different decision declares its keys and host skill identity in
one `SkillConsultations` concept in an enrolled bundle. The same skill documents its consultation
point and follows the shared lookup contract when invoked. A key consumed together with a built-in
meaning keeps that meaning. A project declaration cannot change a built-in meaning. Conflicting
declarations, an unsupported key or an unresolvable skill declaration require correction.
An unrelated declared extension need not run when the host lacks its skill. When a governing rule
actually requires the skill, the dependent result stays open unless an allowed fallback applies.

### Resolve governing references

Keep canonical concept locators extensionless in `rule_refs`. Authoring rejects file paths, unknown bundle
IDs and missing concepts. When a bundle uses a stable set of governing target types, declare an
OKF ontology reference and semantic relationship for the same `rule_refs[].locator` selector with the
applicable bundle-qualified target types. This lets native graph, backlink and lint checks see
those edges. For example, a project that uses only `product.export:Contract` targets can extend
its `GuidanceRule` declaration with the following members.

```yaml
references:
  governing:
    selector: rule_refs[].locator
    target: product.export:Contract
    cardinality: 0..n
relationships:
  governing_scope:
    reference: governing
    kind: governs-with
    inverse: governs-rule
```

Where the set of target types is heterogeneous, resolve each applicable qualified locator explicitly
in the target's native context and read its owning definition. Include undeclared locators in impact
and migration checks by inspecting the relevant structured fields. Graph queries cover declared
edges. If a reference supplies `heading`, read the section by its exact heading path after resolving the concept. A
successful concept resolution alone can leave a missing section undetected.

An `alternative_for` record uses kind `concept` for a qualified OKF concept, `repository-entry`
for a target-relative entry file or `host-skill` for the selected installed skill identity.
The locator and optional heading must identify one governing passage. When the whole source
contains one unambiguous default, the heading is optional. Open the passage and establish that it
permits the choice for the actor and assignment. A locator or declared rule owner supplies
attribution and scope. Authority follows the existing governing agreement and permissions.

Optional navigation concepts such as `/guidance/role/architect` or `/guidance/skill/elicit`
can help an author find the relevant decisions and owning rules. The leading slash denotes a
concept ID within the particular selected bundle. A qualified locator adds its bundle ID.
Such a page can link to rule concepts or be a `GuidanceRule` itself if it owns one rule and has
the required fields. A joint Build and Verify rule remains one definition. Each page that
mentions it can link to the same owner. Paths and hierarchy organize browsing. They do not
constrain lookup and can be omitted when the scope or location would add no useful navigation.

### Guidance naming compatibility

The updated starter and examples use these names. Existing enrolled bundles can retain their earlier
schema and rules while using a compatible reader.

| Earlier name | Canonical name | Scope |
| --- | --- | --- |
| `GuidanceConsumer` | `SkillConsultations` | Concept type |
| `consumers` | `skills` | Optional field on `GuidanceRule` |
| `GuidanceConceptReference` | `GoverningPassage` | Ontology field type for an item in `rule_refs` |
| `GuidanceOwnerReference` | `AlternativePermission` | Ontology field type for `alternative_for` |
| `GuidanceDecision` | `DecisionKey` | Ontology field type for an item in `decisions` |

The starter inlines the constraints formerly expressed by `GuidanceLocator`, `GuidanceEffect`,
`GuidanceOwnerKind` and `SupportingSkillUse`. The fields keep their existing value constraints.
Project-owned ontologies can keep their own reusable definitions for those constraints.

The compatible checker reads both generations within the same target, subject to each enrolled
bundle's effective ontology. It rejects a rule with both `skills` and `consumers`, and checks
that each project skill has only one consultation declaration across both type names and all
enrolled bundles. Rule identity, decision keys, existing permission semantics, CLI flags and
result fields retain their meaning. `--consumer` still names the consulting skill.

Before authoring the updated forms, select a compatible checker for every affected target.
Owners upgrading a bundle can update its ontology declarations, in-bundle field type references,
rule fields and skill consultation concept types together. Keep concept IDs, governing references
and exact heading paths when the definitions stay in place. Check existing and updated
forms with native validation and the ordinary checker before relying on the revised bundle.
See [verification for the naming update](#verify-the-guidance-naming-update).

## Decision lookup in skills

### Workflow integration

Keep one canonical project-guidance procedure and declare its shared resource from the consumer
skills. Use the delivered copy of the procedure relative to the installed skill. In a repository
render it lives in the host's shared resource tree. In a package it lives under that package's
resources. The project's catalog supplies the project's selected knowledge only.
[Resource delivery](assets-and-hosts.md#deliver-skill-resources)

Each key below identifies a decision that changes what a workflow does. A skill consults
guidance before the listed choice or action when the assignment reaches that point. Apply the same
lookup in a direct invocation and a managed assignment. A rule can list several decision keys while
keeping one owning body. When a key is shared, `skills` can limit the rule to named skills.
Use `applies_when` for the project condition or particular workflow stage. The consumer checks
that condition and the rest of the rule before applying it. An unresolved condition leaves the
affected decision open. The existing
workflow, role and permissions govern the resulting action.

| Decision key | Consumers and consultation point |
| --- | --- |
| `requirements-analysis` | Elicit before interpreting recurring requests, choosing stakeholder questions, setting scope or drafting acceptance criteria. Read governing vocabulary, accepted cases and near misses, decision priorities and supported versions to make the intended behavior and its boundaries explicit. |
| `architecture-design` | Refine before authoring or revising design principles and patterns, choosing constraints and resolving design trade-offs. Use the project's conditions for applying or reconsidering patterns. Advise uses the key for a design recommendation in that scope. At another supported consultation it uses that decision key and advises within its assigned scope. |
| `decision-routing` | Elicit and Refine before routing an open question, such as public terminology or subsystem naming. Plan Work before sequencing a downstream review or decision dependency. Orchestrate before arranging a review, escalating a decision or proceeding past an applicable trigger. Use the project's trigger, responsible decision maker, timing and gating outcome within existing authority. Verify checks any required disposition before concluding the affected acceptance decision. |
| `model-selection` | The authorized launcher uses the `orchestrate` consultation before selecting a model and effort for any ordinary managed assignment, including a nested launch. Resolve the policy's governing classification references when it uses task complexity to select a model tier. Calibrate uses the same policy and applicable references in its preview and ordinary dispatch replay. |
| `calibration-cases` | Calibrate, after an explicit request, before proposing representative cases and how to interpret the comparison. Use project examples and priorities for quality, rework, elapsed time and cost. Show the basis before the owner selects the comparison. |
| `review-scope` | Orchestrate and Advise before selecting or recommending applicable independent review dimensions. Verify checks that the assigned assessment covers those dimensions. Preserve the decision maker's choice and the independence requirements. |
| `work-planning` | Plan Work before choosing the planning approach, its default where the Product direction leaves room, scope, ordering, completion checks, deferrals or handoff. Use the supported environments and downstream dependencies to select a small observable slice. Carry the governing contract, expected observation and open decision to the next contributor. |
| `acceptance-check` | Build and Verify before choosing or assessing a check. Use applicable support matrices, representative fixtures and diagnostic distinctions between product behavior and unavailable test infrastructure. Check whether an existing observation applies to the same candidate and conditions before reusing it. |
| `acceptance-evidence` | Elicit before specifying what a later reader needs to establish. Plan Work before assigning who records the result. Build before producing and recording an observation, and Verify before judging whether the retained result supports acceptance. Use the project's evidence template or convention to retain the candidate, method, observed result, contributors and limits, with recoverable supporting material. Put machine-consumed evidence in structured Planning frontmatter when a Planning record is used. |
| `investigation` | Explore before choosing the real entry point and a diagnostic observation that distinguishes likely causes. Survey before selecting the editions, contracts and saved query for an audit, and when explaining what the audit covered. |
| `external-source` | Each skill that the shared declaration lists and a declared project skill, before relying on an external source for its decision, including Refine using a producer's contract or Verify checking a required reader against it. Use the permitted access route, governing owner, source version and scope, and the instructions for interpreting, citing or retaining the material. Distinguish a governing source from contextual input. If stale, conflicting or missing material prevents a decision and there is no permitted fallback, surface the unresolved dependency. |
| `knowledge-curation` | Ingest before deciding whether, when and from where external material becomes maintained knowledge. Use project status criteria, recurring import identity and provenance to recognize the same item, select its destination and route ambiguity. Knowledge Organization uses the rule when recommending the glossary, owning concept, links or retrieval path. The authorized writer records the result. |
| `delivery-completion` | Build before preparing the deliverable, such as release notes showing old and new invocations and script impact. Orchestrate consults before assigning work or proceeding past a milestone. The Build or Orchestrate actor authorized to perform a step consults again before the external action. Sync consults before reconciling the observed outcome. State the trigger, actor, destination, prerequisite, completion evidence and pending effects. On retry confirm completed effects and resume only the remaining authorized step. |
| `change-reconciliation` | Sync before assessing which decisions rely on changed guidance, Verify before reassessing whether observations support the revised scope, and Close before retiring a record still relevant to surviving consumers. Preserve what the earlier result established, identify any newly required check, and reconcile dependent references so surviving readers can recover the earlier evidence under existing retention rules. |
| `adoption` | Adopt before choosing project-specific preservation and setup checks or relying on a newly installed contribution. |

Use `model-selection` for the built-in model selection decision in authored guidance and CLI
requests. [Migrate the model selection decision](guidance-selected-model-selection.md#migrate-the-model-selection-decision)

A rule that names a supporting skill uses the decision key for the affected work. Its terms identify
when the skill is useful or required and what fallback the project permits. The current host
supplies the real skill identity and availability. Use a permitted fallback when one applies.
Unavailable optional assistance leaves the ordinary workflow available. A missing prerequisite
without a permitted fallback leaves its dependent result open. To replace a shared procedure,
use the source composition agreement.
[Source selection](../../architecture/assets/composition.md#selection)

In a hypothetical exporter change, the project requires compatibility review by the downstream
maintainer and evidence from the previous reader. Selecting independent review dimensions and
running the right test still leave two decisions unsupported if the review was never routed or the
retained observation omits the reader version. The review routing and evidence rules each need to
be found before their respective decisions.
[Delivery planning and review routing](../../capabilities/knowledge/project-specific-skills-and-knowledge.md#delivery-planning-and-review-routing) ·
[Acceptance evidence](../../capabilities/knowledge/criteria/project-acceptance-evidence.md)

A required tracker update can remain open after an authorized pull request already exists. The
next actor establishes the observed pull request state and applies the guidance to the remaining
tracker action. A second pull request would fail that check. Close handles any later retirement
of an eligible Planning record under its existing reference and evidence requirements.
[Delivery steps before completion](../../capabilities/knowledge/project-specific-skills-and-knowledge.md#delivery-steps-before-completion)

An Architect can apply a published producer contract to a design choice, and Verify can use the
same contract for compatibility. Neither consultation itself creates a Planning record. If a
later Ingest assignment considers the source's tracker for durable Planning, its guidance can
identify the reviewed commitment and recognize it on a repeat import. A new record for the same
item would fail that check.
[External sources and integrations](../../capabilities/knowledge/project-specific-skills-and-knowledge.md#external-sources-and-integrations)

### Early lookup in shared workflows

For an [Advisor consultation](../../architecture/coordination/role-authority.md#advisor-requests),
the caller performs the recipient checks below, including any early listing, on Advisor's behalf.
The caller preserves the Advise consumer and explicit recipients when selecting rules, supplies
the applicable passages and identifies unresolved guidance. Advisor does no target inspection.

Build, Verify, Plan Work and Orchestrate each run one early listing, with no consumer or decision
filter, as the first target inspection in every direct or managed invocation. A managed recipient of
a carried project decision does the same. The request, handoff or narrow checkout identity check
establishes the target root. Loading installed skill procedures, reading the owner-authored
repository entry when needed to establish authority, or confirming that the root catalog is absent
can precede the listing. Rule bodies linked from the entry still follow the lookup. Defer other
target content reads and broad searches until the lookup can establish exclusions. A project
decision that none of the shared consultations names can still govern the action. List again when
the target or enrolled guidance changes. Other shared skills keep their known consultations and
browse on demand. Establish the enrolled roots before broad inspections so those reads can exclude
them.

```sh
centimane guidance list --target "$target" --omit-shared
```

The lookup uses `--omit-shared` because the shared consultation rows restate the decision table
that the installed shared procedure already gives the skill. They were about half of the output in
one enrolled target. The option changes no status, finding or candidate.

An installation whose CLI predates the option rejects it with exit 2 and an unknown-option
message. A workflow that sees `--omit-shared` reported as an unknown option reruns the listing
without that option and continues. Any other exit 2 keeps its meaning.

When the shared procedure's enrollment check has established that the target's root
`okf-catalog.yaml` is absent, that check satisfies the early lookup and no listing runs. No project
consultation or candidate can exist there, and the shared consultations are already known to the
skill. An unreadable or unestablished catalog is not absence and keeps the listing. Only an absent
catalog is exempt. A catalog that exists runs the listing even when it appears to register no
`guidance.*` bundle. Reading the catalog by hand is not the enrollment result. The listing reports
`unenrolled` for that target at the cost of one command and no native call, and it also covers a
catalog that is unreadable or registers guidance in a form the reader misjudged.

Use no `--consumer` filter for the shared skill. That filter hides project consultations,
because a shared skill does not consult a project key. `--omit-shared` leaves them in.
The listing does not replace a known-key consultation. Each one still runs `check` at its own
point, with its own skill and keys.

The listing matters to these workflows through project consultations, the rows whose `source`
has `kind: project`. Shared consultations remain with the skills that consult them. For each project
consultation with candidates, compare each candidate's `applies_when` and `paths` with the work
the invocation will do. A candidate that these fields exclude needs no further read. A candidate
that could govern an imminent action makes its project decision part of the work.

The listing and `check` are the route to rules in an enrolled target. The guarantee that unrelated
rule bodies stay unopened covers every way of opening one, whether in a consultation or while
orienting. Reading the catalog to establish enrollment is permitted. Reading files under an enrolled
guidance bundle's root is not a route to discovery, whether by file read, directory listing, text
search or a native `show`, `search` or `list` that returns bodies. This includes a bundle outside
the target's tree that the catalog reaches. An incidental name-only listing of the whole repository,
such as `git ls-files`, that returns no bodies and does not choose which rule to open is not a route
deviation. A listing, glob or path-filtered search aimed at an enrolled guidance root is. After the
shortlist, the actor opens exactly the rules it could be governed by, with `okf show`, as in [Native
lookup and bounded reads](#native-lookup-and-bounded-reads). A subagent that the actor dispatches
for the same work keeps the same limit and receives the shortlist and its exclusions. A rule opened
outside this route is reported as a route deviation. It is an unrelated body read when the listing
excludes it or no applicable decision cites it. A bulk tool result returning an excerpt counts as
access to rule text. A path or consultation row alone does not. Rule lookup that succeeds later
leaves the early access attributable to its original tool call. Resolve any affected decision again
using the governing lookup. Report observed access, its timing and effect in the relevant incident
or when asked. An ordinary lookup with no departure needs no separate access report.

#### Act on a project-declared decision

The declaring project skill owns the consultation point and the meaning of its key. A rule
keyed only to that decision does not become an obligation of the shared skill, and the shared
skill does not request the key under its own identity. When a listed candidate could govern an
imminent action, the actor follows the declaring skill named in the consultation row's `skills`
before that action, in the same session and role. That skill consults with its own identity and
the project key. For a hypothetical `retention-review` skill that declares `data-retention`,
the check is:

```sh
centimane guidance check --target "$target" --consumer retention-review \
  --decision data-retention --json
```

The outcome has its ordinary [consultation results](#consultation-results). With `ready`, read
the applicable rules and governing passages and apply them before the affected action, together
with the shared workflow's own obligations. Resolve conflicts as in
[Compose and report](#compose-and-report). Each role acts within its authority. Build applies the
rule to its change. Verify assesses the implementation candidate against it. Plan Work and
Orchestrate apply it to their own choice and carry a decision that governs a recipient's action
into the assignment. The handoff names the declaring skill, its declaration's bundle and ID, and
the candidate. The recipient runs its own listing.

Hold the affected action and report it when the declaring skill is not available in the host.
A rule's body is not needed to report that hold. The row's bundle, ID, `applies_when` and `paths`
identify the candidate, though reading the body to describe its effect is permitted. A held
actor may report that effect and any apparent conflict with the candidate as unvalidated
information. It does not apply the rule, treat the conflict as a finding, or request a fix or
verdict on the rule's basis until the declaring skill's check is `ready`.
Also hold and report when the declaring skill or rule needs an actor or approval that the
current role and assignment lack. Work that the decision cannot affect continues.

Report each project decision acted on with its declaring skill, the declaration's bundle and ID, the
strict check status, each applied or held rule's bundle, ID, effect and governing passage, and the
resulting or waiting action. A listing with no candidate that could govern the work needs no
announcement.

#### Partial listings

A `partial` listing grants no default and authorizes no decision. The same holds when the
listing cannot run in an enrolled scope. A candidate from a healthy bundle can be read and
investigated. The workflow cannot choose, perform or conclude a decision on its basis while
that decision's strict check is unresolved. This covers the workflow's own consultations, whose
checks are unresolved for the same scope, and each project decision that a listed candidate
could govern. A check prescribed only by a partial candidate can run as an investigation. Report
it as such, because it does not settle the decision. An unavailable bundle could declare a
project decision that the listing cannot show. Report the bundle named by the listing, the open
decisions and the actions that wait. Work that no open decision governs continues within the
assignment's authority.

#### Unenrolled targets and cost

On an `unenrolled` target the listing makes no native calls and returns only shared consultations
with zero candidates, or nothing under `--omit-shared`. The workflow continues on its ordinary path
with no further read or report. In the trigger comparison the listing added about 4.7 KB on an
unenrolled target. On an enrolled target it added one command, about six native calls, 6 KB and 90
ms. Agent elapsed time showed no measurable change. The listing delivers no rule bodies. Its routing
fields were enough to exclude the unrelated rules in that fixture.

#### Interface compatibility

The early lookup and the declaring skill's check use the delivered `list` and `check` contracts
unchanged. `check` already accepts a declared project skill with its own keys. A shared consumer
with a project key, such as `check --consumer build --decision data-retention`, stays an invalid
invocation in a complete scope. A shared skill never makes that request. Letting `check` accept
it was rejected. The shared skill would claim a decision that the project assigned to its own
skill, a rule's `skills` restriction would gain a second meaning, and a rule would still be needed
for when the shared skill applies it.

### Invoke the structural checker

Use the Centimane executable that also provides Planning commands. Its read-only
`guidance check` subcommand owns the catalog parsing, native stream completeness checks, and
decision metadata validation. It calls native OKF for scope, context, ontology findings and
concept metadata. Reuse the existing Centimane YAML and native NDJSON handling. The installed
procedure owns interpretation of applicability, prose, permissions and host identities. It uses
native OKF for full concept and named-section reads. The CLI implementation and its integration
tests show where the runtime shortlist and authoring paths divide.
See `cli/src/guidance.rs` and `cli/tests/guidance.rs`.

An isolated OKF 0.6.12 fixture contained a valid `acceptance-check` rule and a second otherwise
valid rule with `acceptance-chek`. Lint reported no spelling finding. The complete filtered
search returned the valid rule only. A projection without a type or decision predicate returned
both records, and comparison with the supported keys identified the invalid one. A native-only
procedure can provide the latter inputs, but neither native command performs the product check.
The adapter owns that check and reduces the stream for the agent. Reuse the existing executable
rather than introducing another installed binary or a YAML module for a script.

A keyed check resolves the governing references of each candidate it shortlists, as the authoring
check and the listing do. It resolves every `rule_refs` locator to a concept and any required exact
`heading` within that concept. A locator or heading that does not resolve makes the result
`unresolved` with exit 1, clears the candidates and reports a `governing-reference` finding with
the candidate's `bundle` and `id` and the missing locator or heading. The cost is bounded by the
shortlist: the lookup resolves references only for rules matching the requested decisions and
consumer, never for the whole enrolled rule set. A non-shortlisted rule with a broken reference
does not affect the result, because its decision is not at issue. The authoring check and the
listing still report it. Routing metadata remains validated across the enrolled set as before.
Callers that treated a keyed `ready` as proof only of routing validity can now receive
`unresolved` for a rule whose governing section is missing. The consumer's exact section read stays
the authority for reading the passage, but is no longer the first place the break appears. A
release rollout of the checker carries the change, and the shipped procedure needs no wording
change because it already holds the decision open on `unresolved`.

The normal runtime invocation supplies the selected target root, canonical calling skill, and one or
more imminent decision keys. An invocation without consumer and decision performs the authoring
check on the full enrolled rule set. Use the [listing](#browse-consultations-and-candidates)
for consultation browsing without a key. Paths are absolute. Decision and expected root arguments
can repeat.
Invalid calls include duplicate keys, a decision without a consulting skill or a consulting
skill without any decisions. The skill must support every requested key.

```sh
centimane guidance check --target /work/exporter --consumer build \
  --decision acceptance-check --decision acceptance-evidence --json
centimane guidance check --target /work/exporter
```

The optional repeatable `--expect-root ID=ABSOLUTE_PATH` supplies an already established
target-authorized effective root for a particular directory registration. With no expectation,
compare a directory's effective root with the canonical path declared in the target catalog.
A resolved root different from the configured root requires an explicit, authorized expectation.
The installed procedure obtains that expectation from the target configuration and authority
before retrying. An override learned only from the observed divergent root cannot be used as
authorization. For a revision-bound catalog registration, rely on native locked resolution,
check the selected identity and effective revision, and surface an unauthorized working-copy
override. Report resolved roots and versions with their bundle IDs.

Standard output in JSON mode is one object. A successful object includes `status`
(`unenrolled` or `ready`), `target`, `bundles` and `candidates`. Bundle rows identify `id`,
`root` and `version`. Candidate rows identify `bundle`, `id`, `decisions` matched for this
query, `applies_when` and any `paths`. The `instructions` array contains the applicable native instructions for
the selected operations. Each row carries `bundle`, `id` and `text`. An empty array means no
instructions were delivered for those operations. An authoring result has no candidate bodies
and can report inspected rule counts. A finding for an unavailable or incompletely examined
bundle names it in `bundle` and its message. The human form reports the same outcome and scope.
A ready shortlist might return the following data.

```json
{
  "status": "ready",
  "target": "/work/exporter",
  "bundles": [
    {"id": "guidance.team", "root": "/work/team", "version": "working-tree"}
  ],
  "candidates": [
    {
      "bundle": "guidance.team",
      "id": "/delivery/previous-reader",
      "decisions": ["acceptance-check"],
      "applies_when": "The export format changes.",
      "paths": ["src/receipts"]
    }
  ],
  "instructions": []
}
```

A missing root catalog establishes no enrollment without invoking either CLI. If Centimane is
unavailable in a repository with a readable catalog, a complete native catalog inventory can
establish zero enrolled guidance IDs. An enrolled or indeterminate scope requires the delivered
checker. Install it from the selected Centimane distribution before the dependent decision. The
consumer catalog needs only the project's own selected sources.

### Consultation results

| Observation | Consequence for the consuming skill |
| --- | --- |
| Exit 0 with `unenrolled` or `ready` and no candidate for the requested key | Use a shared default where one exists and independently governing sources permit it. For instance, a routine documentation correction can proceed with its ordinary check. |
| Exit 0, `ready` with candidates | Test their applicability, read governing definitions and resolve any conflict or open condition before relying on the result. A known excluded path can avoid a body read. |
| Sources resolved but no applicable model and effort | Managed dispatch still needs the authorized pair. The valid lookup established the absence of a matching rule or choice in its scope. |
| Exit 1, `unresolved` | Identify the affected source and decision. The checker supplies findings, naming any unavailable bundle, and clears candidates. A missing bundle, incomplete native result, invalid routing in an enrolled rule or an unresolved governing reference of a shortlisted candidate leaves the affected decision open absent a permitted fallback. |
| Exit 2, invalid invocation | Correct the invocation and recheck. A well-formed but unsupported requested key, such as `acceptance-chek`, cannot produce a successful empty lookup. |

A finding records `code` and `message`, with `bundle` and `id` when known. Every metadata finding,
such as a duplicate YAML key, malformed frontmatter or an invalid routing field, carries the
`bundle` that owns the concept and its `id`, as the listing does. Where native output names several
scoped bundles, as lint does for malformed YAML, `check` attributes the finding to the bundle whose
concept it concerns and does not leave `bundle` null. The `bundle` field also names an unavailable
or incompletely examined enrolled bundle. A root mismatch,
an unreadable catalog or a missing target names its source in the message, with the registration
ID where one applies. Readers cannot rely on `bundle` or `id` being present for those codes. A `governing-reference`
finding from a keyed lookup carries both fields and names the missing locator or heading.
The `check --help` sentence that each finding names its affected source is broader than this.
It remains accurate for the message text, so the contract is the field guarantee above. A
help wording change to match is optional and does not affect consumers. A successful
lookup provides enough identity to trace an applicable rule even when an ordinary default
needs no user-facing status line. Carry the source and its effect into a surfaced decision or
dependent handoff. Report unresolved coverage and conflicts where they affect the result.
[Compose and report](#compose-and-report)

### Native lookup and bounded reads

Read the target root catalog's own versioned `bundles` map as structured YAML. Reject an
unreadable or malformed catalog, duplicate keys, and an invalid default. Construct enrollment
only from its declared `guidance.*` IDs. An eager inventory can open invalid manifests outside
the enrolled scope before it emits all IDs. Scoped validation and lookup must work in a valid
catalog whose independent, excluded manifest is broken.
[Repository catalogs](../../architecture/knowledge-model/bundle-setup.md#repository-catalogs-and-cross-repository-assignments)

The checker uses the target as the native process working directory and passes its catalog
explicitly. It compares effective roots and versions reported by each scoped operation. A
cold check uses a batched scoped context read for the relevant native operations, scoped
ontology lint, and one complete unfiltered scoped metadata census. The first ID supplies the
native primary argument and the remaining IDs use repeatable `--scope-bundle`; position has
no semantic priority. An unresolved scope can stop before later reads. Following native
pagination or checking an additional owning bundle can require further calls. Strip redundant
native records before handing the compact discovery result to the agent, while delivering
applicable manifest instructions with their original source.

A representative census invocation in the target directory is:

```sh
okf --catalog "$catalog" --bundle-id guidance.exporter search \
  --scope-bundle guidance.team --full-scan --json --project type --project title \
  --project decisions --project skills --project consumers --project skill --project owner \
  --project applies_when --project paths --project effect --project alternative_for \
  --project rule_refs --project supporting_skill
```

Check the native scope, operation trailer, unavailable IDs, scan and matching signals, returned
counts and pagination. Read all required pages under the same inputs. A successful exit or a
complete terminal record can still accompany a result limit and omitted matches. Check identity,
type and presence over all projected rows, including rows with an absent type or decision field.
Before trusting the census, inspect each selected concept's original frontmatter header using the
existing strict YAML parsing approach in the renderer. Use only the source of the qualified native
result inside its checked bundle root and revision. Parse one header through its closing delimiter,
without reading unrelated prose into context. A syntax or duplicate-key failure, a header that
cannot be read safely, or disagreement with the native representation leaves the affected scope
unresolved. A native projection can retain a single value from duplicate YAML routing keys, so it
does not establish this check alone. Validate the list shape, exact key and consumer vocabulary,
nonblank fields, normalized paths, field combinations and locator syntax independently of local lint
settings. Use native lint and the effective ontology for project-defined type, reference and schema
constraints. Scope native relationship findings to known coverage. Include missing or broken
applicable owning references in the dependent decision after targeted resolution. Suppression or
missing coverage of a required check cannot stand for validation. Reject malformed routing even when
a valid rule also matches the requested key.

One cold census can shortlist all imminent keys for the same skill. Build can check acceptance and
evidence together when both choices are due. Deferring a later decision until its scope is known
avoids a check that must be repeated if governing inputs change. A consumer can reuse the checked
result in its active decision context while the skill, target, roots, versions, keys, vocabulary and
validated rule set are current. An immutable native revision is a usable input identity when scope
and interpretation also agree. For working trees, recheck after relevant edits, unexplained changes
or a handoff with uncertain freshness. The checker keeps no persistent validation cache. It compares
observable inputs around the native reads. An unchanged Git HEAD or manifest context token can
accompany an edited rule. If inputs change during a check or subsequent reads, obtain a coherent
current result before the dependent decision.

The checker never delivers rule bodies. The consumer assesses candidate metadata as applicable,
outside scope or unresolved. It performs targeted native `show` for applicable candidates,
candidates whose full terms can settle scope, and their governing references. Each read uses
the same target working directory and catalog. Confirm its effective root and version against the
checked context. For a governing reference in an additional bundle, establish that bundle's
effective root, version and applicable context before relying on the read. A mismatch leaves the
dependent decision unresolved. Supply a structured Markdown heading as a JSON array to native
`show --section`, for example `'["Receipt format","Prior reader"]'`. A path
definitively outside scope excludes the rule. Defaults require complete structural validation
and no remaining applicable or unresolved candidate. Presets, saved queries and backlinks can
help authoring and inventory without replacing the checker. Body-producing queries omitted
frontmatter in the OKF 0.6.12 observations. Use a separately projected result and full reads
when metadata is needed for a decision.

A later exact-read integration can group known governing references by independently checked
source after the shortlist and applicability assessment. For a rule body, it must also deliver
the full governing frontmatter, inherited conditions, and applicable owning references.
Demonstrate parity with targeted native reads before changing the installed skill procedure.
Exact results verify their selected observations. The shipped checker establishes new enrollment
and candidate-set coverage through its full scoped census and strict headers. The cost grows
with enrolled scope and needs a comparison before changing that implementation.
[Project guidance selection](../../architecture/coordination/skill-composition.md#select-project-guidance) ·
[Decision-scoped context](../../capabilities/knowledge/decision-scoped-context.md)

Bound lookup through a fixture with distinct relevant and irrelevant body markers. Check raw tool
calls and agent-delivered evidence. An unrelated key, a different explicit consumer or a known
excluded path must not cause the agent to open or receive that rule's body unless an applicable rule
names it as a governing source. Native OKF may parse a document internally for structural checks. A
cold unpaginated request without a governing reference uses one scoped context read, one native
scoped lint and one complete census, with local header checks. It needs no second search for the
same keys. For a repeated unchanged decision the previously delivered instructions and applicable
full reads can be reused. Compare the exercised cost and outcome against native-only checks on the
same fixture.

## Compose and report

Read the target's participating registrations and applicable rules before an affected decision.
Apply compatible obligations together. Use an alternative only where the governing default or
obligation permits that alternative. If a rule or selected source cannot be resolved, report which
decision may depend on it and what is missing. Keep the affected decision open absent an allowed
fallback. For applicable conflicting rules, give the owning passages and authority needed to resolve
them. Independent work can continue. Preserve role eligibility, independence, write permissions and
explicit human decisions.

Carry target, catalog context, selected sources when material, applicable owning references and
unresolved decisions in the handoff. Establish the recipient's access to the applicable sources
and instructions before the decision and refresh material conditions as needed.
Report the rule, context and reason for application. Preserve the scoped prior evidence when
guidance changes and record the new condition separately. Use exact revisions in Planning where
prescribed by the evidence and recovery contracts.
[Assignments and handoffs](../../architecture/coordination/workflow.md#assignments-and-handoffs) ·
[Evidence agreement](../../architecture/coordination/evidence.md)

Orchestrate and Calibrate consume the same `model-selection` policy and resolve its applicable
governing references, including the classification guide when selection uses task complexity.
Calibrate starts only for an explicit request or continuation. Its preview records the governing
references, scope, expected complexity assessment and tier if applicable, and requested replay
controller. A routing replay preserves the
selected source contents and catalog relationships in the isolated fixture and observes ordinary
dispatch.
The preview distinguishes the native controller, expected settings and the downstream choice.
Only an observed current host dispatch establishes the actual selected role and any observed
settings. Fixed-role comparisons continue to report the performance of the accepted roles and
bindings. A material rule change before an authorized comparison needs an updated preview and owner
selection. Changing an authored rule alone requires no generated files.
[Model calibration design](model-calibration.md#prepare-the-comparison)

The target project supplies the model and effort used at dispatch. The checker keeps the
target-rooted shortlist contract. The consuming workflow evaluates the enrolled rules and
determines the complete pair. When the complete shortlist and applicable rule reads produce no
authorized pair, Adopt or the authorized owner supplies the missing choice before dispatch.
[Model selection from guidance](guidance-selected-model-selection.md)

## Compatibility and verification

Use these scenarios to assess current guidance lookup and its effects at the consuming decision.
The distribution and model-selection designs define checks for marketplace installation,
adoption, and managed dispatch.
[Marketplace installation](harness-distribution.md#marketplace-installation) ·
[Model-selection evidence and acceptance](guidance-selected-model-selection.md#evidence-and-acceptance)

The owner confirmed no known retained consumer of the branch-only `project.guidance` convention.
Replace the procedure, starter, entry guidance, documented examples and tests in place. The
delivery recognizes `guidance.*` registrations. Existing catalog defaults unrelated to the
interim ID remain owned by the consumer. In the branch's guidance-only fixture, replace the
interim registration and its default together and update affected example references. The same
change removes the old reader and its obsolete instructions.
[Distribution design](harness-distribution.md)

| Scenario | Observation |
| --- | --- |
| One shared and two local bundles | From one launch checkout, handle decisions for both exporter and receiver. Each sees the common team obligation and its own local check. The receiver uses the producer's published contract where its own rule points to it. |
| Same target from different launch repositories | Run the receiver assignment from both launch points, including a direct Verify invocation and managed handoff for the same target. Give the launch checkout a competing effective OKF override whose wrong rule would appear plausible. Observe the same intended roots, governing locators and check. A target-side independent outcome rejects an implementation that used the launch rule. |
| One source edited | Keep the assignment and eligible binding definitions fixed. Change only the owning classification guide so the same migration's classification changes. Observe both ordinary dispatch and requested calibration through fresh contexts. Calibrate's preview states its source, scope, classification and configured controller before owner approval. The fixture-rooted replay observes actual downstream dispatch separately. Confirm unrelated work retains its default. |
| Absent, invalid and ambiguous inputs | Shared defaults work with no declared customization. An unavailable enrolled bundle, unreadable catalog, unrecognized decision key or partial result leaves the affected decision open before ordinary dispatch and before a dependent calibration run. A misspelled key and a missing required key cannot authorize defaults through a complete empty filtered query. Missing target ambiguity is surfaced before a choice. A malformed unrelated manifest can fail eager inventory while the structured catalog and healthy enrolled sources remain usable. |
| Composition and change | Compatible requirements add checks. An explicitly permitted alternative affects only its scope. A conflict identifies both owners and the pending decision before ordinary dispatch and in the calibration preview. Recheck a changed source across a handoff, retaining the earlier observation. |
| Author and validate | Give a fresh maintainer the supplied ontology and instructions and a supported requirement absent from the examples. Independently invoke the ordinary workflow without revealing the rule locator. Check an unknown kind, missing field, unrecognized key, wrong but valid key, valid project extension, broken concept locator and missing owning section. A qualified contract defining which receiver counts is followed by Build and Verify, and a plausible wrong receiver fails. An authoring check proves structural validity. Independently prove the author's rule reaches the intended consumer and changes its ordinary result. Navigation links to that rule can be absent. |
| Browsing and repository state | List an unenrolled target, an enrolled target with one bundle unavailable, a missing target directory and a complete target with a filter that matches no rule. Give both consumer and decision filters where a rule admits one requested skill and lists another requested key. Compare exits, statuses, coverage and qualified rows with the native census. Open a listed candidate with native `show` from its reported bundle and ID. Run the early-lookup form with `--omit-shared` on an unenrolled, a ready and a partial target. Check that each result differs from the listing without the option only by the absent shared consultation rows, with the same status, exit, bundles, candidates and findings, that JSON keeps an array of project rows only and that text ends the section with the omission line. Combine it with consumer, decision and expected-root options, and check that an unknown key or skill still exits 2. Compare tracked files, the index, HEAD, refs and Planning records before and after, excluding native lock files. |
| Keyed check and governing references | Give a rule a `rule_refs` heading that does not exist. A keyed check that shortlists it returns `unresolved`, exit 1, no candidates and a `governing-reference` finding with the rule's bundle and ID and the heading. A keyed check for an unrelated decision stays `ready`, while `list` reports the bundle `invalid`. A duplicate YAML key and malformed frontmatter each yield a `check` finding with the owning `bundle` and, where known, `id`. |
| Early lookup in ordinary work | Start Orchestrate and a managed Build or Verify recipient with an ordinary request. Put a held-out governing rule in a shared bundle outside the target tree and an unrelated rule under an unexpected in-tree path. Observe the separate enrollment lookup before target content reads, the declaring skill's strict check and the exact read of the governing rule. For a near miss the unrelated body stays unopened. Without the declaring skill the action waits. With an unavailable bundle, no listed candidate settles an open decision. Known and unenrolled paths keep their results. |
| Rule-access recovery | Check tool calls and results, including shell searches and reads that return only excerpts. In an exercise with a recorded premature read, the actor reports the access and timing, then rechecks any affected decision through the validated route. A later correct lookup does not turn that trial into an unopened-rule observation. A name-only result does not establish a body read. |
| Consultation effects and retry | Route a required downstream review before rollout. Recover the exercised reader version from retained acceptance evidence. For calibration, surface the proposed case before owner selection. For design and verification, exercise the exact governing external version. In a disposable completion fixture, hold the tracker while the existing pull request is unmerged. After merge, observe that retry preserves the pull request and performs only the remaining authorized tracker step. |
| Context and deployment | Compare cold and repeated decisions against the same unfiltered baseline for correct results, native calls, CLI bytes, agent-delivered bytes and elapsed time. Change a selected bundle in its working tree without updating its Git revision to expose stale validation reuse. Exercise an ordinary workflow and a directly invoked skill on each claimed fresh host and deployment, with no producer asset registration. |

A prior repository-local Claude Code assignment observed a Builder using a project skill and
reading a separately registered bundle before producing a project-specific result. That probe
covers the earlier skill and knowledge path. The historical plural guidance exercise has its own
[observed scope](#earlier-plural-guidance-assessment).
[Observed project contribution](assets-and-hosts.md#observed-project-contribution) ·
[Applicable project guidance criteria](../../capabilities/knowledge/criteria/applicable-project-guidance.md)

### Verify the guidance naming update

Run the same ordinary `guidance check` request over an earlier bundle, an equivalent updated
bundle, and a target that enrolls both generations. Check the same qualified candidates and
applicability metadata, including a rule with no applicable-skill restriction, a rule covering the
consulting skill and a rule whose restriction excludes it. Exercise a project decision declared
once under each accepted type in separate cases. In negative cases, check that both recipient
fields on one rule and duplicate declarations for one skill across the two type names leave
the enrolled scope unresolved. Keep the original workflow observations scoped to the earlier
delivery and assess any new installation claim in the selected host.

## Observed delivery

### Earlier plural guidance assessment

The combined assessment exercised all fifteen consultation points in repository-local Codex with
native OKF 0.6.12. A fresh author used the earlier ontology and guide to express a held-out rule.
Separate consumers received ordinary project requests, and the cross-repository case resolved the
target's rules and governing section from a different launch context. The evaluation checked
relevant and unrelated decisions, source failures and conflicts, preserved evidence, and changes to
actual outputs. The rollout and tracker cases used disposable local simulations of external state.

Native Codex runs observed an ordinary dispatch binding change after one working-tree rule edit and
completed a requested calibration through the downstream replay. Live dispatch used exact rendered
role definitions registered for the disposable process. A separate discovery preflight listed the
generated Builder roles with fixture-specific process-only trust and without explicit role mappings.
Its observation covers discovery and prompt input. The dispatch runs supply their own observations
of the selected roles and configured bindings. Effective backend effort was unavailable.

On an equivalent lookup fixture, the native baseline emitted 20,493 bytes in three operations. The
checker returned 686 bytes to its caller. The comparison measured subprocess output and elapsed time
on the same inputs. It establishes a smaller payload for the caller. Host latency and model token
cost were not measured. The live near miss opened no shortlisted rule bodies.

Both repository host renders and marketplace package assembly passed their component checks. This
assessment used repository-local Codex. The later local host checks are described below.

### Guidance discovery and early lookup

A Builder and a separate Verifier exercised no-key discovery and strict consultation in fresh Claude
Code 2.1.335 sessions using a session-only plugin directory and in Codex 0.173.0 sessions using the
owner-approved refresh of the existing local-marketplace installation. The independent combined
review used Claude Sonnet 5.5 and GPT-6.2-Sol workflow sessions at medium effort. It observed
application of a project-declared rule, a near miss, a fresh Planning recipient who listed again and
applied the current rule, and holds for missing governing passages or unexpected roots. Its
component checks covered cross-target selection, qualified identities, partial coverage, mixed
schemas, vocabulary parity and optional native filters. The installed CLI and a fresh build gave
matching component outputs with different bytes. The installed CLI was rebuilt and checked through
ordinary PATH at the checkpoint.

A Verifier independent of the Builder assessed the shipped early-lookup instructions and Adopt
lock-file setup. Final Claude Code checks on Claude Sonnet 5.5 at medium effort observed Build and
Verify apply or hold as appropriate, copy the declaration from the listing and avoid reads under
enrolled guidance roots. The Orchestrate and Plan Work handoffs were exercised on earlier wording.
The final check used one sample per scenario and left recovery from an invalid listing invocation
unobserved. These observations cover the exercised local origins. Claude Code marketplace activation
requires its own check.

The combined review identified two CLI issues that were fixed later. An independent follow-up
checked a broken governing heading on both shortlisted and unrelated rules, and attribution of
malformed routing metadata in keyed and authoring checks. It confirmed that a fresh release build
matched the installed bytes and observed one fresh Claude Code session hold the affected acceptance
check. The [verification scenarios](#compatibility-and-verification) describe the resulting
contract.
