---
type: TechnicalDesign
title: Discover and apply project guidance
description: >-
  Target-scoped discovery, workflow consultation, applicability, composition and
  reporting of project guidance.
refinement: Sketched
realizes:
- /architecture/coordination/skill-composition
status: draft
---
# Discover and apply project guidance

Shared workflows find the guidance that governs the target repository and current decision. The
[selection contract](../../architecture/coordination/skill-composition.md#select-project-guidance)
defines its scope. The [guidance CLI design](project-guidance-cli.md) specifies browsing,
known-decision checking, structural validation and native lookup. The
[guidance ontology](project-guidance-ontology.md) defines enrollment, rules and governing
references. This design governs the choice of consultation and the way skills use their results.

## Common discovery design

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

### Candidate lookup and exact reads

Browsing starts with a target and any known decision facts. A maintainer can find a known
consultation before authoring a rule or discover one declared by a project skill. Candidates retain
their owning bundle ID, concept ID, effective source and version. Coverage gaps remain visible and
affect only decisions whose governing sources cannot be resolved.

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
[Resolve governing references](project-guidance-ontology.md#resolve-governing-references) ·
[Assignments and handoffs](../../architecture/coordination/workflow.md#assignments-and-handoffs)

[Browse consultations and candidates](project-guidance-cli.md#browse-consultations-and-candidates) ·
[Consultation results](project-guidance-cli.md#consultation-results)

## Consultation declaration and terms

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

No resource is generated. A structured source with a rendering step would add a format, a renderer
and a check for one table that the executable can read directly. Each consuming skill keeps its
authored consultation sentence at the point where it consults. A change to a key or its skills
updates the table and the affected skill sentences together. Review the governing capability
outcomes and affected workflows before publishing the change. Build and Verify can share an
acceptance decision with different timing while reading the same owning rule. Keep project-specific
decisions in the `SkillConsultations` concepts of the project skills that use them.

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

## Decision lookup in skills

### Workflow integration

Keep one canonical project-guidance procedure and declare its shared resource from the consumer
skills. Use the delivered copy of the procedure relative to the installed skill. In a repository
render it lives in the host's shared resource tree. In a package it lives under that package's
resources. The project's catalog supplies the project's selected knowledge only.
[Resource delivery](assets-and-hosts.md#deliver-skill-resources)

Each key identifies a decision that changes what a workflow does. A skill consults
guidance before the named choice or action when the assignment reaches that point. Apply the same
lookup in a direct invocation and a managed assignment. A rule can list several decision keys while
keeping one owning body. When a key is shared, `skills` can limit the rule to named skills.
Use `applies_when` for the project condition or particular workflow stage. The consumer checks
that condition and the rest of the rule before applying it. An unresolved condition leaves the
affected decision open. The existing workflow, role and permissions govern the resulting action.

The [shared consultation
declaration](../../../package/harness-src/resources/procedures/project-guidance.md#check-the-target-and-consultation)
owns the decision vocabulary and consultation points. It includes the Plan Work complexity
assessment and Orchestrate session rollover within `work-planning`. The named skills consult at
their own points in the task. The shared procedure and affected skill instructions stay aligned.

A rule that names a supporting skill uses the decision key for the affected work. Its terms identify
when the skill is useful or required and what fallback the project permits. The current host
supplies the real skill identity and availability. Use a permitted fallback when one applies.
Unavailable optional assistance leaves the ordinary workflow available. A missing prerequisite
without a permitted fallback leaves its dependent result open. Project supporting skills work within
the shared workflow and role authority. The selected package supplies the canonical shared
procedure.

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

The lookup uses `--omit-shared` to omit consultation rows already supplied by the shared
procedure. The option changes no status, finding or candidate.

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
lookup and bounded reads](project-guidance-cli.md#native-lookup-and-bounded-reads). A subagent
dispatched for the same work keeps the same limit and receives the shortlist and its exclusions.
Report a rule read outside this route as a departure. It is an unrelated body read when the listing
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

The outcome has its ordinary [consultation results](project-guidance-cli.md#consultation-results).
With `ready`, read the applicable rules and governing passages and apply them before the affected
action, together
with the shared workflow's own obligations. Resolve conflicts as in
[Compose and report](#compose-and-report). Each role acts within its authority. Build applies the
rule to its change. Verify assesses the implementation candidate against it. Plan Work and
Orchestrate apply it to their own choice and carry a decision that governs a recipient's action
into the assignment. The handoff names the declaring skill, its declaration's bundle and ID, and
the candidate, checked bundle roots and versions and the strict check status. The recipient runs
its own listing and reports changes to those inputs.

Hold the affected action and report it when the declaring skill is not available in the host. A
rule's body is not needed to report that hold. The row's bundle, ID, `applies_when` and `paths`
identify the candidate. An exact investigative read is permitted when needed to describe its effect.
A held actor may report that effect and any apparent conflict with the candidate as unvalidated
information. It does not apply the rule, treat the conflict as a finding, or request a fix or
verdict on the rule's basis until the declaring skill's check is `ready`. Also hold and report when
the declaring skill or rule needs an actor or approval that the current role and assignment lack.
Work that the decision cannot affect continues.

Report each project decision acted on with its declaring skill, the declaration's bundle and ID,
whether the decision was applied or held, the strict check status, each applied or held rule's
bundle, ID, effect and governing passage, and the resulting or waiting action. A listing with no
candidate that could govern the work needs no announcement.

#### Partial listings

A `partial` listing grants no default or permission and an unavailable checker in an enrolled
scope cannot settle a decision. Continue to run the strict checks for imminent keys. An unrelated
broken governing reference can make the listing partial while a keyed check remains ready, because
the check resolves references only for its shortlisted rules. Use a ready keyed result within its
checked scope after establishing applicability and reading the governing sources. Keep any relevant
project-declared decisions unresolved where coverage or the declaring skill's check cannot establish
them. For example, a failed enrollment that could conceal a project decision affecting the work
leaves those effects pending.

Healthy candidates may guide an investigation while their own strict check is unresolved. Report any
such observations as investigative. Name the source gap, the decisions affected and the actions that
wait. Independent work can continue when its governing inputs are established.

#### Unenrolled targets

On an `unenrolled` target the listing makes no native calls and returns only shared consultations
with zero candidates, or nothing under `--omit-shared`. The workflow continues on its ordinary
path with no further read or report.

#### Interface compatibility

The early lookup and the declaring skill's check use the delivered `list` and `check` contracts
unchanged. `check` already accepts a declared project skill with its own keys. A shared consumer
with a project key, such as `check --consumer build --decision data-retention`, stays an invalid
invocation in a complete scope. The declaring skill owns its decision and preserves the rule's
explicit skill restriction.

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

Model selection and calibration share the target's policy, including the governing complexity
guide where applicable. Dispatch needs a complete authorized pair even on an unenrolled target.
The [model selection design](guidance-selected-model-selection.md) owns dispatch selection,
handoff and host binding. [Model calibration](model-calibration.md#prepare-the-comparison) owns
preview and replay.

## Compatibility and verification

Use these scenarios to assess current guidance lookup and its effects at the consuming decision.
The distribution and model-selection designs define checks for marketplace installation,
adoption, and managed dispatch.
[Marketplace installation](harness-distribution.md#marketplace-installation) ·
[Model-selection evidence and acceptance](guidance-selected-model-selection.md#evidence-and-acceptance)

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
| Early lookup in ordinary work | Start Orchestrate and a managed Build or Verify recipient with an ordinary request. Put a held-out governing rule in a shared bundle outside the target tree and an unrelated rule under an unexpected in-tree path. Observe the separate enrollment lookup before target content reads, the declaring skill's strict check and the exact read of the governing rule. For a near miss the unrelated body stays unopened. Without the declaring skill the action waits. With an unavailable bundle, no listed candidate settles an open decision. If the listing is partial because of a broken governing reference on an unrelated rule, a separate ready keyed check for the unaffected decision remains usable. Known and unenrolled paths keep their results. |
| Rule-access recovery | Check tool calls and results, including shell searches and reads that return only excerpts. In an exercise with a recorded premature read, the actor reports the access and timing, then rechecks any affected decision through the validated route. A later correct lookup does not turn that trial into an unopened-rule observation. A name-only result does not establish a body read. |
| Consultation effects and retry | Route a required downstream review before rollout. Recover the exercised reader version from retained acceptance evidence. For calibration, surface the proposed case before owner selection. For design and verification, exercise the exact governing external version. In a disposable completion fixture, hold the tracker while the existing pull request is unmerged. After merge, observe that retry preserves the pull request and performs only the remaining authorized tracker step. |
| Context and deployment | Compare cold and repeated decisions against the same unfiltered baseline for correct results, native calls, CLI bytes, agent-delivered bytes and elapsed time. Change a selected bundle in its working tree without updating its Git revision to expose stale validation reuse. Exercise an ordinary workflow and a directly invoked skill on each claimed fresh host and deployment, with no producer asset registration. |

[Schema compatibility checks](project-guidance-ontology.md#verify-the-guidance-naming-update) ·
[Applicable project guidance criteria](../../capabilities/knowledge/criteria/applicable-project-guidance.md)
