---
type: Capability
title: Use project-specific skills and knowledge
description: >-
  Agents can apply a project's technology skills, knowledge and optional workflow
  guidance alongside the shared Centimane installation.
refinement: Sketched
intents:
- /intent/lighter-harness
consumers:
- /intent/consumers/owner
- /intent/consumers/harness-agents
status: stable
sources:
- resource: okf://product.main/intent/lighter-harness.md
---
# Use project-specific skills and knowledge

A project can supply skills and knowledge alongside the shared Centimane installation. On an
assignment that involves a particular technology, the agent can follow the applicable project skill
and apply the project's definitions that govern the result. A maintainer can add support for a new
technology while continuing to use the same shared Centimane installation.

A project can declare zero or more guidance bundles for a target, including repository-local
guidance and bundles shared across a team or project. A guidance registration in the target's
catalog declares that bundle for discovery. An author can maintain a rule there or reference its
existing owning source. When a skill knows to check project rules for a decision, it does so before
making that decision in both direct use and managed handoffs. Users describe the work and its target
in project terms, and the skill identifies the decision and looks up project rules.
[Project guidance selection](../../architecture/coordination/skill-composition.md#select-project-guidance)

## Find skill decisions and project rules

A maintainer or agent can use the standard discovery entry point without knowing a decision key. For
the selected target, the result shows which decisions skills consult guidance for, where those
decisions are declared, and which project rules are candidates. A decision can appear with zero
enrolled candidates. Each candidate identifies its owning bundle and local concept ID so the reader
can find the source even when several bundles use the same local ID.

The [common discovery design](../../technical-design/runtime/project-guidance.md#common-discovery-design)
describes this intended entry point. The shipped
[structural checker](../../technical-design/runtime/project-guidance-cli.md#invoke-the-structural-checker)
uses `centimane guidance check --target "$PWD"` for an authoring check.

A reader can narrow discovery by decision or skill. A bundle can offer additional filters over the
guidance it owns. An agent uses known affected paths to assess rule applicability. The discovery
result shows the scope and coverage of each selected bundle, including unavailable or incomplete
sources. An empty complete selection and an incomplete result convey different facts. A candidate
found in a readable bundle can help the reader identify what to check. Relying on it for a decision
still requires resolving all sources that could govern that decision.

During ordinary work, the shared workflows that change, judge, plan or route work look for
project-declared decisions before their first affected choice. A decision declared by a project
skill can therefore govern the result even when the shared workflow does not know it. The agent
consults and applies the rule through the declaring project skill. If that skill is unavailable or
the action needs authority the agent lacks, the affected action waits and the agent reports it. A
result with an unavailable source grants no default.

The applicable set follows each decision's target. For work spanning repositories, discovery uses an
explicit target for each decision. If a bundle owned by the coordinating project also governs
another repository, that repository can declare it in its own catalog. If the agent cannot establish
the target or its governing sources, it identifies the information needed and leaves the dependent
decision open. Independent work can continue within existing authority.

A maintainer can add or change guidance while continuing to use the installed shared skills.
Installed Centimane procedures remain available independently of any registration for Centimane
asset sources. When a complete lookup of currently validated sources finds no applicable rule, the
agent uses any established shared default for that decision and applies independently governing
rules. Managed model selection requires an applicable owner-selected model and effort, which can
come from a shared team policy the target has chosen. The agent distinguishes rules that apply,
rules outside scope and unresolved candidates. Invalid selection metadata, incomplete results or a
required source or passage that cannot be established leave decisions that may depend on them open
unless an applicable fallback is permitted. The agent reports the gap and continues eligible
independent work. Discovery and consultation are read-only. Agents use the findings within their
existing role and assignment authority, including when a Planner carries an applicable rule into a
handoff or an Advisor uses it to explain a recommendation.

When guidance from several sources applies, agents use compatible obligations together. A project
can select an alternative within the scope allowed by a shared default. A scoped exception takes
effect when the governing rule allows it. When requirements conflict, agents identify the passages,
the affected decision and who can resolve it. The effective selection is traceable to the target
and the governing sources.
[Applicable project guidance](criteria/applicable-project-guidance.md)

A project can name when to use an available skill outside Centimane. The guidance can distinguish an
optional aid with an available fallback from a prerequisite for a particular result. If a
prerequisite is unavailable, the agent reports which result still depends on it and continues
independent work within its authority.

Projects customize shared workflows through their applicable guidance and can supply their own
skills. Centimane delivers the shared skills and roles through the marketplace.
[Marketplace distribution](../delivery/harness-distribution.md)

## Example of shared project guidance

In a hypothetical migration project, concurrent operation of old and new application versions
is a reason to assess a database migration as high complexity. Ordinary model selection and
calibration assess a matching task the same way and can identify the model selection policy, its
referenced classification guide, and the selected model tier and host pair. If the maintainer revises the guide's criterion,
both use the revised criterion on subsequent assignments. A project can adopt a common policy
from a team it works with and use a permitted local classification or pair for work in its own
repository.
[One rule across workflows](criteria/applicable-project-guidance.md#one-rule-across-workflows)

## What a project can specify

Centimane documents the kinds of project guidance it supports, the decisions each skill consults
guidance for, when it checks and what the rule can change. The maintainer can use the authoring
documentation and supplied ontology to express a rule that differs from the supplied examples.
Authoring checks identify invalid selection metadata, keys that no skill declares it uses and
unresolved governing references. A rule describes its decision and any limits on which skills use
it, target scope and applicability conditions, its owner or owning source, and the obligation,
allowed choice or preference it supplies. The owning definition carries any required ordering or
exception and identifies who can resolve a disagreement. A project can describe its rule and
rationale in prose alongside the structured information used for discovery.

A project skill can introduce a documented decision key and declare where the skill consults it. The
author can identify the skill that uses the key. Shared skills retain their established decision
meanings. One rule can support several decisions while limiting a provision to a particular workflow
or stage.

For example, a model selection policy identifies when Orchestrate and Calibrate use it, supplies the
model and effort selection, and refers to the owning classification criteria when it needs them. A
validation rule identifies when Build selects a check, which evidence Verify needs and what
compatibility obligation that evidence supports. An author can compare these examples with the
documented kinds to find where a project rule belongs. The following hypothetical examples
illustrate possible uses.

| Guidance | Example |
| --- | --- |
| Complexity and precedent | The Orchestrator sizes a change using comparable cases the project handled directly or coordinated across teams, with the reason for each choice. |
| Architecture constraints and analysis questions | For a schema change, the Analyst asks whether the previous application version can still write. The Architect checks the project's compatibility decision when refining the change. |
| Skill selection | A project can name when a Centimane, project-owned or otherwise available skill applies. In one project, schema changes trigger a migration-testing skill supplied by the database team. |
| Acceptance evidence | For an exported format change, the Analyst identifies the oldest supported reader, the Builder runs the compatibility check and the Verifier assesses the retained result. |
| Decision ownership | The Analyst or Architect routes a change to public terminology to the product owner and routes a subsystem's internal naming to its maintainer, within the existing decision authority. |
| Supported environments | The Planner and Verifier use the project's supported upgrade paths to size the work and select the versions to exercise. |
| Sources of truth | For an API contract change, the Architect consults the published definition owned by a sibling repository and identifies the affected consumer. |
| Deliverable conventions | The Builder prepares release notes for a user-visible CLI change with the old invocation, the new one and the effect on existing scripts. |
| Decision priorities | Projects can specify which trade-offs to favor for any applicable decision, where the priority applies, and who can decide exceptions. For example, an Analyst might favor preserving an existing client workflow when defining scope, while an Architect might favor recoverability when several background-export designs meet the requirements. |
| Product vocabulary and boundary examples | Analyst consults the Product definition, including an accepted example and a near miss, to interpret a recurring request consistently. |
| Investigation and verification methods | Explorer identifies the real entry point and an observation that distinguishes likely causes. Builder and Verifier use the project's representative fixture and distinguish product failures from unavailable test infrastructure. They can identify when an observation can be reused for the same candidate. |
| Audit scope | Surveyor uses the project's saved selection of supported editions and published contracts and can explain which editions the audit covered. |
| Calibration cases | The project explains which recurring assignments represent the work and how rework, elapsed time and cost inform the model selection decision. The owner selects the actual comparison. |

## Project architecture and knowledge organization

The Architect can use project guidance to author or refine design principles and architecture
patterns in the project's Product knowledge. A principle records the tradeoff it guides, such as
favoring recoverability for background exports. A pattern records where an approach fits, why it
fits, and when to reconsider it. For example, a background export uses a durable job record when
callers must be able to resume after disconnecting.

The Knowledge Organization skill can recommend where the local glossary, owning definitions and
relationships belong and how readers can find them. The authorized writer updates the governing
concept or bundle guidance. For example, the glossary points to the Product concept that defines a
supported reader, and a saved bundle query finds the compatibility criteria for each edition.

Project knowledge guidance can also specify what to ingest, when to ingest it and which sources to
consult. It can describe what a source status means, where the resulting knowledge belongs and what
provenance survives an update. A shared workflow can apply these conventions directly when it
already covers the work, without a separate project skill. A project skill can supply procedures
such as token-based authoring, custom commands or publishing generated views when those steps are
part of the project's workflow. Bringing an existing product into Product knowledge is a
specific case described in
[Bring an existing product into Product knowledge](bring-existing-product-into-knowledge.md).

## Delivery planning and review routing

A project can identify when the effect of a change warrants a different delivery or review path. For
example, a one-line change to a jointly owned export format needs compatibility review from the
downstream maintainer before rollout. Orchestrator routes the compatibility question to that
maintainer, and Verifier can identify which acceptance decision uses the review. Planner accounts
for the dependency when the work needs sequencing or a handoff. The existing role authority and
independence requirements govern the work.

A project can identify review dimensions for recurring changes and explain when each dimension
matters and what it should examine. In a hypothetical service project, a change to request
handling could warrant security and performance perspectives. A Product proposal could warrant
quality and completeness perspectives. Orchestrator uses the relevant dimensions to scope the
review, while the decision-maker retains the selection and the independent assessment capability
governs how judgments are formed and reported.
[Independent assessments](../coordination/independent-assessments.md)

A project can describe when to use a planning approach, which approach to use by default when the
request and Product direction leave the choice open, and what that approach means for the project's
scope, sequence, completion checks and deferrals. For example, a cross-repository export change
could use a steel thread to resolve integration risk first. The project could say which trigger,
reader and observable result make that path representative. Planner can combine approaches that
serve the same outcome and uses the established Product direction to settle the scope. In the export
example, the first slice exercises a shared fixture against the downstream reader before broadening
the change. The handoff identifies the governing contract, the expected observation, and the
downstream decision a fresh contributor needs. Orchestrator uses the review trigger and named owner
to route that decision when the slice reaches it.

## Delivery steps before completion

A project can specify what its delivery workflow expects before work is considered complete.
For example, a team might expect an open pull request before marking a code change ready for
review and expect a merged pull request before marking its tracker item done. Guidance can
identify the trigger, responsible actor, destination, expected result and evidence of the result.
If the pull request exists and the tracker update is still pending, the agent can report both
outcomes and resume from the existing pull request. The actor uses existing authorization for
each external action and reports any required step that remains open.
Retirement of an eligible Planning record through Close follows its own reference and evidence
requirements.
[Record baselines and recoverable retention](../../architecture/knowledge-model/retention.md)

## Recording acceptance evidence

A project can define the observations a reviewer needs for a particular change and the evidence a
later reader needs to make a decision or resume work. The guidance can say what to record, where to
find supporting material, and which details the record must retain for the result to remain
recoverable. A project may supply an example or a reusable template for relevant Planning records.

For work recorded in Planning, a reader can identify the candidate, check, observed outcome,
contributors and material limits, and recover the supporting evidence when needed. Use structured
frontmatter for evidence consumed by queries or workflow steps, including exact revisions where
required. Use the body to explain what the evidence establishes and refer to recoverable supporting
material. The amount of detail follows what the reader or workflow needs. If supporting information is
external, a compact local observation can identify the relevant source and what it established
within the applicable evidence and retention rules. A template can help record those details.
[Evidence for change outcomes](../../architecture/coordination/evidence.md) ·
[Record baselines and recoverable retention](../../architecture/knowledge-model/retention.md)

## Where a learned rule belongs

When work shows that a rule would improve later tasks, the agent places it at the narrowest level
that covers every task it should govern and has a maintainer:

1. **WorkItem body** for facts about one contribution, such as its local findings or the point to
   resume after an interruption.
2. **Increment body** for a working method its members share, under a `Method` heading. Members
   declare that heading in their `reading`. The method ends with the Increment unless someone
   carries it forward.
3. **Project guidance** for a method that governs a class of work across Increments. Its
   applicability describes that class, and its text names no Planning IDs, ledger groups or other
   artifacts owned by one Increment.
4. **Lesson** when how widely the finding applies is still uncertain. A later task promotes it with
   evidence.
5. **Canonical harness** when the method applies across projects.

Placing text in a WorkItem or Increment body is a Planning record update. The Planner, or the
Orchestrator for a routine update, makes it within the assignment and reports the placement; other
agents propose it. Before creating or changing a project guidance rule or a canonical harness rule,
the agent asks the owner unless the owner already gave the text and its level. It also asks when two
levels are plausible and the choice changes which tasks the rule governs.

For example, a review of an ingestion batch finds that topics drifted away from queued ledger rows.
The topic-selection rule names the ingestion Increment's ledger groups, so it goes into that
Increment's `Method` section with a `Review at completion:` line. Other Increments in the
project continue without it. At completion, the owner receives a recommendation to keep the rule for
similar Increments, widen it to project guidance or retire it.

## Rechecking changed guidance and recovering earlier decisions

A project can explain which open decisions to recheck when guidance changes and which evidence
remains useful for past decisions. During Sync, the Librarian identifies affected consumers and
records which checks still support their decisions. If the project adds a supported reader version
for work already in progress, open acceptance decisions may need a new check. The earlier result
still establishes what happened for the version it exercised.

Before an eligible Planning record retires through Close, the Librarian reconciles links and
checks that surviving consumers can recover the governing revision and evidence they still rely
on. For example, a reader of a surviving Increment can recover the earlier compatibility check
and its limits after the WorkItem retires. The existing retention rules govern what must stay recoverable.
[Guidance changes during work](criteria/project-acceptance-evidence.md#guidance-changes-during-work)

## Guidance across repositories

Repositories in a project can maintain different local guidance while selecting shared guidance from
its owning source. In a cross-repository assignment, an agent identifies the target of each decision
and selects guidance under that target's effective configuration even if the session began
elsewhere. The same target uses the same governing sources when launch settings differ. A source
whose effective selection cannot be established leaves its dependent decision open. For example, the
agent can use a consumer repository's test conventions and the producer's published Product contract
for a consumer compatibility decision. A producer-only assignment can select a different set for its
own decisions. The handoff preserves the selected target, guidance sources and unresolved
dependencies so the receiving agent can explain the decision and apply current guidance. When host
discovery depends on the target checkout, establish that context or hand the work off there.

The repository entry or project guidance can document where routine work launches, where
cross-repository work is coordinated, where the catalogs live, and which dependencies their
registrations are intended to cover. Each catalog configuration owns its actual registrations.
The documented conventions can refer to those registrations at their source.
[Consumer bundle setup and compatibility](../../architecture/knowledge-model/bundle-setup.md#repository-catalogs-and-cross-repository-assignments)

## External sources and integrations

A project can tell agents where to obtain additional information, when it applies, and how to use
it. The guidance can identify the source's owner or scope, which facts it governs, how to select the
applicable version, and what to cite, summarize or retain. It can distinguish sources that govern a
decision from inputs that provide context, and describe how to handle stale, conflicting or
unavailable information.

An agent uses an available, permitted way to read the source. Ordinary access such as a checked-out
repository, a document or a command can suffice. A project may also supply a supporting skill or
identify an available tool such as an MCP connector. Existing permissions govern access and any
external actions. If required information is unavailable through the permitted routes, the agent
identifies what it could establish and which decision still depends on the missing information.

A project may also define when material from an external source becomes maintained knowledge. For
example, a project's ticket history supplies context while the project identifies which reviewed,
current commitments belong in Planning and who resolves unclear status. Where an import is repeated,
the project can explain how to recognize the same item and preserve the owning source's identity.
Existing authoring authority governs the resulting writes.
