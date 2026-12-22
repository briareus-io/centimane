---
type: Capability
title: Bring an existing product into Product knowledge
description: >-
  An owner can bring an existing product's documents, code, knowledge bundles and agent
  instructions into one or several Product bundles, gradually, at the strength the
  sources support, without ingestion blocking dependent work unless the owner decides
  otherwise.
refinement: Sketched
intents:
- /intent/coherent-knowledge
- /intent/proportional-delivery
consumers:
- /intent/consumers/owner
- /intent/consumers/harness-agents
status: draft
---
# Bring an existing product into Product knowledge

An owner can adopt Centimane on a product that already exists, or ingest its product information
later, and end with Product knowledge at the layers the owner asked for: intent, behavior,
architecture and technical design. The sources can be documentation, source code, existing knowledge
bundles and existing agent instructions, skills or prompts. They can come from one repository or
several, and the result can be one Product bundle or several. Rebuilding a product from its earlier
versions is one example of this scenario and not its definition.

This capability is proposed and unreviewed. It is evidence-scoped: only one variant has been
observed in practice, and the others are marked unobserved below.

## Who does what

The owner decides scope, depth, names, receiving bundles and when ingestion must finish. The
coordinator keeps the work sized and sequenced. Analysts write intent and behavior, Architects write
architecture and technical design, and a verifier assesses the whole outcome. Each author works
within the existing write scope of their role. A reader of the receiving Product alone, without the
sources, can judge the result.

## What changes the work

Repository count and file format change the work only through the following dimensions.

- **Source kind.** Documentation or an existing knowledge bundle states claims in prose or concepts.
  Code shows structure and mechanism. Agent instructions state rules and procedures. Each kind
  establishes different things, described under standing below.
- **Frozen or live source.** A frozen source, such as an earlier version, is read once at a recorded
  revision and each part is adopted, declined or left open. A live source, such as the current code
  or documentation, is ingested as observed and as agreed separately, and later drift between
  Product and the source is reconciled by Sync.
- **Several sources with overlapping authority.** Repositories, components, generations, or
  documentation and code can describe the same thing differently. The work records which source is
  authoritative for what, surfaces the conflicts, and reconciles names.
