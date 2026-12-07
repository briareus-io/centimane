---
type: Guidance
title: Elicitation and requirement definition
description: >-
  Discover material requirement distinctions and author observable scoped Product
  definitions.
sources:
- resource: okf://product.main/architecture/knowledge-model/product-model.md
  id: product-model
- resource: okf://product.main/architecture/coordination/workflow.md
  id: workflow
---
# Elicitation and requirement definition

Use this procedure when the desired behavior is ambiguous, changing or missing. Start with the
authorized request and existing Product knowledge. Select the questions and examples that could
change the target; an already clear correction needs no fresh discovery exercise. The selected
Product bundle guidance supplies its concept meanings and authoring constraints.

## Discover the distinctions that matter

Describe the consumer's situation before choosing a solution: what they are trying to accomplish,
what starts the interaction, what they can observe and what must remain protected. Separate the
requested outcome from a proposed mechanism. A request for a queue may mean that the caller needs to
leave and return later, that a response takes too long, or that work must survive a disconnect.
Those needs imply different behavior; the word queue alone does not settle them.

Use contrasting cases where they reveal uncertainty. A normal case shows the intended outcome; a
boundary case tests the meaning of terms such as empty, complete or current; a denied case exposes
permissions and protected state. Another consumer's goal can reveal a conflict that a happy path
conceals. Choose only relevant cases, using established answers rather than asking the user to
repeat them. Do not infer a new requirement merely because a hypothetical case is imaginable.

| Case to consider | Material ambiguity | What resolves it |
| --- | --- | --- |
| A consumer acts on a selection | Which items are in scope? | The existing selection contract or a scoped intent question |
| An empty selection or missing input reaches the action | What result or refusal should the consumer see? | An observable outcome agreed for that boundary |
| A privileged consumer acts on another party's resources | What does that privilege permit in this case? | The applicable authorization requirement or a decision from its owner |
| Relevant state changes during the action | Which version governs the result? | The consumer's consistency need, then Architect-owned contract or design refinement |

When a change affects how an extension is authored or used, trace both journeys. Give a maintainer
an unfamiliar supported requirement and determine what they need to author and enroll it from the
delivered materials. Then start with the ordinary consumer request. Identify what the workflow must
discover on its own, what observable result the extension changes, and what assistance the user
would reasonably need to provide. When target selection matters, include a second plausible target
whose rule would produce a different result. Use the smallest contrast that exposes a requirements
gap.

Record a material unanswered question with the definition it affects and who can resolve it.
Continue work that can proceed independently. Resolve questions about required guarantees with their
owners before choosing a dependent implementation.

## Place the meaning in the right concept

Use the existing concept whose meaning owns the statement; create an independent identity when
reuse, ownership or retrieval warrants it. Split a compound requirement when its parts have
different owners, applicability or independently assessed outcomes. Preserve any shared obligation
by reference, without requiring one record per sentence.

| Statement | Likely home and reasoning |
| --- | --- |
| The consumer needs a particular outcome | Intent explains purpose and consumers. A Capability defines observable behavior. |
| The consumer can choose among supported alternatives | Variants own the observable differences. Confirm which combinations are supported. |
| The implementation uses a particular mechanism | Technical Design owns the choice. Identify any externally visible guarantee that needs definition. |
| Existing state survives a refused operation | A Criterion owns the observable obligation. The technical contract traces to the applicable behavior. |
| A priority guides choices across architectures | A Product principle explains the tradeoff it guides. |
| Every writer preserves a storage guarantee | Consider a shared Contract or Invariant and assess where the guarantee actually applies. |

Check whether a distinction changes consumer-visible outcomes or instead varies a technical
realization; keep quality constraints with the scope whose outcome they qualify. Criteria own
observable acceptance targets and user-promised values; contracts own technical constants and trace
up to the applicable behavior. Product definitions retain their semantic paths and never gain
Planning tasks or backlinks.

## Make criteria interpretable and observable

For each material outcome, establish enough context to distinguish success from a plausible wrong
result: applicable consumer/configuration, starting condition, action, observable result and any
state that must remain unchanged. These are reasoning prompts, not mandatory new fields or a fixed
sentence template. A criterion may be manual when the outcome requires human judgment; identify what
that judgment concerns rather than pretending a numeric proxy establishes it.

Name the result and any preserved state precisely enough to reject a plausible wrong outcome. For
example, a refusal check can require both the contract-defined refusal and an unchanged destination.
That distinguishes a correct refusal from an error reported after truncating the destination.
Analyst defines the outcome, Architect settles the enduring mechanism and contract details, and
Planning selects methods for the actual execution scope.

Check applicability explicitly when alternatives interact. Distinguish selected scope, excluded
scope and undecided cases. Keep authoritative applicability in its Product definitions and
relations.

For worked criteria, use the shared design example referenced by the Elicit skill and read “Criteria
and public behavior.”

## Hand off the resolved requirement

Return the clarified outcome, scope, exclusions, applicable Product definitions and criteria, and
material unanswered questions. Distinguish user statements, established source facts and proposed
interpretations. Missing behavior returns to Analyst; contract or mechanism choices go to Architect;
execution decomposition goes to Planner under the existing workflow. Record only the authorized
requirements and preserve uncertainty where resolution is still pending. A polished requirements
paragraph is not evidence of implementation or acceptance.
