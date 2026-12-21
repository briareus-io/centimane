---
type: Skill
title: Knowledge organization
description: >-
  Recommend where source claims belong in a knowledge bundle, when to split or merge
  concepts, and how to link or compare their meanings.
resources:
- source: resources/procedures/project-guidance.md
  shared: true
sources:
- id: product-model
  resource: okf://product.main/architecture/knowledge-model/product-model.md
- id: planning-model
  resource: okf://product.main/architecture/knowledge-model/planning-model.md
- resource: okf://harness.assets/resources/procedures/project-guidance.md
  id: procedure-project-guidance
---
# Knowledge organization

Use this skill to organize selected source material or to compare and reorganize existing concepts.
Start with the question or decision the knowledge must support. Load the selected bundle's guidance
for types, status, references and authorized writers. Use native OKF to inspect existing concepts
and their relationships. Return a read-only recommendation. The calling role uses it within its
existing authority for authoring, review or reconciliation.

Use {{resource:resources/procedures/project-guidance.md}} as consumer `knowledge-organization`.
Resolve `knowledge-curation` before recommending a glossary, owning concept, relationship
or retrieval path. Resolve `external-source` before relying on an external source.

## Synthesize claims

Read source bodies and identify the actor, trigger, behavior or guarantee, conditions, exceptions,
source and scope of each material claim. Group claims that answer the same durable question; retain
qualifications and counterevidence rather than concatenating source summaries. Distinguish an agreed
requirement or target from an observed implementation, a historical account and an unresolved
proposal. A source may support one claim but not another. Preserve source provenance and uncertainty
at the concept that owns each claim; an existing status, a code path or a structural check alone is
not proof that a behavior has executed. If sources conflict, identify their claims and authority,
context and dates, and route unresolved meaning to the responsible owner. Do not choose the newest
source automatically or silently rewrite agreed intent to match behavior.

Give each rule, grammar or representation one authoritative home. Ask which concept would change if
the decision changed. Link other readers there and explain their local consequences. Repeat only the
detail needed to use the receiving concept. Preserve distinct obligations even when they occur in
one narrative.

Each source kind establishes different things. Documentation establishes what was stated or
proposed. Code establishes implemented structure and mechanism, never intent. A recorded test
establishes what was exercised, and a release record what was delivered; call something shipped only
with release evidence. Architecture, behavior or intent inferred upward from lower-layer evidence is
a hypothesis for the receiving layer's owner, not a fact. Keep a commitment's modal force and
constants; ask whether a design that violates it could still satisfy the wording, and if so
strengthen the wording or mark its strength uncertain. Write code-derived architecture and
technical design as draft (`status: draft`, `implementation` no higher than the evidence supports;
Implemented only with assurance evidence), with a body that states the observed implementation
proposed as the target until the Architect and owner accept it. Layer order follows what the
sources can establish.

## Classify by purpose before choosing paths

A source document can mix several kinds of knowledge. Classify its claims rather than reproducing
its headings or assigning one type to the whole file:

| Claim purpose | Receiving concept |
| --- | --- |
| Durable purpose, outcome and explicit non-goals | Root or independently meaningful child Intent |
| Who consumes an outcome | Consumer |
| Architecture-independent priority or tradeoff | Product Principle |
| Observable behavior and success condition | Capability, Variant or Criterion |
| Structural tradeoff or universal technical guarantee | Architecture Principle or Invariant |
| System structure, interactions or design-shaping technology choice | Architecture concept |
| A variation axis and its supported alternatives | Dimension and Option |
| Implementation mechanism, code mapping or bounded change | TechnicalDesign or Specification |
| How an agent performs one task | The owning skill's procedure |
| A recurring decision rule for this project | Owner-approved project guidance rule keyed to a decision, placed per “Place a learned rule”; a rule fitting no decision key stays in the repository entry or becomes a proposed project skill, as the owner chooses |
| Assignment, delivery or observed execution evidence | Planning or the actual evidence source |

A child Intent should answer a distinct durable question and reference its parent. A dimension needs
a meaningful choice axis; a principle needs the tradeoff it guides. Preserve qualifications and
sources at each owner. Review all source claims against the receiving concepts and identify any
unmapped, uncertain or intentionally retained material. Content analysis precedes file layout.

Architecture may name technologies and precise contract details when they shape the design or are
binding on a consumer. Record the reason and consequences of such choices. Technical Design maps the
agreed decisions to an implementation, including its repositories, packages and configuration. The
following hypothetical examples illustrate the boundary:

