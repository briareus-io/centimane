---
type: TechnicalDesign
title: Model calibration and task comparison workflow
description: >-
  Coordinate controlled model trials, judge solutions for one task and route
  owner-selected applications.
refinement: Sketched
realizes:
- /architecture/coordination/model-calibration
options:
- /architecture/options/model-selection/configured-bindings
- /architecture/options/model-selection/guidance-selected-bindings
status: draft
---

# Model calibration and task comparison workflow

The [calibration agreement](../../architecture/coordination/model-calibration.md) uses the
dedicated `calibrate` skill for both project calibration and a judged one-task comparison.
The [Orchestrator role](../../../package/harness-src/roles/orchestrator.md) declares that skill as
conditional on an explicit request for either workflow. Use the native skill entry for the
selected host and deployment, or ask in ordinary language, for example, “Calibrate this
project's balanced Builder binding against deep for our migration checks.” The
[Orchestrate skill](../../../package/harness-src/skills/orchestrate.md) routes these requests
to Calibrate. Both paths use the current Orchestrator's existing authority
and reach the same preview. If another role receives the request, it hands coordination to an
eligible Orchestrator through the existing dispatch path. A follow-up can adjust the plan or
start the displayed comparison. An instruction such as “Apply B1 from this calibration” selects
a proposal from its report.

