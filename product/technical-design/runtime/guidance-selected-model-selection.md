---
type: TechnicalDesign
title: Select model and effort from project guidance
description: >-
  Adoption, dispatch and calibration of packaged roles using project-owned model and
  effort choices.
refinement: Sketched
realizes:
- /architecture/coordination/role-authority
- /architecture/coordination/skill-composition
- /architecture/coordination/model-calibration
- /architecture/options/model-selection/guidance-selected-bindings
status: draft
---
# Select model and effort from project guidance

An owner should be able to install one marketplace package and choose how its roles run in their
project by editing project guidance. Centimane supplies role identities, instructions, authority and
skill references. The package omits model and effort from its role definitions and ships without a
default model and effort pair. The target project supplies the pair, optionally through a team
bundle it enrolls. A model selection change takes effect through the next applicable dispatch
decision with the same installed package.

Marketplace dispatch resolves the assignment's target guidance and passes both settings through
native dispatch.
[Project guidance design](project-guidance.md#compose-and-report)

[Team and component model selection criterion](../../capabilities/delivery/criteria/complexity-aware-model-selection.md#team-and-component-model-selection) ·
[Guidance-selected binding option](../../architecture/options/model-selection/guidance-selected-bindings.md)

## Adoption and rule authoring

Adopt checks the selected project and host for role discovery and an applicable model selection
policy. It offers to reuse a team policy or helps the owner create and enroll a project bundle
through the existing root catalog's `guidance.*` registrations. Adoption asks the owner to choose
model and effort for the host or hosts they intend to use. Its authoring example demonstrates the
shape and decision without preselecting a pair. Skills that can run within the current session
remain usable while the project makes that choice. If the first managed dispatch finds the project
has no model selection policy, it explains the missing choice and offers the same authoring path.

On a repeat run, show the existing enrollment and applicable choice, preserving them and any
unrelated catalog entries unless the owner requests a change. For a new rule, show its target, host,
scope and pair before saving it. Use `GuidanceRule` and the `model-selection` decision with the
[guidance ontology](project-guidance-ontology.md#rule-ontology). The model selection policy owns
model and effort mappings, selection and verification rules, and the scope of allowed overrides.
When the policy uses a complexity assessment to select a model tier, its `rule_refs` names the
separate owning guide. Use a qualified concept locator and an exact heading path if the reference
selects a section. The guide states project-specific criteria, representative examples and when to
reassess. Headings and bullets or tables let readers find and compare the criteria and examples. The
shared guidance procedure evaluates the owning passages in context. The checker continues to
validate enrollment and shortlist rule metadata.

An owner-selected host-specific pair can cover every assignment within its scope without a
classification requirement. The project can limit a pair to a role or map assessed task complexity
to a model tier with a pair for each supported host. Add classification guidance where the
assessment changes the binding for an assignment.

### Shared defaults and component alternatives

A team can author its model selection defaults in a shared bundle. Each component owner can enroll
that bundle through the component's root catalog and use those defaults without copying the
rules. Where the team policy expressly permits a component to choose differently, the component
owner can enroll a local rule with `effect: alternative`. Its `alternative_for` identifies the exact
team passage allowing the component to replace the selected pair or use a local assessment.
A classification override also needs permission in the owning task-complexity rule. Confirm
the permissions and their scope before applying the change. Catalog order, the location
of a rule and proximity to the launch directory give no rule precedence. [Rule effects and owning
references](project-guidance-ontology.md#resolve-governing-references)

## Managed dispatch

The authorized launcher selects the fixed role from the assignment, delegated authority, write
scope and any required independence. Select model and effort before the child starts. Resolve the
`model-selection` decision against the child's identified target repository. For work
spanning repositories, the coordination plan identifies which assignment and decision belong to
each target. The team repository can be the target for its own coordination assignment if one is
needed. Use the structural checker to shortlist enrolled guidance and native OKF to read the
applicable rules and their governing references. Use the canonical target root in both operations.
For ordinary dispatch to Export, the existing read path starts with:

```sh
centimane guidance check --target /work/export --consumer orchestrate --decision model-selection --json
```

Read the potentially applicable shortlisted bodies and owning passages from Export's catalog with
native OKF, using Export as the working directory. Carry out the early lookup required by the
workflow or handoff. Compare the effective registrations and roots with those checked
in the shortlist. Use `orchestrate` as the consultation's consumer for ordinary managed launch,
including an authorized nested launch. Existing rules scoped to that consumer still apply. The
launcher acts under its own fixed role and assignment. In a calibration preview, use
`--consumer calibrate` for the preview decision and `orchestrate` for the ordinary downstream
replay. Refresh the affected reads when the target, host or governing source changes or freshness
is uncertain at handoff.
[Fixed roles](../../architecture/coordination/role-authority.md#roles) ·
[Target selection and dispatch](project-guidance.md#decision-lookup-in-skills)

Apply compatible obligations and the explicitly permitted alternatives within their scope. An
enrolled rule's `owner` field attributes maintenance. Take genuine conflicts to the project owner
or an authorized delegate with the conflicting passages and the affected assignment. An unavailable
governing source leaves the choice pending. Ask for missing facts that could change the selection
and resolve unsupported or incomplete bindings before the affected launch. Unrelated assignments
can proceed within their respective authority and inputs.

| Result after checking applicability and owning passages | Model selection |
| --- | --- |
| One applicable policy covers the host and assignment | Use the applicable pair. If selection depends on task complexity, apply the linked classification guide to the assignment facts, then use the policy to select the tier and host pair. |
| A permitted component rule changes only the classification | Apply the local criteria and use the resulting model tier and host pair from the remaining policy. Hold the launch if that mapping has no complete pair. |
| A permitted alternative replaces the selected pair or both classification and pair | Apply only the changes authorized by the governing passage and within the alternative's scope. |
| The owner or an authorized delegate explicitly selects a pair for this assignment | Check that the selection covers this target, host and role and is consistent with governing constraints. Attribute it in the brief and apply it to this assignment. |
| The target has a complete checked rule set and no applicable component exception | Use the enrolled team policy if it governs this assignment. If the decision still has no complete pair, offer Adopt or ask the authorized owner to settle it. |
| An applicable source is unavailable, scope is unresolved, or rules conflict without a permitted resolution | Report which source, fact or conflict holds the assignment. Wait for resolution before launch. |

### Launch and verify the child

Use the existing assignment brief or handoff to identify the target checkout, selected package and
native role, qualifying policy passages, assessed complexity and model tier when applicable, and
requested pair. Before passing an execution brief, establish that the launcher can supply the
selected package's role and the target-rooted working context. Use a native target-root option when
that host exposes one and the launcher can establish discovery there. Otherwise use an eligible
target-rooted session and carry the same brief. If neither route can establish the target and role,
leave the launch pending.

Pass both binding settings on the native launch call. Check the host-resolved role origin and child
working directory before consequential action. When checkout or loaded role becomes observable only
after launch, establish it through the child’s initial read-only context check before consequential
action. The child reports unobservable model or effort as unknown and can continue ordinary work
after confirming the other required context. The dispatcher checks the effective binding through the
host records; where the assignment requires exact settings, the dependent evidence or acceptance
waits for them. A matching role ID can name a stale definition. A role file or working directory
copied into a brief records the expectation, while the check observes the loaded role and actual
working directory. Record the package candidate, actual role origin, child working directory and
observed model and effort where available. Attribute observations to the same launch. A provider
request establishes the pair sent to the provider, while backend execution settings may remain
unknown.

If an observation disagrees with the approved assignment, hold its consequential work and leave
its acceptance pending. When the child already acted, establish its actual effects and reconcile
them within the applicable authority before retry. Correct the origin, target or binding and
recheck the assignment before relaunch. Independent assignments can continue.
[Dispatch criterion](../../capabilities/delivery/criteria/complexity-aware-model-selection.md#dispatch-uses-the-selected-target-and-role)

### Example from a team checkout

Both Export and Billing enroll `guidance.team`. Its `/model-selection` rule's `Codex component
choices` section maps Low, Medium and High complexity to the Fast, Balanced and Deep tiers.
It authorizes Export to replace the host pair for changes to externally consumed formats. Export
enrolls its own bundle with a scoped model selection alternative and uses the shared classifier.

```markdown
---
type: GuidanceRule
title: Export format model selection
decisions:
- model-selection
skills:
- orchestrate
- calibrate
owner: Export maintainers
applies_when: The target is Export and the Codex assignment changes an externally consumed format.
effect: alternative
alternative_for:
  kind: concept
  locator: okf://guidance.team/model-selection
  heading:
  - Shared model selection defaults
  - Codex component choices
---
# Export format model selection

Use `gpt-6.2-sol` at high effort for assignments in this scope.
```

Given the same approved format addition assessed as Medium, the coordinator selects Export's
authorized override pair and Billing's shared Balanced pair. Each child starts in its respective
component checkout. A separate task to update team coordination guidance can use the team repository
as its own target.

Centimane-managed launch paths share this consultation. Direct native invocations start under the
host's own selection rules and may inherit settings. Managed dispatch supplies both fields. The live
host remains responsible for model availability and precedence. Use the packaged native role ID for
the selected fixed role across model tiers. A different assessment can change the tier and binding.
The selected role keeps its instructions, skill dependencies and authority.

Keep model selection and native launch mechanics in the shared dispatch procedure in the packaged
sources. Orchestrate uses it for ordinary dispatch, and the shared role binding instructions lead
an authorized nested launcher to the same procedure. Adopt owns policy authoring and Calibrate owns
its preview and replay. The shared binding instructions attribute the requested pair to dispatch
and tell the child how to report a mismatch.
[Canonical skills and fragments](../../../package/harness-src/index.md)

### Host dispatch

| Host | Ordinary managed dispatch |
| --- | --- |
| Codex | Use the discovered native role and pass model and reasoning effort explicitly to a fresh child. Use the packaged role registration for discovery. |
| Claude Code | Use the qualified packaged role and pass the available model alias and effort on the Agent call. |

Leave both binding settings unset in native packaged role definitions to permit the selected pair. A
pinned role can take precedence over the dispatch request in Codex, and a call that omits fields can
inherit different settings from the controller or host configuration. Claude model aliases can
resolve differently by session or provider, and ordinary Agent calls accept supported aliases.
Environment overrides can change the effective model or effort. Use host-supported formats and
establish the selected binding at the host boundary.

## Calibration and application

Calibrate uses the same target policy in its ordinary dispatch replay. When a comparison varies only
model, effort or routing policy, use the same packaged role instructions and version in each arm.
The preview identifies the target, selected role, policy, case and authorized settings. Keep
controller settings and the intended child settings separate. Stage a disposable project guidance
revision or pass the owner-approved trial pair for the selected arm. If a material input changes
after selection, refresh the preview before launch. Applying a supported result changes the
project-owned policy and verifies a fresh dispatch through it.

For a literal Claude model comparison, an isolated single-child process can force the exact child
model and pass effort on the Agent call while preserving the controller's binding. The forced model
applies to every child of the trial process, so this route fits one isolated child per arm. An
unavailable required override leaves the corresponding comparison unresolved.
[Calibration workflow](model-calibration.md)

## Evidence and acceptance

Assess actual selection and transport to the host separately from task quality, marketplace
installation and unobservable backend settings. A tier label and a binding map alone are
insufficient when different projects classify the same task differently. Include the owning
classification criteria and actual assignment facts.

An independent check of the implemented workflow should use the ordinary adoption and dispatch path
on both supported hosts. Start in a fresh project, record one owner-selected pair through Adopt, and
observe an ordinary delegated assignment reach the expected role and child binding. Use the same
package in a second project with different guidance for the same unlabelled assignment. Include the
common team policy and the explicitly permitted component exception. Launch from the team repository
and check that each actual child working directory, role origin, candidate and pair match the
independently chosen result. Exercise a target-rooted handoff where the host requires it. Test
role-only and complexity-based model selection, and withhold dependent launch when a governing
source is missing or applicable rules conflict. Exercise an unavailable selected pair and a mismatch
in the initial context check. Observe the launch hold or subsequent work and acceptance hold as
applicable. Edit only the owning classification guide and repeat in a fresh context with the same
mappings. Check that dispatch and calibration use the revised classification where it applies.
Compare package files and host settings throughout, and exercise a calibration-only pair change with
the same package. Distinguish observed settings from those supplied in the request and record
missing host evidence separately.

## Native role identity

| Fixed role | Codex role | Claude Code role |
| --- | --- | --- |
| Builder | `builder` | `centimane:builder` |
| Surveyor | `surveyor` | `centimane:surveyor` |

The package ships one definition per canonical role per host. Role identity, skill dependencies and
authority remain fixed across model tiers. Select the required reviewer or producer using the role
and independence agreements.

Adopt refreshes the supported existing Codex discovery link in its owner-approved scope.
Claude Code loads the package through the approved owner-selected installation.
Check origin and the complete role inventory in fresh sessions after adoption or update.
An independently owned role with a conflicting ID can remain visible in a host configuration.
Report its origin and resolve the collision through the owner before relying on role discovery.
[Marketplace installation](harness-distribution.md#marketplace-installation)
