---
type: TechnicalDesign
title: Project guidance CLI
description: Public listing and checking contracts, native lookup and implementation mappings.
refinement: Sketched
realizes:
- /architecture/coordination/skill-composition
status: draft
---
# Project guidance CLI

The read-only `centimane guidance list` and `centimane guidance check` commands share catalog
parsing, effective root checks, scoped native census, strict header validation and the decision
vocabulary. Listing supports discovery without a decision key, including healthy candidates from
a partially examined enrollment. Checking establishes the structural scope for a known decision
or validates the full enrollment for an author. Native OKF remains the route for exact reads and
optional bundle-owned filters.

A native census can list rules and project consultation declarations, but it cannot establish
Centimane routing validity or list the shared consultations. Reuse the existing Centimane
executable to validate routing and return concise metadata to the caller. The
[workflow design](project-guidance.md) governs applicability, authority, early lookup and reporting.
The [rule ontology](project-guidance-ontology.md) supplies the target registrations and fields.

## Browse consultations and candidates

```sh
centimane guidance list --target "$PWD"
centimane guidance list --target "$PWD" --decision acceptance-check --json
centimane guidance list --target "$PWD" --consumer build --consumer verify
centimane guidance list --target "$PWD" --omit-shared
```

### Listing request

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

A relative target, duplicate target, consumer or decision value is an invalid invocation. So is a
requested key or skill that no declaration in a completely examined scope defines. When coverage is
incomplete, the listing reports an unknown requested key or skill as a finding instead, because an
unexamined bundle could declare it.

A target that is not an existing directory, such as a missing path or a file, is not an invalid
invocation, because the request is well formed and the world is unavailable. The listing reports
status `partial` with a finding coded `target`, no bundle rows, the shared consultations (unless
`--omit-shared` is given) and exit 1. The checker treats the same input as `unresolved` with code
`target` and exit 1. A relative or duplicated `--target` is an invalid invocation for both commands.

