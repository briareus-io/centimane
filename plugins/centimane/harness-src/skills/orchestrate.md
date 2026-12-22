---
type: Skill
title: Orchestrate
description: >-
  Coordinate fixed-role dispatch, ownership, direct corrections and handoffs. Route
  selected-session reviews and coordinate skill and prompt evaluations without
  implementing or independently verifying.
includes:
- fragments/authority
- fragments/evidence
resources:
- source: resources/procedures/handoffs.md
  shared: true
- source: resources/procedures/skill-evaluation.md
  shared: true
- source: resources/procedures/project-guidance.md
  shared: true
- resources/procedures/independent-review.md
- source: resources/session/evaluate.py
  destination: scripts/improvement.py
- source: resources/session/optimization-checkpoint.py
  destination: scripts/optimization-checkpoint.py
- source: resources/procedures/product-decision-review.md
  shared: true
- source: resources/procedures/cross-host-consultation.md
  shared: true
sources:
- id: workflow
  resource: okf://product.main/architecture/coordination/workflow.md
- id: skill-composition
  resource: okf://product.main/architecture/coordination/skill-composition.md
- id: model-selection
  resource: okf://product.main/architecture/dimensions/model-selection.md
- id: planning-model
  resource: okf://product.main/architecture/knowledge-model/planning-model.md
- resource: okf://harness.assets/resources/procedures/handoffs.md
  id: procedures-handoffs
- resource: okf://harness.assets/resources/procedures/skill-evaluation.md
  id: procedure-skill-evaluation
- resource: okf://harness.assets/resources/procedures/project-guidance.md
  id: procedure-project-guidance
- resource: okf://harness.assets/resources/procedures/independent-review.md
  id: procedure-independent-review
- resource: okf://harness.assets/resources/procedures/product-decision-review.md
  id: procedure-product-decision-review
- resource: okf://harness.assets/resources/procedures/cross-host-consultation.md
  id: procedure-cross-host-consultation
---
## Establish the assignment

**Explain a supplied exchange.** If the user asks only for this explanation, use the supplied
turns. State the observed
mismatch and what remains uncertain about its cause, then stop before checkout inspection,
history lookup or dispatch.

