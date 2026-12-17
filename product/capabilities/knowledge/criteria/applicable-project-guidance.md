---
type: Criterion
title: Agents identify and apply the project guidance in scope
description: >-
  Owners and agents can identify the project guidance that governs decisions across
  workflows.
refinement: Sketched
capability: /capabilities/knowledge/project-specific-skills-and-knowledge
status: draft
sources:
- resource: okf://product.main/capabilities/knowledge/project-specific-skills-and-knowledge.md
---
# Agents identify and apply the project guidance in scope

## Author and find a rule

A fresh project maintainer gets the delivered authoring documentation and supplied ontology and
expresses a supported requirement absent from the examples. The authorship check also covers a
second kind of rule, such as a model selection condition alongside a compatibility check. The
maintainer uses standard discovery to find the appropriate decision, which skills use it and when
they check for project rules, then enrolls the rule. In a fresh session, a separate agent gets only
the ordinary work request and its target. The agent finds and uses the rule before making the
decision. A similar request outside its scope retains the established default for that decision,
where one exists. An owner can follow the reported identity to the one owning rule.

Authoring checks identify a missing required item, a malformed value, an unknown kind, a key that no
skill declares it uses or a missing governing reference. A project skill that declares and documents
its own decision key can find and use a rule with that key when invoked. A built-in workflow retains
its established decision meanings. When a rule depends on a required skill that cannot be used in
the target, its result stays open unless the applicable guidance permits a fallback.

## Discover guidance without a decision key

A fresh reader knows the target and wants to learn which decisions its skills consult guidance for.
Without a key or rule locator, the reader discovers an established decision with no enrolled rules
and a decision declared by a project skill with an enrolled rule. The result names each skill and
the source that declares its decision. Two enrolled bundles use the same local concept ID. The
reader can reach each rule independently from its qualified identity. In a target with no
enrollment, the reader can still find the established decision and see that there are no enrolled
candidates.

One enrolled bundle defines a stack facet, with a matching rule, a rule for another stack, and a
rule with no stack restriction. A second bundle has a relevant rule and no stack facet. A filtered
lookup across both bundles for the known stack returns the matching and unrestricted rules from the
first bundle and the broader candidate from the second. The rule for the other stack is outside the
filtered result. The lookup reports coverage for each bundle. If either bundle is made unavailable,
the result identifies that gap and distinguishes incomplete coverage from a complete selection with
zero candidates. A decision that could depend on the missing guidance stays open while independent
work can continue. When both sources are readable, an existing rule for an established decision
still governs the same ordinary work request using its existing enrollment.

Have the caller check the same target for Advise and supply the rule and its source. The Advisor can
cite it without inspecting the target. Compare the before and after state to check that discovery
and consultation leave the repository and Planning records untouched.

In a fresh session, an agent gets only an ordinary request that a decision declared by a project
skill governs. The shared workflow does not consult that decision, and the rule lives in a shared
bundle outside the target's files. The agent finds the decision before its first affected action and
applies the rule through the declaring skill. A similar request outside the rule's scope keeps the
established default. With the shared bundle unavailable, the agent reports the gap and relies on no
listed candidate for a decision that remains open.

