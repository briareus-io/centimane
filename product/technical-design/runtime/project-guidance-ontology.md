---
type: TechnicalDesign
title: Project guidance enrollment and ontology
description: Target catalog enrollment, rule schema, decision declarations and governing references.
refinement: Sketched
realizes:
- /architecture/coordination/skill-composition
status: draft
---
# Project guidance enrollment and ontology

Projects opt in by enrolling their own guidance and shared policy sources. The
[selection contract](../../architecture/coordination/skill-composition.md#select-project-guidance)
defines the authority boundary. This design covers the representation, schema constraints and
governing references. The [CLI design](project-guidance-cli.md) defines the structural check and
listing, and the [workflow design](project-guidance.md) defines the resulting consultation.

## Catalog registrations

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

## Rule ontology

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

## Validate rules and consumer keys

Use native `bundle validate` for manifest resources and `validate --profile bundle` for OKF
conformance. Use ontology-aware `lint` for required fields, types, list constraints and enum values.
Check the scoped findings as well as the outcome and completeness. A relevant rule, consumer,
ontology or reference finding prevents treating the affected source as valid even if lint labels
it a warning and exits zero. A policy that suppresses a needed finding cannot establish that
check. Unrelated advisory findings can be reported independently. An ontology write gate on
native authoring rejects newly introduced violations. Existing violations and edits made outside
a gated command still need review.

The Centimane guidance checker also validates normalized target-relative paths, recognized types,
supported decision keys, the conditional alternative reference and qualified resolution. An
operative rule uses `GuidanceRule`. Navigation and referenced supporting concepts use declared
project types. Reserve the routing field `decisions` for `GuidanceRule` and skill consultation
declarations in an enrolled bundle. Only rules can contribute automatic obligations. An unrecognized
concept type, routing field on another type or malformed required field cannot establish that no
rule applies. The checker validates the current rule set before returning usable candidates.

The Centimane checker derives one built-in mapping from decision key to canonical skill IDs from the
[shared declaration](project-guidance.md#consultation-declaration-and-terms). Authoring, runtime
lookup and the listing use that same mapping. The shared procedure supplies its decision meanings
and timing. Use the canonical skill slot name without `skills/`. The checker permits Advise to
request any built-in key on an advice assignment. An explicit recipient list still limits whether a
rule is a candidate for Advise. For this mapping, use `plan-work` and `knowledge-organization` for
the skills with those slots. A rendered alias does not change the canonical skill ID. A project
skill uses its exact declared host identity. A project skill that introduces a different decision
declares its keys and host skill identity in one `SkillConsultations` concept in an enrolled bundle.
The same skill documents its consultation point and follows the shared lookup contract when invoked.
A key consumed together with a built-in meaning keeps that meaning. A project declaration cannot
change a built-in meaning. Conflicting declarations, an unsupported key or an unresolvable skill
declaration require correction. An unrelated declared extension need not run when the host lacks its
skill. When a governing rule actually requires the skill, the dependent result stays open unless an
allowed fallback applies.

## Resolve governing references

Keep canonical concept locators extensionless in `rule_refs`. Authoring rejects file paths, unknown
bundle IDs and missing concepts. When a bundle uses a stable set of governing target types, declare
an OKF ontology reference and semantic relationship for the same `rule_refs[].locator` selector with
the applicable bundle-qualified target types. This lets native graph, backlink and lint checks see
those edges. For example, a project that uses only `product.export:Contract` targets can extend its
`GuidanceRule` declaration with the following members.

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
edges. If a reference supplies `heading`, read the section by its exact heading path after resolving
the concept. A successful concept resolution alone can leave a missing section undetected.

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

## Guidance naming compatibility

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

Check both supported schema generations with the ordinary checker and native validation. Preserve
concept IDs and governing references when changing a project's schema.

## Verify the guidance naming update

Run the same ordinary `guidance check` request over an earlier bundle, an equivalent updated
bundle, and a target that enrolls both generations. Check the same qualified candidates and
applicability metadata, including a rule with no applicable-skill restriction, a rule covering the
consulting skill and a rule whose restriction excludes it. Exercise a project decision declared
once under each accepted type in separate cases. In negative cases, check that both recipient
fields on one rule and duplicate declarations for one skill across the two type names leave
the enrolled scope unresolved.