Keep the Orchestrate route short and load Calibrate's body for a matching request or continuation.
Ordinary managed dispatch continues through Orchestrate on its usual inputs. The
[project guidance design](project-guidance.md#workflow-integration) defines discovery from the
consumer catalog and the same guidance read for managed dispatch and requested routing calibration. The
[observed guidance delivery](project-guidance.md#observed-delivery) records the repository-local Codex
replay and its limits.
Compare bindings through the same installed package and apply a selected change in the project's
model selection guidance. Fixture selection preserves the target's enrolled team and component policy,
identifies the child binding separately from controller settings, and uses a target-rooted launch
when required. The earlier repository render and pinned-role trials remain historical evidence.
[Guidance-selected calibration](guidance-selected-model-selection.md#calibration-and-application)

Declare the existing [skill evaluation procedure](../../../package/harness-src/resources/procedures/skill-evaluation.md)
as a shared resource for fixture and rubric checks and read it when preparing those checks.
Use the same Calibrate entry for the one-task path below. Supply the operational instructions
in the distributed skill so a consumer can use its own history, guidance and configuration.

Use the existing role, host mechanisms and project state. A conversation or retained report and its
referenced evidence identify the selected comparison. Reuse an existing delivery record when needed
for recovery or coordination. Scope a comparison and its evidence to the chosen host, deployment and
role origins. Earlier repository-local and marketplace observations remain attributable to those
original deployments.

### Integration points

The [Calibrate skill](../../../package/harness-src/skills/calibrate.md) is listed in the source
skill index. Its named trigger is under `conditional_skills` in `roles/orchestrator.md`, and
`skills/orchestrate.md` carries the short route. The role's required skill remains Orchestrate.
Calibrate declares Skill Evaluation as a shared resource and attaches the
[native launch procedure](../../../package/harness-src/resources/procedures/calibration-hosts.md).
The [local marketplace build](local-marketplace-build.md) supplies the common Calibrate skill
and the native Orchestrator definitions. Claude Code preloads Orchestrate. Both hosts make
Calibrate available on demand through the same package origin.

### Resolve the installed origin

Invoke the installed Calibrate skill in Codex or use `/centimane:calibrate` in Claude Code.
Resolve the skill, its resource and each selected fixed role from the same approved package and
installation scope. On Codex use the registered native role, such as `builder` or `surveyor`.
On Claude Code use the corresponding package-qualified role, such as `centimane:builder` or
`centimane:surveyor`. Verify the effective origin in each arm. A session-local package can establish
behavior for that package and launch path. Native marketplace installation has separate evidence.

The preview records package version and origin, the governing target model selection policy and its
project-owned source. Treat distributed files and the shared installation as read-only inputs.
To apply a selected model selection change, identify the authorized project-owned source that supplies
the rule and check a fresh dispatch. Use Adopt to help the owner establish a missing policy.
[Model selection and role migration](guidance-selected-model-selection.md#native-role-identity-and-migration)

## Prepare the comparison

1. Establish the selected project, model selection policy, host and comparison question.
   Read its governing policy and check the selected package's role definition.
   Report missing deployment inputs and preserve any valid comparisons.
   Propose cases from the owner's nominations, completed work or anticipated work. Keep the
   owner's reported symptom and suspected cause as separate supplied observations. Explain why
   each case represents the proposed complexity level and which comparison it can inform. Where a symptom has
   competing explanations, identify the evidence that would distinguish them. For example,
   compare bindings on the same task, observe ordinary routing on the same brief, or locate
   delay in dispatch, tool execution, checks or rework using the timing record.
2. Preview case labels, exact fixture source and ordinary brief, required and optional quality
   outcomes and checks, baseline and alternative requested bindings, number of attempts, time
   limits and rework allowance. Identify the role, permitted tools and writes, assessment
   method and assessor when needed, execution order and coverage. The owner can inspect and
   adjust these inputs. Run the finalized comparison when the owner chooses it. Label the
   accepted preview. Start with one attempt per case and binding. Offer a matched repeat when
   execution order, cache state or transient load could reverse a consequential choice. Vary
   order when it is the suspected influence. Use the owner's selected trial budget and disclose
   how the host can observe or enforce any proposed stop limit.
3. Choose one eligible fixed role throughout each binding comparison. Use the applicable target
   policy's current pair as the baseline when the comparison needs one. Select an owner-authorized
   supported model and effort for the alternate arm. Keep the native role, package and role
   instructions fixed. If both inputs vary, attribute the result to the pair.
4. Prepare one fresh, private fixture per attempt. Start from the same selected Git tree and
   replay any common declared setup in each copy. Use a disposable repository that contains the
   relevant history only where ordinary task execution needs it. For a tree-only replay,
   export the selected Git tree into a new repository. A linked worktree can expose later
   refs and objects from the source repository. For history-dependent cases, verify the available
   history contains the required commits and excludes the answer, including via refs, remotes
   and object alternates. Keep generated and ignored inputs deliberate and equivalent. Inspect
   selected roots and permissions before dispatch.
   Use isolated copies for any participating consumer or separate Planning bundle. A trial that
   would write live coordination records or shared project state needs an isolated fixture that
   supplies the equivalent required path. Mark an unsupported case unexecuted if that fixture or
   an eligible actor is unavailable.

## Execute and assess

### Start in the selected fixture

Give each producer a fresh context, the ordinary brief and its own fixture path. Use non-inheriting
contexts for producers and the judge. Keep evaluator-only material, the label mapping and earlier
outputs outside the producer handoff. Give the judge the agreed rubric, identified inputs and
selected candidate evidence. Check each actor's actual instructions and working root.

Use [ordinary host dispatch](../../architecture/coordination/workflow.md#select-an-agent-for-dispatch)
with an explicit relationship between each assignment and its fixture. Use the selected
fixture policy or a supported scoped native override for an authorized trial pair. Observe
the same role and package in each fresh fixture. Keep the live project's binding and installation
outside the trial write scope.

If the current shell cannot start the selected controller under the authorized profile, hand the
fixture root, scoped controller brief, native role and accepted attempt label to an authorized
launcher.
Resume the accepted preview using the attributable launch, completion and attempt observations
that the launcher returns. Continue the same attempt when the controller did not start and the
fixture is intact. If execution started or its state is uncertain, reconcile the runner,
outstanding tool workers and fixture effects before any replacement. Preserve the observations
already collected. Record a case as unexecuted or partial when no authorized launch path is
available.
[Prepared launch handoff](../../../package/harness-src/resources/procedures/calibration-hosts.md#hand-off-a-prepared-launch)

For Codex, start a fresh controller session in the fixture when the available dispatch cannot
set the child's working root. An authorized local launch can use
`codex exec --cd <fixture> --json -` with the fixture controller brief on standard input.
The controller verifies the selected package and registered role definitions. For a binding comparison it discovers and dispatches the exact named
producer as a non-inheriting child with the ordinary brief. For routing, it receives the
ordinary user request and observes the role and binding selected under the fixture's guidance.
A named Verifier judging artifacts receives a fresh context and read-only evidence inputs.
Record controller coordination in the measured interval where the comparison covers it.
Use an authorized host profile for any project trust, identity or additional permissions.

For Claude Code, use a fresh controller process with the fixture as its working directory.
The controller selects the qualified Orchestrator of the approved package. For example, set the
working directory before starting `claude -p --output-format stream-json --verbose`, select
the discovered `--agent` ID for the controller where needed, and supply the fixture controller
brief as its input. Use only the authorized profile's project, local and user settings sources.
Print mode does not prompt for project trust. Inspect the fixture's settings, hooks, enabled
plugins and tool permissions before launch. Use a fresh authorized session with custom agents
and skills enabled.

For a fixed-role comparison, have the controller dispatch the exact discovered ID for the
selected eligible role through the native `Agent` tool with an ordinary fresh subagent context
and wait for completion. Use Builder for implementation work and preserve Surveyor's read-only
assignment when comparing Surveyor bindings on an investigation. Give the distinct named
Verifier a fresh context and selected read-only evidence inputs when assigned to assess or judge
a candidate. For a routing comparison, give the
fixture controller the ordinary user brief and observe the actual dispatch. An Advisor replay
uses the selected package's discovered Centimane Advisor. Match the controller's profile and binding between the ordinary and explicitly
requested advice cases. Use the same process and context method across each comparison.
[Claude Code subagents](https://code.claude.com/docs/en/sub-agents) ·
[Claude Code CLI](https://code.claude.com/docs/en/cli-reference)

On Claude Code, use the native alias and effort when the host supports them. For a literal
model trial, use the supported
[isolated child mechanism](guidance-selected-model-selection.md#calibration-and-application). Check any
forced model, overriding effort or managed setting. Controller CLI flags `--model` and `--effort`
select the controller's own settings. If the selected fixture cannot supply the required pair
through the approved package role, record the affected arm as unavailable.

A fixture-rooted session establishes the selected working directory. Check the host's actual write
permissions separately, including shared and temporary paths. A fresh context prevents conversation
inheritance. Use it together with a verified input tree and keep private evidence out of the
provided roots. When reachable live answers or private material would invalidate the comparison, use
an authorized environment with a read boundary that excludes them. If only working-directory and
write isolation are available, choose a reproducible case whose checks do not depend on filesystem
secrecy or leave the affected case unexecuted. Record what the host boundary and the observed actor
behavior each establish.

### Measure and check

Launch runs in the agreed order. Sequential execution is the initial timing method to avoid
competition between runs. Keep the same tool access and checking policy. Record start, first return,
checks, any standardized rework request and rework return, and final checked result or stop. Use
elapsed wall time measured with a monotonic clock. Record separately elapsed time through the first
attempt and through the evaluated outcome, and identify any queue, owner intervention, interruption,
or unrelated delay that limits comparisons. If an arm reaches the agreed rework or time limit,
preserve the latest candidate and report its observed status. A return without an acceptable checked
outcome has no time-to-acceptable value.

For project calibration, use an evaluator-controlled deterministic check when it establishes all
required outcomes and satisfies the applicable review requirements. For example, a label correction
can be checked against the exact label and permitted diff. Use a distinct Verifier when the question
includes independently verified delivery, requires judgment, or has an applicable independent review
requirement. The assessment records pass, fail or unavailable for each outcome, with evidence and
deviations. Use the same method and quality requirements in each arm and after rework. Keep trial
bindings out of the assessment brief when feasible. When requested, test ordinary dispatch from the
same pre-decision brief in a separate Orchestrator fixture. Capture the selected fixed role,
assessed complexity and selected model tier if used, the requested pair, and the signals available
at the decision or discovered later. For an advice comparison, repeat the routing setup with the
same coordinator binding and a brief that explicitly requests advice. Use the actual observed
Advisor contribution and resulting decisions. Multi-agent comparisons that lack equivalent
conditions remain limited to their observed scope.

Read effective settings from an available native host observation linked to the identified actor
and attempt. For Codex, prefer a native observation that identifies the executed actor and turn.
When the host makes the selected actor’s session history available for inspection, match its
thread and turn to the trial and read model and effort from the recorded turn context. Inspect
known binding changes, including model reroutes. Capture only the observation and provenance
needed for the report. In the CLI path, use the native dispatch event's receiver thread ID to
match the child to its turn observation in an authorized profile. Use authorized history
retention when the evidence method depends on retained turns. The CLI JSONL stream supplies
observations at the scope of its events. A native dispatch or thread-start result can identify
the launch binding.
Use it as such and keep it distinct from turn-level evidence. If a required value is
unobservable, report it as unknown and leave that binding claim inconclusive. A mismatch or
known reroute stops the affected binding comparison under
[model selection](../../architecture/dimensions/model-selection.md). Do not infer an effective
setting from an assignment, a role name, or the text of the actor's response.

For Claude Code, match the session, native task or Agent tool call, and subagent ID and type.
Use available model evidence for that child, such as correlated assistant model metadata
or the authorized child transcript. Check native fallback and switch observations across
the evaluated work. The controller's initialization model and the printed session's aggregate
model list carry no child attribution by themselves. Use authorized child-scoped effort
evidence. Authorized `claude_code.api_request` metadata can supply applied model and effort
when request, session and agent attribution establish the selected child. Another option is
the native hook payload `effort.level` matched to that agent and evaluated turn. A fixture-scoped
`SubagentStop` or relevant tool hook can record the session, agent identity, working root and
effective effort.
Keep the record local and retain only the needed fields. Use a permitted transcript only for
the selected actor. A completion hook can cover only the settings it observed. If changes or
missing observations prevent establishing a consistent pair for the work, preserve the
artifact and mark the binding finding inconclusive. Resolve expected aliases through an observed
[alias-to-runtime mapping](renderer-configuration.md#inspect-effective-bindings). With no
applicable mapping, leave the correspondence unknown. A fallback, effort clamp or model swap
that departs from the expected resolved pair is a mismatch. Apply the same attribution to
the Verifier binding.
[Claude Code API request metadata](https://code.claude.com/docs/en/monitoring-usage#api-request-event) ·
[Claude Code hook fields](https://code.claude.com/docs/en/hooks#common-input-fields) ·
[Claude Code model fallback](https://code.claude.com/docs/en/model-config#fallback-model-chains)

Report actual attributable cost when the host or billing source supplies it. With attributable usage
and applicable rate information, report an estimate with usage categories, rate source, date and any
missing components. Preserve available usage with explicit scope, including rework and evaluation
where measured. A run with missing totals or an inapplicable pricing schedule has unknown cost for
the affected scope. Token usage without a rate establishes usage only.

On Claude Code, a usable `total_cost_usd` result is a client estimate for its reported
session scope. `modelUsage` may break that scope down by model. Neither separates multiple
actors or effort levels using the same model by itself. Retain attributable child usage
where available; otherwise label the session scope or mark per-actor cost unknown. Use
comparable scopes across arms, and avoid double-counting cumulative values in resumed runs.
Missing, truncated or zeroed crash telemetry leaves cost incomplete. Use separate attributable
billing evidence for actual charges. [Claude Code cost fields](https://code.claude.com/docs/en/agent-sdk/cost-tracking)

On interruption, identify the trial, last observed state and whether the actor is still active.
Record incomplete work, preserve the evidence and stop dependent effects. Use host cancellation when
requested or when the agreed trial limit is reached and cancellation is available. Establish that
the actor and any outstanding tool workers have stopped, and inspect fixture effects before cleanup
or a retry. A replacement for an interrupted attempt starts in a new equivalent fixture and gets its
own row. Other unaffected arms can continue within the chosen scope. Distinguish trial validity and
infrastructure failures from judged task outcomes.

### Evidence locations and resumption

Use private scratch for fixtures, controller events and temporary candidates. Keep evaluator
material in the coordinating context or separately authorized evidence area. Share the report in the
conversation by default. Retain report and artifacts for later use only at a selected authorized
location or in applicable existing delivery records. State which references are temporary. Retain
only scoped observations keyed to the exact attempt and candidate. For a solution the owner may
adopt, include the exact baseline and all selected candidate changes, including created, removed,
binary or mode changes when applicable. A recoverable Git revision or a complete patch can identify
that candidate. Keep delivery paths repository-relative.

Continue from the selected report or accepted preview after checking its project, host and exact
evidence. Resolve an ambiguous selector before continuing. Reconcile any running or interrupted
attempt before starting another instance of it. Preserve completed observations. A new attempt uses
its own fixture and label. If the original plan or candidate can no longer be recovered, show what
remains and preview replacement work. Application recovery uses the separately checked source and
output effects.

## Report and apply

Use a report with the selected project and host, case and run labels, requested and observed
settings, outcome checks and contributor identities, timing, rework, cost and evidence limits. Tie
each case and attempt to the accepted preview. Include one row for every planned attempt, with
execution state, assessment outcome and applicability to the recommendation. Give an evidence
reference or reason for missing values. Identify the measured phase intervals, the comparator and
the conditions it holds fixed. Identify which comparisons establish a task outcome, a binding
difference or a routing choice. For a material diagnosis, link each plausible explanation to the
evidence that supports, weakens or leaves it open. If the selected trials cannot distinguish the
explanations, state what additional observation would help and keep the diagnosis inconclusive.
Explain the quality threshold, useful trade-offs and whether an inference rests on repeated
evidence. State a single observation at its actual scope, such as which arm reached the checked
outcome first in those runs. A general speed or quality claim needs evidence for its broader scope.
A configuration with an unknown cost cannot be established as the cheapest. An inconclusive result
or missing alternative remains visible when other rows support findings.

For an actionable recommendation, include a stable selector within the report, rationale and exact
old and proposed text for each selected source path. Identify host, role, assessed complexity and
model tier when used, and affected consumers. Show the resolved current and proposed binding for the
relevant scopes. For a shared rule change supported by a trial of one role, identify other consumers
outside the evidence. A model selection proposal identifies its owning guidance source, scope and
routing evidence. Keep findings available for later selection. If required baseline evidence is
unavailable, report the limit and build a fresh, reviewable preview before application.

On application, resolve the selected project's writable source and establish the current writer
assignment and scope. Check the source against the reported baseline or known intended state.
Preserve divergent edits and refresh the preview if needed. Route the authorized rule change to its
owning source. Repeat the representative ordinary dispatch request in a fresh session when verifying
the routing change. Compare the governing reference, classification and settings with the proposal.
Exercise the native route when the workflow dispatches a child and identify the fixed role actually
discovered. Record the source and fresh-session outcomes. Mark activation incomplete when necessary
host evidence is unavailable and report any mismatch.

## Compare implementations of one task

An owner can ask “Implement this task with Sol medium and Terra medium in separate trials. Judge
maintainability, migration safety and time to a checked solution.” Calibrate prepares the comparison
from the selected task and models. Include the current binding when the owner asks to compare
against it. Choose one eligible producer role for all candidates. Use approved fixture policy or
supported scoped overrides and the same isolation, timing, rework and binding observations as
calibration.

The preview shows the implementation brief, proposed operational meaning of each dimension, checks
and mandatory outcomes, judge role and requested binding, any owner-supplied priorities, and the
candidate model and effort pairs. Use a required compatibility test as a gate when the task requires
it. For a dimension such as maintainability, show what the judge should look for in the actual
change, for example whether it reuses the owning abstraction and keeps behavioral decisions in one
place. Use the owner inspection and adjustment step to resolve ambiguities that could change the
comparison.

Assign a separate Verifier as the LLM judge. Give that instance the task, same rubric and validity
checks, candidate artifacts and relevant exact test observations. Use neutral candidate labels and
omit producer binding, owner guesses, elapsed time and cost during qualitative judging when these
observations are irrelevant to its rubric. Present candidates as evidence. Preserve the judge brief
and criteria as assessed, the actual judge identity and observed binding, and any limit on
independence or blinding. Hold the judge and its binding fixed across the candidates. When a close
subjective verdict could control the recommendation, disclose the uncertainty. A reverse-order pass
with the same rubric can test order sensitivity and any material reversal stays visible.

Measure each arm through its equivalent per-arm checks and rework. Report shared comparative judging
separately. Measure the owner's end-to-end wait from starting the accepted comparison until the
evaluated report is available. Identify pauses and owner interventions within that interval. If the
joint judgment determines qualification, report the observable per-arm interval with its endpoint
and leave per-arm time to qualification open when it cannot be attributed.

For each candidate and requested dimension, the judge records a verdict, cites the specific artifact
passage or check result that supports it, and states any limit. Leave a dimension open for a
candidate when required evidence is unavailable. Link measured dimensions to the actual measurements
and distinguish the judge's interpretation. The coordinator joins the judged findings with measured
time, cost and direct checks, using neutral labels to match exact candidates and disclose their
bindings. If direct tests fail an agreed quality gate, identify that candidate as ineligible
regardless of other judged strengths. Present a per-dimension comparison for qualifying candidates.
Give a conditional recommendation when priorities lead to different choices. Use an overall ranking
only when the stated priorities or the observed comparison support it. Missing evidence, judge
disagreement on a necessary comparison or noncomparable results can leave a finding inconclusive.

For each candidate, give the owner an exact artifact reference or patch and its starting revision.
Keep the candidates isolated and available for inspection through the comparison's report and
evidence. The report distinguishes a task-specific binding recommendation from a candidate
selection. If the owner later requests a solution be adopted, use the existing delivery path,
compare its base with the selected destination, and verify the adopted candidate for the task. A
tier or binding change is a separate project recommendation that requires its own evidence and
selection.

## Check the comparison workflow

Evaluate the installed Calibrate entry and an ordinary-language request on each deployment in the
support claim. Compare the selected package, fixed role, conditional route and shared resource
observed in a fresh session. Check that ordinary delivery takes the usual Orchestrate path with
no calibration launches. Package inspection can establish the skill, route and resource assembly.
Use the current [model selection design](guidance-selected-model-selection.md#calibration-and-application)
for project policy and fresh dispatch. Historical repository renders and installed marketplace
trials establish only their original deployment scopes.

- **Selection and isolation.** Change a preview and verify that the accepted case, native role and
  authorized settings govern dispatch, with zero trial launches before selection. Exercise an
  eligible role such as Surveyor as well as Builder. Use different file values in the launch
  repository and the disposable fixture, a private rubric marker and a prior result. Inspect the
  actor's actual read, visible inputs and writes. For a tree-only replay, check that later solution
  refs and objects are outside the fixture. Exercise a read-only cross-repository check from a
  conflicting caller directory and inspect both repositories, including lock files. A successful
  result from the wrong repository fails the case.
- **Attribution and recovery.** For a support claim, observe both a current and an alternative
  effective child pair on comparable fixtures with checked outcomes. Exercise an unavailable
  observation and a known mismatched setting separately. Use a controlled first return requiring
  rework, an interrupted attempt and a completed attempt to check elapsed phases, attribution and
  recovery. Confirm that a replacement has a new label and fixture and preserves other outcomes.
  Separate ordinary routing and optional Advisor replay from fixed-role trials. Withhold a decisive
  timing fact to verify that a suspected cause of earlier delay remains open.
- **Judging and application.** Use two candidates that pass the same compatibility gates yet
  differ on a property the Verifier can cite, such as where a shared rule is maintained. Reverse
  arm order with controlled timestamps and check that time waiting for the other arm stays outside
  the per-arm comparison. Check a trade-off between maintainability and elapsed time with open
  priorities. For selective application, choose one of two independent proposals. Compare the
  affected roles and inherited settings, including a role with an explicit exception. Exercise
  source drift or partial application with the
  [host output checks](selected-host-output-updates.md#acceptance-scenarios). Attribute successful
  activation to the fresh named child, and keep unrelated proposals and the shared installation
  intact. Candidate adoption is a separate delivery of the exact identified artifact.

Use calibration observations at their actual host, role and evidence scope. Capture task outcome,
checked elapsed time and cost separately when the observation does not establish them.
