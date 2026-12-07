---
type: TechnicalDesign
title: Select model and effort from project guidance
description: >-
  Proposed adoption, dispatch and calibration of packaged roles using project-owned model
  and effort choices.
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
skill references. The proposed package omits model and effort from its role definitions and ships
without a default model and effort pair. The target project supplies the pair, optionally through a
team bundle it enrolls. A model selection change takes effect through the next applicable dispatch
decision with the same installed package.

The previous renderer encoded model tiers in role identities. Marketplace dispatch resolves the
assignment's target guidance and passes both settings through native dispatch.
[Project guidance design](project-guidance.md#compose-and-report) ·
[Historical renderer configuration](renderer-configuration.md)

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
scope and pair before saving it. Use `GuidanceRule` and the `model-selection` decision with a checker that supports the
[guidance bundle's naming](project-guidance.md#guidance-naming-compatibility). The model selection policy owns model and effort mappings, selection and verification
rules, and the scope of allowed overrides. When the policy uses a complexity assessment to
select a model tier, its `rule_refs` names the separate owning guide. Use a qualified concept
locator and an exact heading path if the reference selects a section. The guide states project-specific criteria, representative
examples and when to reassess. Headings and bullets or tables let readers find and compare the
criteria and examples. The shared guidance procedure evaluates the owning passages in context. The
checker continues to validate enrollment and shortlist rule metadata.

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
references](project-guidance.md#resolve-governing-references)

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

Read the shortlisted bodies and owning passages from Export's catalog with native OKF, using
Export as the working directory. Compare the effective registrations and roots with those checked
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
working directory before consequential action. If a fact becomes observable only after the child
starts, use its initial read-only context check and hold the consequential action until that fact is
established. A matching role ID can name a stale definition. A role file or working directory copied
into a brief records the expectation, while the check observes the loaded role and actual working
directory. Record the package candidate, actual role origin, child working directory and observed
model and effort where available. Attribute observations to the same launch. A provider request
establishes the pair sent to the provider, while backend execution settings may remain unknown. When
exact settings are required for the assignment, hold the dependent action or acceptance until the
relevant evidence exists.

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
host's own selection rules and may inherit settings. The proposed design depends on the managed
dispatcher supplying both fields. The live host remains responsible for model availability and
precedence. Use the packaged native role ID for the selected fixed role across model tiers. A
different assessment can change the tier and binding. The selected role keeps its instructions,
skill dependencies and authority.

Keep model selection and native launch mechanics in the shared dispatch procedure in the packaged
sources. Orchestrate uses it for ordinary dispatch, and the shared role binding instructions lead
an authorized nested launcher to the same procedure. Adopt owns policy authoring and Calibrate owns
its preview and replay. The shared binding instructions attribute the requested pair to dispatch
and tell the child how to report a mismatch.
[Canonical skills and fragments](../../../package/harness-src/index.md)

### Migrate the model selection decision

Use `model-selection` in guidance rule and skill consultation decision lists and in
`centimane guidance check --decision model-selection`. The checker recognizes this key for the built-in
model selection decision and identifies it by the same key in results.

To upgrade a project, update the decision in its enrolled rules, skill consultation declarations and
active callers together. Keep existing rule locators and section headings when the migration changes
only the decision key. If a rule moves, update the references that point to it. Run the checker from
the assignment target and confirm it returns the expected rules before dispatch.

### Host dispatch

| Host | Ordinary managed dispatch | Observed boundary |
| --- | --- | --- |
| Codex CLI 0.172.0 | Use a discovered native role and pass model and reasoning effort explicitly to a fresh child. Use the packaged role registration for discovery. | With both fields unset in a named role TOML, the child request used the supplied pair. A pinned role used its TOML pair even when dispatch supplied different values. Omitting both values used configured subagent defaults in the control. |
| Claude Code 2.1.333 | Use the qualified packaged role and pass the available model alias and effort on the Agent call. | A qualified role retained its package instructions and used the supplied pair. The call rejected a literal model version. Omitting both settings from the call and role caused the control child to inherit the session's settings. |

Use host-supported formats and scope claims to the tested host configuration. Claude model aliases
can resolve differently by session or provider. Environment settings can force the child model or
override effort. A host-side override that changes the requested pair affects what Centimane can
claim about the dispatch. A native role file with a fixed pair remains an observed comparison case,
while the proposed Centimane package uses unpinned roles on both hosts.

## Calibration and application

Calibrate uses the same target policy in its ordinary dispatch replay. When a comparison varies only
model, effort or routing policy, use the same packaged role instructions and version in each arm.
The preview identifies the target, selected role, policy, case and authorized settings. Keep
controller settings and the intended child settings separate. Stage a disposable project guidance
revision or pass the owner-approved trial pair for the selected arm. If a material input changes
after selection, refresh the preview before launch. Applying a supported result changes the
project-owned policy and verifies a fresh dispatch through it.

For a literal Claude model comparison, an isolated single-child process can force the exact child
model and pass effort on the Agent call. A loopback trial observed the requested literal child model
and effort using the packaged role with the controller's original binding. The forced model
applies to every child of the trial process, so this route fits one isolated child per arm. An
unavailable required override leaves the corresponding comparison unresolved.
[Calibration workflow](model-calibration.md)

## Evidence and acceptance

In disposable routing trials, a general request to use appropriate settings matched five of seven
expected runnable decisions. Supplying the projects' binding maps matched seven of seven. In a
separate set with different project classification boundaries, the labels and binding map matched
three of five runnable decisions, and adding the class definitions matched five of five. Two fresh
dispatchers per condition produced the same results. The trials measured selection against
stipulated project policy.

Earlier loopback trials used native target selection, native OKF reads and native dispatch to
observe role identity and child request parameters. Codex switched the pair after a change to the
target's guidance with identical role bytes. Claude replayed four independently selected decisions
against two projects using the same packaged role and observed both the resolved pair and child
working directory. Scripted controls withheld dispatch for an empty shortlist and conflicting rules,
and showed inheritance when a direct call omitted the fields. These observations cover input
retrieval, the selected decisions and transport to the provider request. Task quality, production
workflow reliability and marketplace installation require separate observation.

An independent check of the implemented workflow should use the ordinary adoption and dispatch path
on both supported hosts. Start in a fresh project, record one owner-selected pair through Adopt, and
observe an ordinary delegated assignment reach the expected role and child binding. Use the same
package in a second project with different guidance for the same unlabelled assignment. Include the
common team policy and the explicitly permitted component exception. Launch from the team repository
and check that each actual child working directory, role origin, candidate and pair match the
independently chosen result. Exercise a target-rooted handoff where the host requires it. Test
role-only and complexity-based model selection, and withhold dependent launch when a governing
source is missing or applicable rules conflict. Edit only the owning classification guide and repeat
in a fresh context with the same mappings. Check that dispatch and calibration use the revised
classification where it applies. Compare package files and host settings throughout, and exercise a
calibration-only pair change with the same package. Distinguish observed settings from those
supplied in the request and record missing host evidence separately.

## Native role identity and migration

| Fixed role | Codex role | Claude Code role | Former Codex role names |
| --- | --- | --- | --- |
| Builder | `builder` | `centimane:builder` | `builder-fast`, `builder-balanced`, `builder-deep` |
| Surveyor | `surveyor` | `centimane:surveyor` | `surveyor-fast`, `surveyor-balanced` |

Earlier Claude Code packages qualified the former slugs with their package name. The Centimane
package ships one definition per canonical role per host. Builder retains the Build skill and its
scoped write authority. Surveyor retains the Survey skill and read-only authority. If an assignment
requires an independent reviewer, choose that role under the usual authority rules.

Migrate active native IDs in automation, local registration instructions, preloads, handoffs,
calibration fixtures and saved dispatch instructions. Where a caller previously used a suffix to
select a pair, move that choice into its governing model selection rule or an authorized assignment
override. Keep the actual host, role and settings in historical evidence as observed. The new
package has no aliases for the former IDs. External consumers update their own call sites and custom
policy; the package build changes only its owned outputs.

Adopt refreshes the supported existing Codex discovery link in its owner-approved scope.
Claude Code loads the upgraded package through the approved owner-selected installation.
Check origin and the complete role inventory in fresh sessions after upgrade. An independently
owned old role can remain visible in a host configuration. Report that origin and resolve the
collision through the owner instead of selecting it as the packaged role or deleting it.
[Marketplace installation](harness-distribution.md#marketplace-installation)