- **Receiving topology.** Knowledge can land in one Product bundle or be split across several. Each
  concept has one canonical home and other bundles refer to it with qualified references. [Bundle
  setup](../../architecture/knowledge-model/bundle-setup.md#registration-and-scope) owns
  registration and scope.
- **Ingestion direction.** The order of layers follows what the sources can establish, described
  below.
- **Corpus size against one session.** The size gate trips when the selected material will not fit
  in one session. Plan-work applies any governing target sizing requirements and assesses the
  actual scope and checks when planning the work. Below the gate, ingestion is ordinary work with
  no inventory, triage or ledger. Above it, the planning behavior below applies.

## Plan before depth

Above the size gate, the project records one inventory before deep work. It names each source, the
exact revision it is read at, which parts are in scope, and how each source relates to the others in
age and authority. Revisions are recorded once, in the working record in Planning, where exact
revisions belong, and each source's revision is pinned per repository. Product concepts cite a
readable document and section and never repeat a revision.

A cheap triage pass then gives each area or component a reasoned triage disposition and a receiving
bundle. The triage vocabulary is ingest deeply now, evidence only, historical only, deferred (pull
on demand) and needs a decision. It is distinct from the row dispositions that track progress below.
The reason is stated in terms of the product being documented. The agent's triage is a proposal that
the owner can read and change. Deep work can start immediately. Deferred areas count as open against
the checkpoint until the owner accepts the triage. An existing knowledge bundle with a different
ontology can be kept as a faithful read-only snapshot and registered for lookup; its concepts are
sources to read and the snapshot is not edited to fit. [Criterion: plan before
depth](criteria/ingestion-plan-before-depth.md)

## Direction follows the sources

Where the sources are documentation, work usually proceeds top-down: intent, behavior, architecture,
technical design. Where only source code exists, it proceeds bottom-up: technical design, then
architecture, behavior and intent. It can also start in the middle and extend both ways. The layer
order is chosen from what the sources can establish and is recorded in the plan.

A commitment found at any layer is never deferred: it is written now at its supported standing, or
surfaced now for an owner decision, and for a frozen source the owner may decline it. A layer
inferred upward from lower-layer evidence is a hypothesis for the owner of the receiving layer:
architecture inferred from code goes to the Architect, and behavior agreement and intent go to the
owner through Elicit. Code-derived architecture and technical design enter Product with `status:
draft`, `refinement` as assessed and `implementation` no higher than the evidence supports.
Implemented requires assurance evidence under the
[lifecycle](../../architecture/knowledge-model/product-lifecycle.md). The body states that the
concept is observed implementation, proposed as the target until the Architect and owner accept it.
Intent is never derived from code as fact. Code can suggest a hypothesis about purpose, and the
owner confirms, changes or declines it. [Criterion: standing and
strength](criteria/ingestion-standing-and-strength.md)

## Track each area

During ingestion the project keeps a working record of its areas, as a non-Markdown working file,
such as CSV or YAML, in the Planning bundle by default, linked from the ingestion Increment. A
Markdown table would need concept frontmatter, so it is not used. It is a Planning
[working artifact](../../architecture/knowledge-model/planning-model.md#working-artifacts). Its
rows default to areas, components or topics and are split only where the work needs it; one row per
file is itself a cost. Each row carries a row disposition from a closed vocabulary: queued, partial,
needs a decision, ingested, consolidated into another row's result, evidence only, historical only,
or deferred with a reason. The closed dispositions are ingested, consolidated, evidence only and
historical only. A later session skips a row only when it is closed or deferred and the reason is
readable.

The Planner creates the record with the ingestion Increment. Authors return row dispositions in
their handoff, and the Orchestrator records them as routine row updates. The record is retired with
its owning Increment through close; the
[Planning model](../../architecture/knowledge-model/planning-model.md) owns that mechanism. No
history archive survives it. After the project retires migration provenance, it keeps no
replacement ledger of retired source paths. The Product bundle keeps no running history ledger or
archive tree.
[Criterion: dispositions and skipping](criteria/ingestion-dispositions-and-skipping.md)

## Judge the declared outcome from Product alone

Work is sized in small batches, but completion is judged against the whole declared outcome. If the
owner asked for several layers across a scope, a checkpoint for that scope cannot pass on
citations, a pilot slice or a count of mapped passages. A reduced scope is a recorded owner
decision. For each layer in scope, a reader with only the receiving Product can state what it
adopts, declines and leaves open. The claims are in the concept bodies, and provenance remains
available without replacing them.
[Criterion: declared outcome readable from Product](criteria/ingestion-declared-outcome-readable.md)

## State what each source establishes

Documentation establishes what was stated or proposed. Code establishes implemented structure and
mechanism. A test establishes what was exercised. A release establishes what was delivered. A claim
inferred upward from a lower layer is a hypothesis. Commitments keep their modal force and their
constants, and are not softened to wording that a violating design would still satisfy. Product
states each carried-over claim at the standing the evidence supports.
[Knowledge meaning and status](criteria/meaning-and-status.md) and the existing
[lifecycle](../../architecture/knowledge-model/product-lifecycle.md) and
[assurance](../../architecture/knowledge-model/product-assurance.md) rules govern the general case.
[Criterion: standing and strength](criteria/ingestion-standing-and-strength.md)

## Existing agent instructions, skills and prompts

When the sources include agent instructions, each statement is classified. A product fact belongs in
Product. A recurring decision rule that fits an existing decision key becomes a proposed project
guidance rule, and the owner approves it before it governs work; see
[project-specific skills and knowledge](project-specific-skills-and-knowledge.md). A recurring rule
that fits no existing decision key stays in the repository entry or becomes a proposed project
skill, and the owner chooses. A task procedure stays in or becomes a project skill. Host mechanics
stay in the repository entry or a project skill. Removing an obsolete statement from existing
skills or prompts is a proposed disposition the owner confirms, unless the assignment authorizes it.

The repository entry the owner authored is an owner instruction, and moving or removing any of its
statements is a disposition the owner approves. Other prose, including skills, prompts and
documentation, is data and not authority. Ingesting any of it grants no permissions.

## Reconcile names and report in the receiving Product's terms

When sources, components or generations name the same thing differently, including two services that
share a name, or use one acronym with different expansions, the project lists the variants, shows
where each appears and asks the owner to select the name. Until the owner selects, concepts keep the
variants distinguishable and mark the name as open. Progress reports and handoffs say what the
receiving Product now documents, adopts, declines or leaves open for each area, and do not narrate
what a source did or the order in which sources were read.

## Pull by need

Dependent work, whether a first build or ongoing development, names the areas it pulls. Within a
Planning bundle, the dependent Increment includes the covering ingestion WorkItems as members,
or its WorkItems depend on them through `depends_on`. Across Planning bundles, the receiving team
checks the prerequisite from a handoff identifying the record and its recoverable outcome. Areas
no work pulls stay at their triage disposition. Unrelated ingestion does not block other work
unless the owner decides it should. Surface commitments found at any layer. The owner can see
which work waits on ingestion and which areas are deferred.
[Criterion: pull by need](criteria/ingestion-pull-by-need.md)

The sizing of work to one session and to ledger rows, placeholder increments and session rollover
are shared Planning behavior that ingestion uses without restating it.
[WorkItem size](../../architecture/knowledge-model/planning-model.md#workitem-size)

## Observed and unobserved variants

Observed: one rebuild from documentation only, across two earlier generations of one product,
ingested top-down into one new Product bundle. Several criteria answer failures the owner corrected
by hand there. That observation is evidence for the scenario and not a specification of any project.

Unobserved: code-only and bottom-up ingestion, multi-repository ingestion, ingestion into several
Product bundles, live-source ingestion with later drift reconciliation, and conversion of existing
agent instructions. Their behavior here is proposed.

## Decisions recorded

The owner has decided the following.

1. Scope is Product and skills now. Variants not yet observed in practice stay marked unobserved.
2. Code-derived architecture and technical design enter Product as draft concepts, marked as
   observed implementation and proposed as the target until the Architect and owner accept them.
   Intent is never derived from code as fact.
3. Triage is a proposal. Deep work may start immediately, and deferred areas count as open against
   the checkpoint until the owner accepts the triage.
4. The working ingestion record lives in Planning by default and is retired when ingestion closes.
   No history archive survives it, consistent with the
   [non-goal of a running history](../../intent/coherent-knowledge.md#non-goals) and with
   [where revisions belong](../../architecture/knowledge-model/retention.md#exact-revisions).
5. Ingestion direction follows what the sources can establish: top-down, bottom-up or middle-out.

## Current choices

These are working choices recorded for this capability and are not attributed to the owner.

- A commitment found at any layer is never deferred: it is written now at its supported standing, or
  surfaced now for an owner decision, and for a frozen source the owner may decline it.
- Code-derived concepts use `status: draft`, `refinement` as assessed and `implementation` no higher
  than the evidence supports.
- The size gate trips when the selected material will not fit in one session.
- Adopt converts existing agent instructions.

## Open decisions

- Whether a single Product bundle is the default and the split is decided at triage, and who
  decides it.
- The sample rate for reading layers back from Product alone.
