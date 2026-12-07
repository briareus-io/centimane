---
type: TechnicalDesign
title: Product layer review with native OKF
description: Classify Product concepts and select each semantic layer with native review presets.
refinement: Sketched
implementation: Implemented
realizes:
- /architecture/knowledge-model/product-model
- /architecture/knowledge-model/principles
options:
- /architecture/options/knowledge-representation/okf
status: draft
---
# Product layer review with native OKF

The Product ontology uses one shared `Layer` enum on `Principle.layer`. The concept type
classifies other records. Product authors use the [Product model](../../architecture/knowledge-model/product-model.md#layers)
when deciding where a claim belongs.

Review presets live in `product/okf-bundle.yaml` and the starter Product manifest at
`package/harness-src/resources/distribution/product-bundle.yaml`. Each preset selects the concept
types for its layer and principles with that layer's explicit value. The `product-review` view
projects each result's identity, title, type and applicable review or implementation metadata.

| Layer | Ordinary concept types selected | Preset |
| --- | --- | --- |
| Intent | Intent, Consumer | `review-intent` |
| Behavior | Capability, Variant, Criterion, Edition | `review-behavior` |
| Architecture | Component, Interface, Contract, Invariant, Dimension, Option | `review-architecture` |
| Implementation | TechnicalDesign, Specification | `review-implementation` |

Use the registered Product identity when reading the manifest and querying the bundle. For example,
run this command in the Centimane repository.

```sh
okf --bundle-id product.main search --preset review-implementation --view product-review --full-scan
```

Keep `product/ontology.yaml`, the schema mapping in
`product/architecture/knowledge-model/schemas/product.yaml` and the distributed `product-ontology.yaml`
identical. Compare the three copies when changing the schema. Scope review to the
concepts involved in a decision. A layer preset selects a review population across maturity levels.
Interpret each result's refinement, document review and implementation status under the Product
lifecycle.
[Product refinement and implementation lifecycle](../../architecture/knowledge-model/product-lifecycle.md)

When updating a bundle that still uses the former `Product` principle layer, set its Intent
principles to `Intent` at their existing paths. Update callers from `review-realization` to
`review-implementation` and preserve existing technical design paths and typed references.

## Check repository and starter review

Run all four presets with the `product-review` view against the live Product bundle after
changing its ontology or review guidance. Check the expected types and layer-specific Principles,
review columns and complete result coverage. Separately install the starter manifest and ontology
in an isolated catalog and query one ordinary concept and one Principle for each layer. Include
Behavior and Implementation principles even when the live bundle has none. Exercise valid typed
Intent and Dimension scope references and check that the ontology write gate rejects the former
layer value and the manifest rejects the retired preset name. For a migration, verify that the
updated principles still resolve at their original paths.

In the original migration check, the four repository presets selected the expected concept types.
Each preset in the isolated starter catalog returned a representative ordinary concept and a
Principle for its layer. Typed scope references from Intent and Architecture principles resolved.
The ontology write gate in OKF 0.6.9 rejected the former `Product` layer value, and the reader
reported `review-realization` as unknown. The migrated Intent principles kept their existing paths.

## Expand declared Specification relationships

For an Implementation review that needs linked designs, affected concepts and obligations, scope the
primary search to Specifications and expand only the applicable outbound rules. Expansion retains
the source-to-target association and can return the requested target metadata.

```sh
okf --bundle-id product.main search --preset review-implementation \
  --type Specification --full-scan --project '$id' --project title \
  --expand design_change --expand affected_scope --expand required_behavior \
  --target-field title --json
```

Read `query-summary` for the matching and delivered primary rows. Read `expansion-summary`
and the operation trailer for edge and target coverage. If expansion is partial, inspect the
reported limit or unresolved target and either narrow the selection, adjust the relevant limit,
or read the missing relationships directly. Expansion locates declared references. Review
the applicable source claims in full before deciding what they require or whether they conflict.

In a local OKF 0.6.11 inspection of the then-current bundle, the query returned seven
Specifications and 36 expanded relationship occurrences. With `--expansion-edges 1` the
same seven primary rows arrived with seven expanded edges, and the operation reported partial
expansion. Report the counts from the actual review scope.

A project adopting the starter receives the reusable Product ontology and review presets with its
selected registration. It can extend the ontology and adapt presets for project-specific types.
Product references continue to use existing semantic paths when their concept names and placement
are unchanged.
[Consumer bundle setup](bundle-setup.md)
