---
type: Contract
title: Product model
description: Product concept types, their purpose and canonical relationships.
refinement: Sketched
status: draft
---
# Product model

Defines the Product vocabulary, semantic layers, requiredness and canonical relationships. [Product
lifecycle](product-lifecycle.md) owns refinement, implementation, aggregation and retirement;
[Product assurance](product-assurance.md) owns evidence applicability, known failures and integrity
judgments. Cross-cutting identity and relationship rules are in the [knowledge identity and
relationship agreement](principles.md).

Product knowledge and Planning records are kept apart as [separate knowledge
ownership](../invariants/knowledge-ownership.md) requires. Specifications are Product concepts.

## OKF representation

The exact type keys, fields, reference selectors and relationships are defined in [Product
YAML](schemas/product.yaml). This document owns their domain meaning and field interpretation.
The consumer starter installs the reusable ontology with bundle guidance. The project supplies
its authored Product concepts.
[Consumer bundle setup](bundle-setup.md)

The schema keeps requirements, rationale and detailed applicability in prose. Structured fields
identify semantic relations, queryable states and explicit required membership. The shared
`Layer` type classifies principles. Other concepts take their layer from their concept type.
Criteria and invariants do not have implementation states.
The schema reserves accepted deviations for Criteria and Contracts. The [invariant failure
policy](product-assurance.md#invariant-failure-policy) governs failures of invariants.

## Types and content

Use the core Product types as the product needs them. A subsystem is a Component at a larger scale.
Consumer and Principle records are optional when a reusable identity is useful. Otherwise, keep
those facts in the prose of the owning concept. Product defines no Release, Task, Milestone,
Evidence or Planning-ID type.

| Exact type | Structured relations / special fields | Required substance in prose at Specified |
| --- | --- | --- |
| Intent | Optional parent | Purpose, consumers, non-goals; relevant goals/constraints and Intent principles |
| Consumer | Optional refinement | Who/what uses the product, only when independently modeled |
| Principle | Required layer, optional Intent or Dimension scope | Decision priority and rationale |
| Capability | Parent, served intents/consumers, real dependencies; required-in-parent marker when nested | Observable behavior, scope and required versus alternative portions |
| Variant | Exactly one owning Capability; dependencies; required-in-capability marker | Consumer-observable alternative and configuration meaning |
| Criterion | Exactly one owning Capability, applicable Variants/configurations; manual flag; accepted deviations | Observable success/failure condition, including consumer-facing targets |
| Component | Parent, realized Capabilities, structural dependencies; required-in-parent marker | Structural responsibility, boundaries and technology constraints that shape them |
| Interface | Exactly one owning Component, implemented Contracts | Exposed entry point and realization scope |
| Contract | Contract dependencies; accepted deviations | Parties, behavior/data guarantees, contractual constants and supported configurations |
| Dimension | No execution or implementation state | The architectural choice family and constraints |
| Option | Exactly one Dimension, applicable Invariants and real dependencies | Alternative, guarantees, tradeoffs and whether it is implementable |
| Invariant | Optional Dimension; otherwise global Product scope | Hard checkable rule with explicit applicability |
| TechnicalDesign | Architecture/Contract realization, selected Options | Latest realization target, mapped to relevant code and configuration |
| Specification | Target designs, affected Product scope and required obligations | Bounded changes, migration/support constraints and explicit exclusions; never a task breakdown |
| Edition | Selected Capabilities/Variants | Required product selection and consumer-facing meaning; aggregate implementation is derived |

## Layers

1. **Intent** explains why the product or an area exists and whom it serves. It includes Intent and
   Consumer concepts.
2. **Behavior** describes what consumers can observe. It includes Capabilities, Variants, Criteria
   and Editions.
3. **Architecture** describes structure, interactions and guarantees. It includes Components,
   Interfaces, Contracts, Invariants, Dimensions and Options. Name technology choices when their
   selection or semantics shape the design. Record the reason for each choice and what depends on it.
4. **Implementation** describes the latest agreed technical target and concrete changes toward it.
   It includes TechnicalDesign and Specification concepts. A TechnicalDesign maps the target to
   repositories, packages, modules, source interfaces and configuration and records its
   implementation status.

Principles can guide decisions in any of the four layers. See the placement examples for
[Architecture and Implementation](../principles/architecture-and-realization.md#placement-examples).

The [knowledge identity and relationship agreement](principles.md#relationships-and-ownership) owns
the relationships permitted between and within layers.

## Semantic layout

Classify each material statement by the question it answers and preserve its qualifications. Choose
concept boundaries on that basis, even when the source document groups the material differently.

| Meaning | Owning concept |
| --- | --- |
| Why the product or a major area exists; intended outcomes and exclusions | Intent, with child Intents for coherent purpose areas |
| Who or what uses observable behavior | Consumer when a reusable identity is useful |
| Observable behavior and alternatives | Capability and Variant |
| Observable success/failure condition | Criterion |
| Value priority or design preference, with rationale | Principle at the layer whose decisions it guides |
| Family of architectural choices and a concrete alternative | Dimension and Option |
| Structural responsibility or interaction agreement, including binding protocol details | Component, Interface or Contract |
| Hard checkable guarantee and its applicability | Invariant |
| Concrete realization target and its mapping to code and configuration | TechnicalDesign |
| Bounded change toward a target | Specification |

Split a mixed document when statements have different purpose, owner, applicability, lifecycle or
retrieval needs. Group statements that answer the same durable question. An outcome does not become
a Dimension merely because alternatives are imaginable; a Dimension identifies an actual choice
family. A principle expresses priority, whereas an invariant is a hard condition. Preserve external
constraints in the owning Intent. Architectural choices reference the constraints they realize.
Avoid one concept per bullet, empty type placeholders and copying shared rules into each consumer.

Use semantic subject paths under intent/, capabilities/, architecture/, technical-design/,
specifications/ and editions/ as applicable. Intent areas may have independent child Intents;
Principles, Dimensions, Options and Invariants belong in their meaningful scope. Refinement is
metadata and a process rather than a directory layer. Classify material called direction by its
meaning.

Indexes point readers to the owning definitions. The concepts that receive the claims own them, and
their source references preserve provenance. Draft knowledge includes useful content and explicit
review status. After a split, compare the concepts with the source to establish coverage. Schema and
file layout checks alone cannot establish semantic completeness.

Durable concept boundaries help agents retrieve the current definition for a decision and trace its
qualifications and dependencies. The `knowledge-organization` skill applies this model to mixed
material. See [role and skill composition](../coordination/skill-composition.md#role-dependencies-and-loading).

Product owns requirements, model agreements, architecture, operation Contracts, TechnicalDesign and
Specifications for Centimane itself. Centimane assets own operational role and skill definitions. A
rendered skill contains its own procedure, applicable checks and conditional handoffs; it does not
carry a copied specification tree or require this Product bundle for Centimane to perform ordinary
consumer work. Consumer Product definitions and actual Planning assignments remain inputs to the
selected task. Shared distributable skills do not hard-code a private consumer bundle.

### Process and workflow placement

Ask who relies on the sequence and what it must guarantee. In a Capability, describe the
consumer-visible flow from its trigger to an observable outcome, including meaningful alternatives
and failures. In an Architecture Contract, define the shared process that participants must honor.
Include the relevant handoffs, required ordering or concurrency, decision authority, failure paths
and completion conditions.

Use a Criterion for a checkable outcome and a TechnicalDesign for the mechanisms that realize the
flow, such as queues, handlers or retry configuration. A Centimane skill owns the operational
instructions an agent follows to carry out its role. Keep the sequence in the body of its owning
concept. Reserve `depends_on` for genuine prerequisites and describe sequencing, parallel work and
wait conditions in prose.

## Consumer

A **consumer** is anyone or anything that uses a capability, including a human user, an API
caller or an integrating system. A user is a kind of consumer.

## Intent

Intents nest. A fictional library system might have a product Intent with separate child Intents for
lending services and collection stewardship.

An intent contains:

- **Purpose** (required) — the problem it solves and why it matters.
- **Consumers** (required) — who or what it serves.
- **Non-goals** (required) — what it deliberately will not do. *Why:* non-goals keep scope from
  growing unnoticed. An idea that conflicts with a non-goal stays outside the agreed scope unless
  the non-goal is changed. Changing a non-goal changes what the Intent means, so it is a
  [foundational change](../../intent/human-direction.md#consumers-and-goals).
- **Goals** — outcomes that count as success.
- **Constraints** — external limits: licensing, budget, platforms.
- **Intent principles** express priorities that follow from purpose, such as protecting safety over
  expanding reach.

## Capabilities

- **Capability** — the single term; capabilities nest. A sub-capability is a capability with a parent. "Feature" is not used.
- **Capability variant** — an alternative in consumer-facing behavior, such as borrowing a
  reserved book for pickup or delivery.
- **Acceptance criterion** — an observable success or failure condition the scoped behavior must
  meet to count as implemented. Each criterion has exactly one owning Capability and explicit
  applicability to one or more variants or configurations. Reuse across variants is by reference.
- **Dependency** — a product fact, such as loan renewal requiring the lending capability. Build
  order belongs in Planning.

A Variant defines a distinct consumer-facing behavior or outcome. An Option defines a design choice,
which may itself be observable through configuration, deployment or another interface. For example,
a library may use local or hosted catalog storage. If the choice also changes promised behavior,
describe that behavior in the Capability and its applicable Variants and Criteria, and record the
design choice in the owning Dimension and Option.

### Criterion properties

- **Classification tags** — optional tags such as integration or hardening can help find criteria. Check all applicable obligations, including untagged ones.
- **Manual flag** — for criteria requiring a human judgment, such as the legibility of a printed
  shelf map at its intended size. A person observes them; a manual flag alone is not evidence.
- **Accepted deviations** — a known, accepted failure recorded on the criterion with a short reason,
  for example, a label wraps at a supported screen width.
  [Product assurance](product-assurance.md#accepted-deviations-and-completion) owns when one may
  be accepted and removed.

## Architecture

- **Subsystem / component** — structural units. Components state which capabilities they realise.
- **Interface** — an entry point exposed by a subsystem or component. A system may have several.
- **Contract** — an agreement on behaviour and data between parties. An interface may implement more than one contract. Contributors agree on a shared contract before work that relies on it.
- **Dimension** — a family of architectural choices, such as catalog storage or search indexing.
- **Option** — a specific choice within a dimension, such as a single catalog store or
  replicated storage.
- **Invariant** — a hard, checkable rule. Scoped globally (every loan has a unique identifier)
  or per Dimension (every catalog storage Option preserves recorded loans during recovery). An
  Option may add guarantees but never weaken an invariant.
- **Architecture principle** — a technical priority, e.g. "prefer immutability".

### Principle placement

A principle sits at the layer whose decisions it guides. Its scope also informs decisions in lower
layers. An Intent principle guides choices about purpose and product priorities. A Behavior
principle guides consumer-observable tradeoffs. An Architecture principle guides choices about
structure and interactions. An Implementation principle guides decisions about code or
configuration. Use a separate `Principle` when the priority needs a reusable identity. Keep local
priorities in the prose of their owning definition.

### Quality attributes

No separate element; placed by scope:

- The **concern** (prioritize accurate availability over faster search results) is a principle.
- A system-wide **guarantee** (a confirmed loan remains recorded after recovery) is an invariant.
  Invariants stay true or false.
- A measurable **target** (catalog search returns results within 200 ms under the stated workload)
  is an acceptance criterion. Consumer-facing targets belong in criteria. Protocol constants and
  contractual bounds belong in contracts, which may reference the applicable criterion without
  copying its promise.

## Technical design

A technical design is a persistent description of the latest agreed target. It is not necessarily a
description of the currently implemented behavior. Its implementation status applies to that target.

The [Product lifecycle](product-lifecycle.md) describes how to assess its status.
[Retention](retention.md#exact-revisions) governs where to record exact Git revisions when a
decision depends on identifying the implemented scope.

## Specification

A specification describes a bounded change toward a technical design. It names the affected Product
concepts, requirements and constraints for that change. Planning can use this scope to coordinate
work. Enduring requirements stay in their persistent Product concepts.

## Editions

An **edition** (e.g. open source vs commercial) is a selection of capabilities and variants. Editions are a product fact, not a planning one. Behavioural differences between editions (e.g. a commercial-only limit) are modelled as capability variants so an edition can select them.

## Common fields and statuses

Use ordinary OKF `type`, `title`, semantic file path and optional standard `tags`/provenance. Custom `refinement` holds Idea/Anticipated/Sketched/Specified, separately from native OKF document `status` and `verified` metadata. Use native tags for criterion classification rather than introduce a duplicate classification field.

`required_in_parent` and `required_in_capability` are selection facts, not progress measures. On a Specified nested Capability/Component or Variant, explicitly establish whether that portion is required in its owner's declared scope; do not treat absence as false or make every discoverable alternative mandatory. More detailed configuration-dependent applicability remains explicit in Product prose and is considered when work selects the affected scope. The boolean is a general membership fact, not a substitute for those scoped judgments.

Criterion applicability is explicit at Specified: list the relevant Variant references and/or named configurations, with any finer condition in its body. Configurations are names defined in the applicable Product behavior context, not a new mandatory Configuration concept. A default case uses an explicit name such as `default`. Shared criteria retain one owning Capability; applicability can cross to a related Variant when the reviewed meaning justifies it, without copying the criterion.

`deprecated: true` marks a definition being retired; it is separate from refinement and
implementation, and omission means not marked deprecated. The [Product
lifecycle](product-lifecycle.md#deprecation-and-removal-conditions) owns what to state and check
before removal.

`implementation` follows [Implementation status](product-lifecycle.md#implementation-status).

## Requiredness and relationship meaning

The schema distinguishes creation from refinement. Exact ownership links (`Criterion.capability`,
`Variant.capability`, `Interface.component`, `Option.dimension`) are required at creation because a
record without its owner would have ambiguous meaning. Other cross-record collections allow empty
Idea and Anticipated records. At Specified, the author establishes the needed intent, realization,
design and obligation links. A Specified Specification needs at least one actual target design and
adequate bounded requirements. Schema cardinality alone cannot establish completeness.

`TechnicalDesign.realizes` identifies what it realizes; `options` identifies choices it uses. Do not duplicate the same Option in both unless it genuinely plays both distinct roles. Component→Capability and Interface→Contract are the authored realization and conformance directions. Inverse labels are generated incoming views, never another authored list. Edition selects Product members; Specification and Planning select/reference existing meaning rather than copy it.

A Principle has one required `layer`. An Intent principle may reference an Intent, and an
Architecture principle may reference a Dimension. State narrower Behavior or Implementation scope
in prose. Check that the declared layer reflects the decisions the principle guides.

## Tests

Tests identify the obligations they support and the claim/configuration checked. Assess a criterion
against its full applicable scope.