| Architecture | Technical Design |
| --- | --- |
| A supervisor isolates failed jobs from their siblings and owns restart decisions. | Supervisor module, child specifications and restart settings. |
| Events have stable identities and may be delivered more than once. Consumers can deduplicate them. | Event schema file, ID assignment package and deduplication constraint. |
| Extensions run on the JVM because the host loads them through an existing Java interface. | Interface package, extension loader and compatible build configuration. |
| A cancellation acknowledgment guarantees processing has stopped. | Endpoint, handler, termination call and acknowledgment test. |
| The ledger service is the sole writer. Reporting reads a projection that can lag. | Projection worker repository, updated tables and polling configuration. |

### Place workflows and processes

Ask who relies on the sequence and what it must guarantee. A Capability can describe a consumer's
end-to-end flow from trigger to observable outcome, including alternatives and failures. A Contract
can describe coordination among participants, including handoffs, required ordering, decision
authority and completion conditions. Keep the sequence readable in its owning concept. A Criterion
captures a checkable outcome. Technical Design maps the flow to implementation mechanisms such as a
queue, handler or retry configuration. A skill gives an agent instructions for its own role.

Use `depends_on` for genuine dependencies. Describe sequencing, parallel execution and waiting
conditions in the owning concept's body.

The following hypothetical examples illustrate how one narrative can have more than one owner:

| Flow | Capability | Contract |
| --- | --- | --- |
| Checkout | A shopper submits payment and learns whether the order is confirmed or pending. | If confirmation promises a stored order, checkout waits for order management acknowledgment. The agreement identifies who resolves a successful payment with an unconfirmed order. |
| Delegated work | A user requests an outcome and receives a summary identifying completed and unresolved work. | The orchestrator dispatches subtasks in parallel and waits for the required results. Workers return results against assigned success conditions. The agreement identifies who evaluates results, which subtasks must succeed and when the orchestrator may declare completion. |

## Choose useful boundaries

Choose human-meaningful names and semantic paths that make a concept discoverable by its subject. An
index or overview helps readers find scopes; it should name and link the owners of substantive facts
rather than create a second authoritative copy. Follow the selected Product manifest layout for new
and migrated concepts. Identify the material claims, context, qualifications and provenance the
authorized writer needs to make each receiving concept stand on its own. Recommend relationships to
shared obligations or dependencies so consumers can use their owning definitions.

Split when claims have materially different owners, lifecycle, applicability, implementation state
or retrieval needs; preserve all obligations and references when doing so. A size concern may prompt
inspection, not an automatic split. Merge overlapping claims only when their scope, authority and
lifecycle actually align, and reconcile incoming references and provenance. Do not split a proposed
feature merely because it depends on a shipped primitive. Keep durable Product meaning in Product
and execution records in Planning, with the existing reference direction and authorized writers.

## Compare related concepts

For a decision or reconciliation, choose comparison axes that answer the actual question: for
example actor, trigger, guarantee, applicability, failure behavior or evidence. Identify the
selected concepts and source for each finding. Mark a missing fact unknown and say what would
resolve it; distinguish missing knowledge from an unexecuted test. Describe a common guarantee only
when its owner and supporting sources establish it across the stated scope. Record meaningful
differences and exceptions at their respective owners; a comparison or shared name does not impose
common behavior or turn a bounded selection into an exhaustive inventory. Revisit affected
comparisons when source meaning changes.

## Return the placement recommendation

For each material claim, identify its existing or proposed owner and the evidence supporting that
placement. Explain any useful splits, merges or relationships, and surface conflicts, uncertain
claims and coverage gaps. Give the result to the caller for its current task, or to the user when
invoked directly.

## Worked example: replacing feature logic

Suppose implemented feature logic A is replaced by agreed logic B. While A still serves a supported
scope, describe that actual behavior and its applicability alongside B as the target, with their
implementation and evidence states. Once B covers every supported case and no current decision,
obligation or unfinished work relies on A, recommend updating the owning Product concepts to B and
removing the obsolete A description after checking affected references. The previous definition
remains recoverable through Git where the bundle is versioned there.

## Migration source links

Identify citations, verification inputs and evidence that current knowledge depends on. When the
assignment asks to retire migration-only provenance, identify eligible entries for the authorized
writer and recommend preserving the evidence current knowledge still needs. Compare material source
claims with their receiving owners so the writer can establish what still needs to be preserved.
