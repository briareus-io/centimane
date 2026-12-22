---
type: Contract
title: Role and skill composition
description: >-
  Which skill carries which procedure, how roles load skills, and how agents read the
  sources a task relies on.
refinement: Sketched
depends_on:
- /architecture/coordination/role-authority
- /architecture/coordination/workflow
status: draft
---
# Role and skill composition

A skill owns the procedure and checks for one responsibility. Give a reusable procedure that an
agent can apply on its own a shared skill. Keep supporting material in declared resources. In a
project that uses Centimane, an agent applies a skill to that project's own bundles and their
guidance. These workflows run independently of the Product bundle that specifies Centimane.

## Skill inventory

| Skill | Purpose |
| --- | --- |
| Elicit | Clarify intended outcomes and acceptance criteria. |
| Refine | Resolve structural and technical decisions. |
| `plan-work` | Prepare and arrange work that is recorded in Planning. |
| Build | Implement the assigned change and run relevant checks. |
| Verify | Independently assess an actual candidate. |
| Sync | Trace a change to the definitions, skills and records that rely on it and reconcile them. |
| Close | Check that nothing still relies on a record before removing it. |
| Orchestrate | Coordinate assignments, handoffs and matters needing a decision. |
| Review sessions | Reconstruct outcomes and explanations from explicitly selected recorded sessions. |
| Calibrate | Run owner-requested project calibration or a judged comparison of solutions for one task. |
| Survey | Answer Product and Planning questions from evidence. |
| Explore | Investigate code, tests and configuration. |
| Advise | Assess a consequential choice. |
| Adopt | Install Centimane in a repository and check it in the selected host. |
| Ingest | Bring selected existing material into Product or Planning, classified by meaning, with its provenance. |
| Knowledge organization | Recommend concept owners, boundaries and relationships for selected knowledge. |
| OKF feedback | Handle OKF friction and user requests to prepare or export feedback. |

## Role dependencies and loading

Each [role](role-authority.md) declares one core skill and may declare further skills, each with
the assignment that calls for it. An agent loads its role's core skill, and a further skill only
for such an assignment. Handoffs between skills follow the [workflow contract](workflow.md). A
project's own skills and knowledge are used alongside Centimane skills as the [project-specific
skills capability](../../capabilities/knowledge/project-specific-skills-and-knowledge.md) defines.

Skills can declare required dependencies and name the conditions for loading further dependencies.
Ingest requires `knowledge-organization` to classify source material. Refine loads it when concept
placement is unclear, Survey when comparing concept boundaries, and Sync when a source change
requires splitting or reorganizing knowledge. An agent can also use it directly to recommend how
to organize material. The running role keeps its write scope, and the role that owns an affected
concept remains responsible for any change to its meaning. See [role authority](role-authority.md).

The shared OKF feedback trigger loads `okf-feedback` when an agent encounters OKF friction or a
user asks to prepare or export OKF feedback. The skill owns the Centimane feedback procedure, uses
the OKF feedback plugin skill when available, and can complete the procedure with native OKF when
the plugin is unavailable.