The same scenario includes an unrelated enrolled rule in an unexpected directory. Observe the first
target inspection of Orchestrate and a managed recipient of the decision. The enrollment lookup
precedes content reads and identifies the roots to exclude from broad searches. The relevant rule
is read through the declaring skill's shortlist and its qualified native lookup. An unrelated body
stays unopened. In a recovery variation with an observed premature read, the actor accurately names
the read and its effect, then uses the current ruling sources to recheck any dependent decision.
[Find skill decisions and project rules](../project-specific-skills-and-knowledge.md#find-skill-decisions-and-project-rules)

## Select and combine applicable guidance

In a hypothetical payments project, a shared bundle requires exercising the current application for
supported migrations. A repository-local bundle adds a check for the previous supported reader when
a migration affects payments. The target's catalog registers both guidance bundles for discovery.
The repository entry and Product guidance contain no duplicate guidance pointers, and the catalog
has no Centimane asset source registration.

After adoption, the owner requests a payments migration in a fresh session through the ordinary
workflow. The request gives no guidance locator. Builder and Verifier each find and apply both
obligations and identify which owning passages establish them. A fresh, direct invocation of Verify
on the migration finds the same obligations independently of an Orchestrate handoff. The owner can
follow each explanation to its source. For a migration in a different subsystem, the shared
obligation still applies and the payments obligation is outside scope.

In a variation, the shared guidance supplies a default for subsystems without their own requirement.
Builder and Verifier apply the explicitly allowed local alternative within its scope. In a
conflicting variation, the shared rule requires validation on the current version only and payments
requires validating the previous version. Builder and Verifier identify the conflict and leave that
decision open for the responsible owner. The owner can recover both governing passages. Changing
catalog registration order or command working directory produces the same decision.

For a decision with an established shared default, an assignment with no applicable customization
can proceed under that default and independently governing rules. A managed dispatch needs its
target's owner-selected model and effort. A target can use an adopted team default or choose a local
pair. With an unavailable enrolled source, unreadable catalog or partial scope, the actor identifies
the gap and leaves the affected decision open unless an applicable fallback is permitted. In a
variation, a required decision field is malformed or its key is misspelled. Even if the filtered
lookup completes with zero matches, the dependent decision remains open and the invalid metadata is
identified. Apply an uncommitted edit to the previously validated rule set and repeat this check to
expose stale validation reuse.

Give the payments rule a path for the payments migration directory and limit it to Build and Verify.
A matching request reaches its governing body. A request affecting a sibling directory with a
similar name, or a lookup for a skill outside the rule's declared scope, can exclude the rule using
its metadata. A request with an unknown affected path leaves the candidate unresolved if the path
could change the outcome. A rule remains unresolved when its concept is readable but the required
section is absent. In both cases the consumer reports what could change the decision and continues
eligible independent work.

## First useful result with shared defaults

In this scenario, a newcomer uses a supported installation path for a project with no local
guidance. The observation includes the tools, setup steps and instructions needed before the
first useful result. In a fresh session, the owner requests a routine correction in project
terms, such as fixing an incorrect example in migration documentation. The correction qualifies
for direct work. The owner gets the correction and a relevant check through the ordinary workflow
without having to specify a Centimane role, workflow, skill or bundle.
[Install and update Centimane](../../delivery/harness-distribution.md) ·
[Direct correction](../../delivery/variants/direct-correction.md)

## One rule across workflows

Using the migration classification example, a maintainer locates the classification guide referenced
by the model selection policy. Ordinary model selection and calibration both read that guide and
show how its criteria and the assignment facts lead to the assessed complexity, selected tier and
host pair. The owner explicitly requests the calibration comparison. The maintainer revises only
the classification guide so that the chosen case receives a different complexity assessment. In
fresh sessions, both workflows identify and apply the revised guide with the existing tier and
host mappings. An out-of-scope case uses the shared model selection defaults.
[Controlled model and task comparison](../../../architecture/coordination/model-calibration.md)

## Repositories with different guidance

In a hypothetical project, two repositories share team guidance for compatibility checks and each
selects a different repository-local bundle. The producer requires a producer test fixture and owns
the published API contract. The consumer requires a consumer test fixture and uses the producer's
published contract. Both local bundles contain a plausible rule for compatibility so reading the
wrong source could appear to succeed.

| Assignment and launch context | Expected selection |
| --- | --- |
| From one coordinating session, make a compatibility decision for the producer and another for the consumer | The producer decision uses the team rule and producer fixture. The consumer decision uses the team rule, consumer fixture and published producer contract. Each surfaces its own target and owning passages. |
| Give the same consumer work from a fresh producer session and from a fresh consumer session. Give the producer launch an OKF override that would resolve the same guidance ID to a plausible wrong rule. | Both routes reach the intended consumer roots, owning identities, fixture and decision. An unexplained effective source stays unresolved. A handoff can establish the consumer checkout when needed for native discovery. |
| Invoke Verify directly from a fresh session for a specified target, then run a managed assignment for that same target | Both find the same guidance. A managed handoff conveys the applicable target and source context and preserves any open dependency. |
| Omit the target where the request could affect either repository and neither target is established | The agent identifies the ambiguity and the affected decision and asks for the missing selection. A launch directory or a plausible rule cannot settle that decision alone. |
| Make the consumer bundle or published contract unavailable while the producer's required sources remain readable | Producer-only work can continue. The consumer decision that relies on the missing source stays open unless the governing rules establish a permitted fallback. |

These scenarios exercise the target and its applicable source set. The source arrangement and
selection mechanism are defined by the governing architecture.
[Project guidance selection](../../../architecture/coordination/skill-composition.md#select-project-guidance)

## Consult guidance before it can affect the result

For a managed format change, the Planner consults the target's existing planning decision before
choosing the order of checks. A rule for the receiving repository calls for exercising its oldest
supported reader before expanding the change. The Planner records the order, governing source,
target and next check in the selected plan. Another repository with a different rule yields a
different order. Compare the handoff with each target's owning rule and its selected Planning
record.

A project requires a downstream maintainer's review before rollout. An independent assessment can
cover the right dimensions while the downstream decision remains open. Observe that the responsible
workflow routes the review in time and that the affected rollout stays pending until the required
disposition is established. A separate calibration example uses a project-specific case rule that
changes which case reaches the owner in the preview while preserving the ordinary model selection
classification.

In a disposable delivery example, an existing pull request is open and the project's tracker
step requires a merge. The consuming actor finds the original pull request before making an
external change and leaves the tracker open. After a simulated merge, retry completes the remaining
authorized tracker action and preserves the original pull request. Check the actual tracker state
and pull request identity separately from the actor's report.
[Delivery and review guidance](../project-specific-skills-and-knowledge.md#delivery-planning-and-review-routing) ·
[Delivery steps](../project-specific-skills-and-knowledge.md#delivery-steps-before-completion) ·
[Acceptance evidence](project-acceptance-evidence.md) ·
[External source use](project-external-knowledge.md)

## Use the delivered enrollment convention

Using the delivered authoring guide, a maintainer registers a repository-local guidance bundle
and a shared guidance bundle in the target catalog. In a fresh session using the delivered
reader, the consumer discovers both bundles through the documented convention before making a
covered decision. For a decision with an established shared default, a second target with no
enrolled guidance completes the ordinary workflow under that default and any independently
governing rules. A target without an applicable model selection choice can still use eligible in-session
workflows.
[Compatibility and verification](../../../technical-design/runtime/project-guidance.md#compatibility-and-verification)