### Listing result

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
[shared declaration](project-guidance.md#consultation-declaration-and-terms). Their `source` has `kind: shared`, the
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
Omission preserves partial coverage and its findings. `list
--help` says that the option omits only shared consultation rows, that they remain known from the
shared procedure, and that candidates and findings are unaffected.

### Authority and freshness

A listing is a navigation and authoring aid. It grants no default and does not replace the
known-key consultation. A workflow decision still uses `check` with its consulting skill and
imminent keys, whose `unresolved` outcome clears candidates. A reader can use a partial listing to
investigate a candidate from a healthy bundle and to continue independent work. A separate keyed
check can be `ready` when a listing is `partial` solely because a non-shortlisted rule has a broken
governing reference. See [Consultation results](#consultation-results). A `ready` listing
establishes the authoring check's structural validation for the listed scope at that time. Like
the checker, the listing keeps no cache and reflects working-tree edits when it is run again.
Shared workflows run it early under the same limits.
[Early lookup in shared workflows](project-guidance.md#early-lookup-in-shared-workflows)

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

### Reusable code and cost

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
Neither command makes extra fallback calls on a fully healthy scope. Additional owning-reference
reads depend on the shortlist or full authoring scope.

## Repository state

Discovery and consultation leave tracked files, the Git index, HEAD, refs, bundle content and
Planning records unchanged, and they leave no pending native transaction. OKF 0.7.0 creates an
empty `.okf-transaction.lock` mutex in each examined bundle root, even for a read. That stable
operational file is outside this guarantee. A `.okf-transaction/` journal or any other new file
counts as a change. The lock file stays outside the guarantee whether or not the target ignores
it. Adopt adds `.okf-transaction.lock` to the target's `.gitignore` during an owner-approved setup,
so an ordinary `git status` stays clean after discovery.
[Adoption setup](harness-distribution.md#marketplace-installation)

## Invoke the structural checker

Use the Centimane executable that also provides Planning commands. Its read-only
`guidance check` subcommand owns the catalog parsing, native stream completeness checks, and
decision metadata validation. It calls native OKF for scope, context, ontology findings and
concept metadata. Reuse the existing Centimane YAML and native NDJSON handling. The installed
procedure owns interpretation of applicability, prose, permissions and host identities. It uses
native OKF for full concept and named-section reads. The CLI implementation and its integration
tests show where the runtime shortlist and authoring paths divide.
See `cli/src/guidance.rs` and `cli/tests/guidance.rs`.

A filtered census alone can silently exclude malformed or misspelled keys. Native lint checks the
bundle's ontology and does not necessarily know Centimane's supported decision vocabulary. The
adapter checks the full scoped census before shortlisting.

A keyed check resolves the governing references of each candidate it shortlists, as the authoring
check and the listing do. It resolves every `rule_refs` locator to a concept and any required exact
`heading` within that concept. A locator or heading that does not resolve makes the result
`unresolved` with exit 1, clears the candidates and reports a `governing-reference` finding with
the candidate's `bundle` and `id` and the missing locator or heading. The cost is bounded by the
shortlist: the lookup resolves references only for rules matching the requested decisions and
consumer, never for the whole enrolled rule set. A non-shortlisted rule with a broken reference
does not affect the result, because its decision is not at issue. The authoring check and the
listing still report it. Routing metadata remains validated across the enrolled set as before.
The consumer still reads the exact owning passage before applying a rule.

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

Standard output in JSON mode is one object. A successful object includes `status` (`unenrolled` or
`ready`), `target`, `bundles` and `candidates`. Bundle rows identify `id`, `root` and `version`.
Candidate rows identify `bundle`, `id`, `decisions` matched for this query, `applies_when` and any
`paths`. The `instructions` array contains the applicable native instructions for the selected
operations. Each row carries `bundle`, `id` and `text`. An empty array means no instructions were
delivered for those operations. An authoring result has no candidate bodies and can report inspected
rule counts. A finding for an unavailable or incompletely examined bundle names it in `bundle` and
its message. The human form reports the same outcome and scope. A ready shortlist might return the
following data.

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

## Consultation results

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
ID where one applies. Readers cannot rely on `bundle` or `id` being present for those codes. A
`governing-reference` finding from a keyed lookup carries both fields and names the missing locator
or heading. A successful lookup provides enough identity to trace an applicable rule even when an
ordinary default needs no user-facing status line. Carry the source and its effect into a surfaced
decision or dependent handoff. Report unresolved coverage and conflicts where they affect the
result.
[Compose and report](project-guidance.md#compose-and-report)

## Native lookup and bounded reads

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
strict `parse_frontmatter` function in `cli/src/guidance/source.rs`. Use only the source of the
qualified native result inside its checked bundle root and revision. Parse one header through its
closing delimiter, without reading unrelated prose into context. A syntax or duplicate-key failure,
a header that cannot be read safely, or disagreement with the native representation leaves the
affected scope unresolved. A native projection can retain a single value from duplicate YAML routing
keys, so it does not establish this check alone. Validate the list shape, exact key and consumer
vocabulary, nonblank fields, normalized paths, field combinations and locator syntax independently
of local lint settings. Use native lint and the effective ontology for project-defined type,
reference and schema constraints. Scope native relationship findings to known coverage. Include
missing or broken applicable owning references in the dependent decision after targeted resolution.
Suppression or missing coverage of a required check cannot stand for validation. Reject malformed
routing even when a valid rule also matches the requested key.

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
help authoring and inventory. The consumer needs the projected metadata and full reads to govern
the decision.

A future grouped exact-read integration would need parity with the targeted reads, delivering
complete governing frontmatter, inherited conditions and referenced definitions while preserving
enrollment and candidate-set coverage. Compare its outcomes and cost with the current
implementation before changing the installed procedure.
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

## Native baseline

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

A complete filtered result establishes coverage only for its effective inputs. Check required
routing and schema separately, including misspelled metadata that a filter can exclude.
