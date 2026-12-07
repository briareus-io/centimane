---
type: Contract
title: Knowledge identity and relationship agreement
description: Bundle boundaries, identities and relationship direction.
refinement: Sketched
status: draft
---
# Knowledge identity and relationship agreement

These conventions connect a project's Product and Planning bundles, the optional Centimane asset
bundle and any knowledge bundle the project supplies for its technology stack. The detailed
lifecycle rules each have one authoritative home.

## Authoritative definitions

| Concern | Authoritative document |
| --- | --- |
| Purpose, goals, constraints and non-goals | [Intent](../../intent/harness.md) |
| Product concepts, semantic layers and canonical relations | [Product model](product-model.md) |
| Refinement, implementation, aggregation and retirement | [Product lifecycle](product-lifecycle.md) |
| Evidence applicability, deviations, invariant-failure boundary and validation judgments | [Product assurance](product-assurance.md) |
| Roles, authority, change reconciliation, workflow, evidence and skill composition | [Role and decision authority](../coordination/role-authority.md), [change reconciliation](../coordination/knowledge-lifecycle.md), [Centimane coordination model](../coordination/workflow.md), [evidence](../coordination/evidence.md), [role and skill composition](../coordination/skill-composition.md) |
| Purpose and scope of Planning | [Planning purpose](planning-model.md) |
| Planning record identity | [Planning identity](planning-identity.md) |
| Defect and lesson meaning | [Defects and lessons](feedback.md) |
| Record baselines and recoverable removal | [Retention](retention.md) |
| What a result reports and attribution | [Evidence](../coordination/evidence.md) |
| Knowledge representation | [Knowledge representation](../dimensions/knowledge-representation.md) |

Examples exercise these definitions; they do not introduce schema, command syntax or new rules.

## Bundles and identity

A project's Product knowledge and its Planning records are held in separate OKF bundles ([separate
knowledge ownership](../invariants/knowledge-ownership.md)). A project needs a Planning bundle once
it keeps a Planning record ([Planning purpose](planning-model.md)). A dedicated Centimane source
bundle is optional. The [composition agreement](../assets/composition.md) defines one logical model
with either file-backed or optional Centimane-bundle sources and explicit replacements and additions.
The Centimane authoring repository uses its Product and Planning bundles to develop those assets.
Consumers use their own bundles. A project can register several Planning bundles, with one
canonical target selected for each Planning operation. A project may add knowledge bundles for
its technology stack.
[Consumer bundle setup and compatibility](bundle-setup.md)

Product concepts use human-readable semantic bundle-local paths as OKF identities, as the [OKF
option](../options/knowledge-representation/okf.md) defines. A title change need not rename a path.
Renaming a path follows [change reconciliation](../coordination/knowledge-lifecycle.md); historical
references retain path and revision context.

[Planning record identity](planning-identity.md) defines how Planning records are identified.

When a later decision depends on evidence, record the material facts and their scope. See the [evidence agreement](../coordination/evidence.md).

Cross-bundle identities include bundle identity. Paths, URLs and artifact locations can help locate
material in technical design, execution and evidence. Concept references still require concept
identity.

## Relationships and ownership

A Product concept defines its meaning independently of lower Product layers. Realization points from
lower-level detail to higher-level meaning. A Markdown link may help readers find related material
in a lower layer while the higher-layer definition stands on its own. The table below names the
relationship meanings and their directions. The Product ontology defines the typed fields.

### Bundle boundaries

- [Separate knowledge ownership](../invariants/knowledge-ownership.md) governs references between
  Product and Planning. In addition, Planning may reference adopted Centimane assets and their
  revisions, and Product does not depend on Centimane asset files to define its behavior.
- Project-specific skills may reference the project's Product concepts and knowledge bundles. Shared
  Centimane skills do not depend on any one project's Product or knowledge bundles.
- Centimane asset definitions do not reference live Planning tasks, assignments or evidence. Adoption
  configuration and Planning records hold runtime selection and execution. Generated files do not
  introduce a reverse authoritative dependency.
- When the optional Centimane source bundle is absent, assets remain identifiable through their actual
  source or distribution. Planning may record a distribution/asset identity as adoption metadata; it
  must not pretend that identity is a resolvable OKF concept link when the source bundle is
  unavailable.

These rules govern what a concept's meaning depends on. They do not prevent Centimane's own Product
bundle from describing Centimane behavior.

### Product and planning relation meanings