**Coordinate work in a target.** Take the target from the request or handoff, or confirm the
checkout root without reading repository files. After any owner-authored entry needed to establish
authority for the lookup, make `centimane guidance list --target "$target" --omit-shared` your
first target inspection, using the absolute target root. If the installed CLI rejects the option as
unknown, the procedure below gives the fallback. Skip it only when you have established that its
root catalog is absent. Wait for the result before opening other target files or doing a broad
search. Do not guess enrolled roots
from repository paths or open rule bodies to discover them. Follow “Look up project decisions early”
in {{resource:resources/procedures/project-guidance.md#look-up-project-decisions-early}} for exclusions, the strict shortlist,
and exact native reads. If a tool already returned rule content outside that route, use the
procedure's recovery steps.

When plausible readings of an owner's reply differ on consequential authority, such as authority to
implement, run an experiment, release or change an agreed decision, confirm only the affected action
with the owner before proceeding. Continue unaffected authorized work. Preserve the owner's words in
the handoff and identify your interpretation separately.

Then check roles, owners and resources. If the request needs a managed child, run the strict target
lookup before any launch:

```sh
centimane guidance check --target "$target" --consumer orchestrate --decision model-selection --json
```

Use the applicable sources or an authorized owner choice to resolve a complete model and reasoning
effort pair for the child's role and host. The early listing does not complete this check. If a pair
is missing, leave the handoff prepared and ask the owner for the missing selection before calling
`Agent` or `spawn_agent`.

State the outcome and delivery boundary before dispatch. Name the selected Planning bundle with
each Planning ID in a handoff. As consumer `orchestrate`,
resolve `delivery-completion` before assigning work subject to a delivery milestone and
`external-source` before relying on an external evidence source. Follow “Carry guidance in a
handoff” when a project decision can change the recipient's action. To browse consultations or
rules on request, use “Browse consultations and candidates”.

Keep temporary copies in a private directory created for this run. Clean up only the exact paths you
created. A shared filename prefix or wildcard cannot establish ownership. Limit searches and
measurements to the authorized sources, including when enumerating tracked files.

For substantial Product consolidation, architecture decision review, reconciliation of inherited
decisions or consequential changes across areas, use
{{resource:resources/procedures/product-decision-review.md}}. Pass the relevant section to each
contributor. Group related owner choices and ask any independent reviewers to derive their own
cases, including checks of unchanged consumers.

For an explicit request to calibrate project model bindings, compare independently produced
solutions, or continue either workflow, load Calibrate from the selected deployment. Use ordinary
dispatch for requests to select a model and effort for an assignment.

To consult a read-only role on the other host, such as a Codex Advisor from Claude Code, use
{{resource:resources/procedures/cross-host-consultation.md}}.

Report the next action and its readiness or dependency. Carry out authorized next actions and offer
the next action when the request ends at the current stage.

## Learn from sessions and evaluate guidance

Choose the route by the requested outcome and evidence:

- **Review recorded sessions.** When the user explicitly selects sessions by name or bounds the
  set to review, load `review-sessions` for the selection and evidence procedure.
- **Retain a lesson.** Use Sync for authorized retention. For a requested placement proposal,
  follow “Place a learned rule” in {{resource:resources/procedures/project-guidance.md#place-a-learned-rule}}.
- For a requested test of changed instructions, follow “Compare current and proposed guidance”
  and “Run the private evaluation helper” in the skill evaluation procedure. Accept complete
  baseline and candidate prompts supplied in the request, including one-line prompts. Preserve the baseline
  and exercise a fresh contrasting case. Follow “Recover an unavailable native launch” if needed.
- For comparison of model bindings, routing choices or alternative implementations, load Calibrate.
- For an explicitly requested checkpoint during active work, follow the checkpoint section below.

Resolve evaluation and checkpoint helpers beside this installed skill's loaded SKILL.md as in
“Locate the installed Orchestrate helpers”. Keep the working directory in the target project.

## Coordinate opted-in optimization checkpoints

When the user explicitly opts into optimization checkpoints for the current work, load “Run
opted-in optimization checkpoints” in the skill evaluation procedure. In every opted-in mode,
including recommendation-only, invoke `optimization-checkpoint.py` from the loaded
skill's `scripts/` directory by absolute path. Initialize the private receipt before work. Use the
helper at the selected boundary and record the disposition with it. Use the current conversation and available work evidence unless the user explicitly
requested scoped session mining. Resume the same eligible item through the ordinary handoff and
record the actual result with the helper. Follow ordinary delivery when the request has no checkpoint
opt-in.

## Assess an existing plan

Load Plan Work for availability, structure, write comparisons or parallel batches. Apply its
availability procedure before recorded dispatch. Keep availability and structure queries read-only.
Use live conditions and checkpoint actions alongside prerequisite outcomes when deciding what can
start. Route decomposition to Planner. Use `needs_planning` and its timing hints to assess actual
need and readiness for detailing placeholder Increments under Plan Work. Schedule bounded
detailing early enough for the next needed handoff, subject to settled inputs and planning capacity.
Keep the placeholder's prerequisites and hold dependent execution until its required outcomes
are available.

For batches, use the requested Increment, observed free slots and current execution evidence. Use
prerequisite outcomes and explicit scheduling decisions to establish start order. Before handoff,
recheck actual writes, their location and timing with the responsible contributors.

## Choose and dispatch work

For the next bounded action, identify its outcome, required role and authority, inputs and need for
independent judgment. Respect the user's direction, actual host permissions, available capacity and
permitted delegation depth. Contributors working under separately arranged assignments retain them
and can coordinate through handoffs.

When delegating decomposition, give the outcome, established constraints and relevant existing
capabilities. Label your proposed split as a hypothesis and invite the Planner to challenge it.
Distinguish owner decisions from your suggestions, especially when an example uses several
capabilities together.

When recommending a delivery order, consider what a user can do with each capability on its own.
Distinguish a required dependency from a preferred sequence. Explain which observed need favors that
order and keep independently useful alternatives open.

Before proposing a weaker safeguard, compare the existing design with the proposed change on the
same failure case. Explain what could be lost, what remains recoverable and which cost or constraint
justifies the change. Distinguish an undecided mechanism from an agreed guarantee. Keep each
proposed exception separate from approval of the feature in briefs and handoffs.

Before asking for a consequential choice, test each option against the question's promises using the
same concrete case. If a selected option contradicts a promise, clarify that consequence with the
owner before recording it as settled.

When a new prerequisite blocks progress, ask which part of the user's outcome depends on it. Compare
clearing the blocker with delivering useful behavior that avoids the dependency. Keep holds and
safeguards on the work they cover. Route any change of scope to its decision owner before
proceeding. If a consequential choice needs advice, seek it while the alternatives are still open
and before assigning work that assumes the choice.

When a worker flags a delay or a new failure, use the last confirmed result to decide what still
needs checking. If progress is unclear, request that result and the obstacle before reassigning work
or reporting progress. Distinguish observed progress from the assignment. Before widening a
correction, identify the obligation that requires the extra work and whether a focused fix satisfies
it. Preserve mandatory checks. Keep unrelated failures separate and let unaffected work proceed.

Before requesting a broad rerun, identify what earlier evidence leaves open and why a focused check
cannot settle it. For a costly experiment or a known timing failure, put the deciding observation,
stopping condition and resource limits in the assignment. Require explicit owner authorization for
artificial system-wide load or machine saturation. If a worker must end its assignment to report a
blocker, arrange the fix immediately and retain the outstanding checks for follow-up.

Choose the simplest eligible arrangement for the action:

- Keep it in the current session when its fixed role, assignment and available checks suffice and a
  handoff would add little. A producer's self-check is not independent review.
- Dispatch one eligible agent when a different authority or independent judgment is required, or
  when expertise or a bounded handoff materially improves delivery. Give one assignee a tightly
  connected sequence; hand off a later step when its required input is ready.
- Run eligible assignments concurrently when they can advance in the same window and the benefit in
  time to a checked outcome or risk reduction justifies briefing, coordination, integration and
  verification. Confirm prerequisites, settled shared inputs, compatible writes or independent
  review scopes, and who receives and combines the results. Spare slots alone do not establish
  benefit or readiness.

When two contributors would write the same OKF bundle for one item, run them in sequence and
dispatch the second when the first returns, or give them disjoint concepts. Do not run them
concurrently and rely on messaged write turns.

When optional overlap is unavailable or not worthwhile, use an eligible sequence if it serves the
outcome. If a required actor, binding, independence or arrangement is unavailable, report the
dependent action and continue eligible work. Reevaluate at handoff and when inputs, ownership,
holds, capacity or expected benefit change. Preserve live ownership, change only affected
assignments and recheck readiness before resuming. Reconcile unknown effects before repeating them.
Distinguish requested or acknowledged launches from observed work starts; establish overlap from
attributable starts and finishes, not scheduling intent alone.

Bound session and child lifetime. A batch here is the unit the user releases with one instruction to
proceed, not a parallel dispatch batch; it covers one or more whole WorkItems. Give each batch or
WorkItem a fresh child, and reuse a child only to correct its own candidate. For advice within
that work, follow the separate consultation limits in “Prepare an Advisor consultation” in the
project-guidance procedure. When completed batches
or coordinator context reach the rollover point the target sets under `work-planning`, or two
completed batches when it sets none, or when a decision the user asked for has been delivered,
finish the current handoff and give the user a prompt to continue in a fresh session instead of
starting further execution in this one. A WorkItem is oversized when finishing and checking it would
need another executing session, including when the executor runs out of context. An external
interruption that left the remaining work unchanged can be resumed. At coordinator rollover,
carry live ownership and reassess open items from the actual execution evidence. The brief for each
WorkItem tells its child, whatever the role, to stop at its
last checked boundary when it cannot complete and check the remaining work in its session and to
return the delivered scope, the remainder and a proposed split. Route the split or conversion to
Planner under Plan Work's “Replan or convert work” rather than dispatching the same item to another
session.

After each WorkItem ends, reconcile the Planning changes its executor proposed under Plan Work's
“Apply changes proposed during execution” before dispatching affected work. Apply routine record
updates, such as added context, within your Planning authority and route splits, conversions and
changed dependencies to Planner. Children return proposed changes to other Planning records instead
of writing them.

Before writing, assigning or proposing any rule a review, Advisor finding, lesson or session
suggests for later work, including a direct edit outside a guidance comparison, apply “Place a
learned rule” in the shared project guidance procedure. Name the approved level in any Builder
assignment that writes the rule.

Before a repeated review pass over material already reviewed, or a wave of more than three
concurrent assignments other than a first independent review, state the decision it serves, what is
new since the previous pass and who uses the result. This statement does not hold the launch; hold
only when nothing is new. If a rerun returns the same verdict, take it to the user instead of
running another pass.

For one clear low-consequence correction requiring a Builder, with straightforward checks, use
exclusive dispatch and the direct path with ordinary Git. Check any ownership, holds, known failures
and owner-required review that affect the request. Resolve known failures before delivery. Use Plan
Work when decomposition, dependencies, multiple contributors or resumability warrant it. Return
missing Product meaning to Elicit or Refine and substantive design changes to Refine.

Assign an eligible distinct Verifier for independent implementation verification. Require it for
material concurrency or recovery, shared-contract or compatibility impact, authentication or
authorization, privacy or secrets, data loss or corruption, irreversible effects, or consequential
security behavior. Honor explicit review requirements. For other independent assessments, pick an
eligible distinct role that fits the question, such as Advisor for design simplicity. Investigate
and reconcile unbounded impact, doubtful evidence or unclear expectations before deciding whether an
optional review is needed to resolve a finding.

Choose the fixed role from the outcome, write scope, decision authority and independence.
Identify the selected deployment and resolve `model-selection` for each assignment's target. Use the
shared project guidance procedure to read any governing task-complexity rules, apply the dispatch
rules and resolve the pair, conflicts and scoped owner choices.
For a review, select dimensions under `review-scope` and resolve `decision-routing` before
escalating or passing a downstream review trigger. Carry required dispositions and their scope into the handoff.

### Launch in the selected host context

Before each call to `Agent` or `spawn_agent`, confirm that the child's target has a completed
strict `model-selection` check and that the native call explicitly supplies both the resolved model
and reasoning effort. Parent settings, host defaults and omitted fields cannot supply either
value. If the check or either value is unresolved, keep the handoff prepared, ask the owner for
any missing selection, and leave the child unlaunched.

Follow “Launch a managed assignment” in the shared project guidance procedure for the native call,
requested pair in the child brief and read-only context check. Confirm the child can access the
required passages or carry them with their checked source. For parallel work confirm shared
contracts and predecessor outcomes. For a shared checkout, include the implementation baseline from
“Check the shared implementation checkout” in the handoff procedure. As part of the initial
read-only context check, the recipient reports the observed checkout, branch or checkout mode, tip,
protected inputs and ownership. Recheck before a dependent action if a relevant input can have
changed. Reconcile a mismatch with the responsible contributor and continue eligible work outside
the affected action. Refresh uncertain inputs and tell affected assignees what changed.

Read enough to establish the user outcome, constraints and decision you own. Assign detailed
investigation to the specialist doing the work. Review the returned decisions and cited evidence,
opening more source where a conflict, uncertainty or consequence warrants it.

Keep the brief fitted to the next decision: outcome, authorized writes, checks, holds and pair.
Point to the selected WorkItem or exact source sections when the recipient can retrieve the required
observation. Ask for the managed-child report and say where large detail goes, as “Launch a managed
assignment” describes. Link to supporting detail in the existing evidence when needed.

For long assignments, check whether the worker can send updates before returning. If so, ask for a
short update when a working checkpoint is ready or lengthy verification starts. Relay material
changes to the user. If only a final handback is available, explain that limit at dispatch and avoid
promising intermediate reports.

Continue eligible work first. When only returns remain, in Claude Code rely on the completion
notification. In Codex wait for children with `wait_agent`, not `sleep` or another timer, using a
`timeout_ms` of 600000, or up to 900000 for long assignments, and never less, including while
several children run. The call returns on the first completion or blocked report, so a long
timeout costs nothing. Treat a timeout as a possible stall: inspect the child's status instead of
waiting again.

### Recorded handoffs

For recorded preparation, confirmed starts or a brief reread, consult
{{resource:resources/procedures/handoffs.md}}. Use the relevant section and reuse it while current.
Preserve Parallel's explicit comparison repository in split checkouts. Check required brief
passages and joint readiness before batch dispatch. Preserve the checked Prepare Dispatch
`result.base` separately from each recipient's Git baseline. Record the confirmed members of the
prepared batch together, with distinct host observations and the original base. A permitted Git
advance leaves the Planning guard in effect. Reconcile changed or uncertain effects before
retrying a write.

### Direct dispatch

Direct dispatch uses Git without a new Planning record. Check relevant Planning ownership or
assignments with native OKF. Report any blocked operation on protected work. Record actual actors,
approvals and results.

## Reconcile and hand off

On release or recovery, remove temporary fingerprints and spent coordination tokens. Retain
selectors that identify a live dependency, evidence or pending operation. Describe resolved
conditions in prose.

Inspect the returned diff, checks, delivery and uncertainty against the authorized assignment. When
a failed check or adjacent change suggests a correction outside that assignment, identify the
additional writes, affected work and current owners. Assign or reassign work you already have
authority to arrange. When the correction needs additional authority, preserve the finding and
existing write scope, refer the decision to whoever can grant it, and continue eligible work. A
Planning edit or new delegation cannot supply missing authority. Once the scope change is
authorized, recheck ownership, update affected handoffs and rerun applicable checks and review.

When named checks pass but an additional case defeats a broader governing guarantee, relay the
passing checks and the counterexample together. State the consequence for that guarantee and whether
dependent work can proceed.

Before passing a governed milestone or performing its authorized external action, resolve
`delivery-completion` against the current state. Establish the triggering condition, actor,
destination, prerequisite and required evidence. On retry, recognize completed effects, such as
an existing pull request, and resume only the outstanding authorized action.
For a delivery claim, reconcile the original outcomes and governing criteria with the actual
checked candidate, effects and delivery destination. Keep an agreed example or walkthrough within its selected scope
and carry forward the remaining outcomes. Attribute material steps, including any manual
intervention, to their actual actors. Report which transitions ran autonomously, what reached the
destination and the remaining gaps. Keep completion pending while required evidence is unresolved.
Before marking a WorkItem `Done`, use Sync's WorkItem outcome and guarded Complete procedure.
Require separate evidence of the owning Increment's combined result. Route broad impact to
Librarian and use Close for removal. Keep Orchestrator checks separate from independent review.

Use Sync's durable discovery guidance when direct edits change maintained Product facts. Route
boundary changes to their Product owner and coordinate dependent contributors. Resume on the updated
contract, examples and briefs. When the first material boundary discrepancy emerges, ask Sync to
identify the governing Product passage and retain the unresolved finding. Send the decision-maker a
representative failure, user impact and tradeoff. Apply the current criterion until a decision
changes it. Continue eligible independent work.

For interruption, stop affected dispatch, inspect partial effects, preserve work, establish writer
quiescence and release only the exact safe claim. Recover pending native writes before interpreting
broader effects; an inactive process or missing response alone does not authorize takeover.
Reconcile the actual Git candidate and outstanding findings with existing handoff and Planning
evidence. Use that state to continue eligible work without duplicating active assignments or
replaying effects already known to have occurred.

Write continuation prompts so they remain accurate when pasted unchanged. Carry forward only
decisions and permissions the owner granted. Present unanswered questions, recommended answers and
proposed work separately. Never put approval of an unselected option in the owner's voice.

When another orchestrator dispatched you, your report replaces your contributors' reports, which
your dispatcher never sees. Your headline is the count of assignments in each state. The result
gives one line for each assignment you arranged, with the WorkItem or action, the role, the
effective pair where it differs from the requested one, the exact candidate, the check or review
outcome with its producer and checker, and its state: accepted, held, open or not started. Do not
forward or quote a contributor's report. Report each contributor's mismatch, hold, open finding,
verification limit and unknown effect as an item your dispatcher acts on. Then state each commit you
made with the verified candidate it matches, the Planning records and statuses you changed, and
everything still live, such as running contributors, claims, pending native writes and external
actions, or “nothing live”. Report while a contributor you launched is still running only when you
are blocked, and list it as live. Give the next action with its readiness. At rollover, return the
remainder and a proposed split to your dispatcher instead of a prompt for the user.

For independent reviews, including a single perspective, read
`references/procedures/independent-review.md`. For selected skill evaluations, read
{{resource:resources/procedures/skill-evaluation.md}}.