Larger skill bodies consume more context each time they load. Use `SKILL.md` to say when to act,
give the steps that determine the outcome, and define stop rules and handoffs. Move supporting
procedures to declared resources under `resources/procedures/` and state in `SKILL.md` when to
read each procedure. Skills that declare the same supporting guidance can point to its shared
source within the selected installation. Reuse it when it is already available and current
for the assignment. Reread it when a changed source, a handoff, or lost context makes the
earlier read inapplicable.
[Resource delivery](../../technical-design/runtime/assets-and-hosts.md#deliver-skill-resources)

Orchestrator loads Calibrate when the owner explicitly requests project calibration or comparison
of solutions for one task. Orchestrate carries the route, and Calibrate owns the procedure.
[Model calibration and task comparison workflow](../../technical-design/runtime/model-calibration.md)

## Semantic-consistency audits and skill evaluation

A [semantic audit](../../capabilities/knowledge/semantic-audit.md) is carried out with Survey. For
a [skill evaluation](../../capabilities/improvement/skill-evaluation.md), Orchestrate coordinates
the assignments, Build prepares the candidate and checks its own work, and Verify assesses the
candidate when an independent assessment is assigned. Neither needs a further role or skill.

## Source reads

Start with the decision, target checkout, recipient, and applicable authority. Load the selected
bundle's instructions for the relevant operations and workflow. Use the assignment, the owning
definitions and their source references to determine the complete governing passages. Include parent
conditions, exceptions, referenced definitions, and rule metadata when they change the decision.
Select the whole definition when a narrower passage would leave that meaning uncertain. A title,
summary or structural match can guide lookup. Rely on its owning source for the actual decision.

A lookup establishes the material delivered from the selected scope. The workflow owner and
recipient check sufficiency for the decision. When a required source, applicability condition or
governing passage remains unresolved, identify the affected action and continue independent work.
[Decision-scoped context](../../capabilities/knowledge/decision-scoped-context.md) ·
[Coverage and authority](../../capabilities/knowledge/criteria/decision-context-coverage.md)

### Select project guidance

Start from the assignment and identify the repository or repositories affected by the particular
decision. A target that cannot be determined from the request or assigned scope needs resolution
before making that decision. A coordinated assignment can have several decisions, each with its own
target. Direct skill invocation and delegated work use the same selection for the same target. Run
native knowledge lookups in the target's effective OKF context, including its configuration and
resolved sources. A catalog path by itself does not establish that context. Selecting it and
selecting a native host context are separate operations.

The target's root OKF catalog selects every registration whose bundle ID starts with
`guidance.` and has a nonempty suffix. Registering a bundle with such an ID opts that repository
into its applicable rules. A bundle can belong to the repository, a team or another shared owner.
There is no designated main bundle. Registration order, the catalog default, the launch directory
and the suffix supply no precedence. A handoff spanning repositories identifies the target contexts
whose catalogs govern the affected decisions.
[Repository catalogs](../knowledge-model/bundle-setup.md#repository-catalogs-and-cross-repository-assignments)

Bundle manifest instructions govern use of that bundle for the selected operations and workflows. A
project rule governs a decision in the target's work. For example, a bundle can explain how to read
its format contract, and one compatibility rule can point Build and Verify to the same contract
section before each chooses or judges a test. The rule can serve both skills even when they read
different bundles or verify different evidence. They consult it at the decision point in their own
skill. Independently applicable manifest instructions still govern those reads.

The target-scoped discovery contract covers ordinary consultation and browsing. A skill consults
with the decision key while guidance can still affect the action. Maintainers and agents can use
the browsing design to start without a key and find declared consultations, their skills and
declaring sources, and any enrolled candidates. A shared consultation can have
zero candidates even on an unenrolled target. Browsing can show qualified candidates from readable
bundles alongside explicit coverage gaps. A decision can rely on them only after resolving all
sources that could govern it. Shared workflows that change, judge, plan or route work establish
enrollment before inspecting target contents beyond any owner-authored entry needed to establish
authority, as do managed recipients of a carried project decision. This keeps unrelated rule bodies outside initial inspection and lets a decision declared
by a project skill govern at its consultation. Other workflows keep bounded reads and established
consultations. A broad target inspection uses the enrolled roots to exclude rule content.
[Discovery design](../../technical-design/runtime/project-guidance.md#common-discovery-design)

Each result preserves the checkout being governed and the candidate's registered bundle ID, concept
ID, resolved source and version. A bundle owns its optional discovery filters and the meaning of
each facet it offers. A rule with no restriction on a facet stays eligible. An unknown task fact or
unresolved selector can require wider lookup or leave applicability open. Affected paths and
technology stack can narrow candidates only where the bundle defines the filter and the relevant
facts are known. The consulting skill identifies the workflow point. Role governs the actor's
authority. Views by skill or role can point to the same rule.

The consumer checks applicability and reads each governing rule in full, including inherited
conditions and referenced owning definitions. Establish the effective source and version of
each qualified reference and read the exact heading when one is specified. Independently
applicable assignment, repository entry and selected bundle instructions continue to govern.
[Discovery design](../../technical-design/runtime/project-guidance.md#common-discovery-design)

When the target has no catalog or its readable catalog has no guidance registration, shared
defaults apply where other governing sources supply no rule. Within an enrolled scope, defaults
require current validated decision metadata, complete lookup and delivery, and an applicability
determination for each candidate that could govern the decision. An unreadable catalog, a selected
bundle that cannot be examined completely, invalid routing metadata, or a potentially applicable
rule whose scope or governing references cannot be established leaves the dependent decision
open unless the governing rules supply a fallback. Report the source and distinguish applicable,
outside scope and unresolved. Continue eligible independent work. Routine use of an established
default needs no separate guidance announcement. When guidance affects a result or leaves it
pending, make the target, governing source or gap, and consequence recoverable in the report or
handoff. Apply any evidence requirements already in scope.
[Consultation results](../../technical-design/runtime/project-guidance-cli.md#consultation-results)

Managed dispatch from the marketplace package requires an explicit owner-authorized pair before managed launch.
The assignment target can enroll shared team defaults or authorize a pair directly. Dispatch
without a resolved pair remains pending.
[Guidance-selected bindings](../options/model-selection/guidance-selected-bindings.md)

For a selectable default, the governing source identifies the decision, who can select an
alternative, and the contexts where it applies.

Apply compatible obligations together. An explicitly permitted alternative takes effect within
its declared scope. When applicable obligations conflict, identify the governing passages, the
affected decision and the authority that can resolve it. Carry applicable references and open
decisions through [assignment handoffs](workflow.md#assignments-and-handoffs). Establish the
recipient's source access and refresh governing inputs when target, scope or observations change.
Compare changed scope with decisions and observations that relied on the earlier guidance. Keep
the earlier evidence attributable to its original scope and identify checks still needed for a
current decision. Preserve exact revisions in Planning evidence when recovery or verification
depends on them.
[Change reconciliation](knowledge-lifecycle.md#reconciling-a-change) ·
[Applicable project guidance](../../capabilities/knowledge/criteria/applicable-project-guidance.md) ·
[Evidence for change outcomes](evidence.md)

A project selection can name a supporting skill and when its use matters. The host supplies the
skill's actual identity and availability. Where guidance permits a fallback, apply it and explain
the resulting scope. If a required skill or source is unavailable, identify which result remains
pending. A project can supply its own discoverable skill and enroll guidance that declares when to
consult it. Changes to shared procedures use the maintained package source and
[composition agreement](../assets/composition.md#shared-deployment-and-source-ownership). Guidance can inform a role's decision or identify an owning definition for
a Planning handoff. Writes and external actions follow the assignment, host permissions and
[role authority](role-authority.md). Planning owns its records and may link to governing Product
concepts under the [knowledge ownership invariant](../invariants/knowledge-ownership.md).
Independent review follows [Product assurance](../knowledge-model/product-assurance.md#producer-checks-and-independent-review).