| Meaning | Canonical direction | Constraint |
| --- | --- | --- |
| Decomposition | Child → parent | Acyclic ownership tree within the relevant hierarchy; reverse child lists are generated |
| Requirement ownership | Criterion → owning capability | Exactly one semantic owner; application to one or more variants is explicit |
| Criterion applicability | Criterion → applicable variants/configurations | Reference shared requirements rather than copy them; cross-capability guarantees can be owned by an appropriate common scope or promoted when their meaning warrants it |
| Realization | Component → capability; technical design → architecture/contracts | Lower-level realization references higher-level meaning, not the reverse |
| Interface ownership and conformance | Interface → owning component; interface → implemented contracts | Ownership is distinct from a contract shared by multiple implementers |
| Change definition | Specification → target design and affected product obligations | A change definition does not own the enduring requirements it references |
| Selection | Edition → selected capabilities/variants; Increment → selected Specifications | Selection identifies applicable scope without making higher-level meaning depend on lower-level detail |
| Dependency | Dependent → prerequisite | Dependency is not ownership; planning execution dependencies are acyclic, while product mutual dependencies require explicit semantics rather than a blanket cycle ban |
| Work scope | WorkItem → Specifications it contributes to | The WorkItem body describes the assigned portion. [Planning scope and completion](planning-model.md#scope-and-completion) |
| Evidence and defects | Execution evidence or defect → affected Product scope | Preserve attribution and actual scope. |
| Asset composition | Local binding/asset → reused asset and relevant Product facts | No silent reverse link or automatic override; logical composition rules belong to the [composition agreement](../assets/composition.md), with concrete realization in TechnicalDesign |

Store each relation once in its canonical direction. Generated reverse views and caches are allowed,
but are not separately editable truth. When two relations point in opposite directions, use their
semantics and the bundle rules to decide whether they duplicate each other. Same-layer relations and
selections follow their defined semantics and preserve the independence of higher-layer meaning.

Capabilities may share a criterion across variants while keeping one owning capability and explicit
applicability. Reuse alone does not turn a criterion into an invariant. A genuinely cross-cutting
guarantee can be promoted or placed at a common owning scope after semantic review. Do not
automatically copy or promote a criterion merely because it is reused.

### Ownership responsibilities

1. Authoritative definition and semantic owner: one canonical record for a concept, with a parent or
   owner where the concept type requires it. A criterion's owning capability and a work item's
   owning increment are different domain relations. Not every root concept needs an artificial
   parent.
2. Authorized writer: the harness role allowed to change the record under [role and decision
   authority](../coordination/role-authority.md#roles). Multiple agents can perform that role; their
   writes still need coordination.
3. Assigned actor: the agent instance or human currently responsible for an execution item or claim. Assignment does not grant new authority or redefine product ownership.
4. Decision authority: the role or human permitted to authorize a substantive choice given its effects. Approval does not automatically grant document write scope.

For example, a criterion belongs to a capability, is authored through the analyst role, may be
checked by an independent verifier when required, and may receive a deviation accepted by the
applicable authority. Those are separate relationships, not competing owners. Librarian updates to
status do not transfer authorship of the requirement.

The bundle boundaries and relationship directions above govern semantic modeling. They do not change
the write scopes or decision authority defined in [role and decision
authority](../coordination/role-authority.md).

## Vocabulary and abstraction

- Consumer-facing acceptance targets belong in criteria; protocol constants and data bounds belong
  in their owning contracts. Contracts may reference applicable criteria without copying their
  promises.
- Specification means a bounded Product change definition in ontology discussions. Use design,
  requirement or document for those distinct concepts.
- Refinement states are defined in [Product lifecycle](product-lifecycle.md#refinement-status).
- Task complexity describes the assignment. A model tier names a set of host-specific bindings.
  A model binding pairs a model and effort on a host. Model selection chooses the binding,
  using a model tier when policy calls for one. Role selection chooses the eligible fixed role.
  Use variant for consumer-visible alternatives, option for architectural alternatives, and
  phase for workflow steps. [Model selection](../dimensions/model-selection.md)
- The [invariant failure policy](product-assurance.md#invariant-failure-policy) governs failed
  invariants.

## Decision guidance

Architectural priorities are owned by [Architecture and
Implementation](../principles/architecture-and-realization.md) and [stable reference
direction](../principles/stable-reference-direction.md). Intent decision priorities are defined in
the Intent principles. Knowledge truthfulness, ownership and execution boundaries follow the Product
and Planning model agreements, [role and decision authority](../coordination/role-authority.md) and
the [workflow contract](../coordination/workflow.md); these conventions do not create a second copy
of their detailed lifecycle rules.
