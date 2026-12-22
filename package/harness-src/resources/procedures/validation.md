---
type: Guidance
title: Validation procedure
description: >-
  Select proportionate checks and assess whether their observations support the assigned
  behavior.
---
# Validation procedure

Choose checks proportionate to the changed behavior, its consequences and the assignment. Use the
applicable contract and assigned methods to establish expected behavior; this procedure helps select
and assess checks without adding an approval or review requirement.

## Select checks

For each material behavior, ask whether the check reaches the changed path under the relevant input
and configuration, and whether a plausible wrong implementation would produce a different
observation. Ground the expected outcome independently in the applicable contract or requirement,
not solely in the implementation under test. Reuse applicable checks when their evidence is
adequate; add focused checks where needed. Cost and scope follow the behavior and consequences, not
a fixed count, mandatory mutation testing or a blanket full-suite rule.

For compatibility with another implementation, compare representative inputs with that
implementation when available and authorized. Include a case where the two interpretations differ.
Keep the comparison scoped to the versions, settings and cases exercised.

Choose mutations that test a specific risk. Stop when they answer the question. Before expanding to
a broader campaign, identify the remaining uncertainty and why a focused case cannot settle it.

Before an extended stress test, load generation, fuzzing campaign or repeated broad run, name the
unresolved decision, why a smaller check cannot settle it and what result will end the run. Set time
and resource bounds up front. Stop at the deciding observation or the bound and report remaining
uncertainty. For example, one reproducible deadline overrun can establish a regression. Mapping the
entire performance curve needs its own reason. For intermittent failures, prefer a controlled
trigger over repeated full suites when it exercises the same condition.

Use an isolated fixture for load and a separate snapshot for baseline comparisons. Leave the shared
working tree intact. Obtain explicit owner authorization before generating artificial system-wide
load or saturating a development machine. Track the processes and temporary paths the run creates
and clean up only those, including on interruption. Never terminate processes by name across the
host.

When reviewing changed workflow integration, choose a plausible wrong result from the governing
capability or criterion independently of the candidate's worked example. Identify the latest point
at which a consultation can still prevent it. For example, if a tracker item requires a merged pull
request, start with the original pull request open and inspect the tracker state before and after a
simulated merge. The first attempt leaves the item open and the later attempt resumes from the
original pull request. Check actual state transitions and resource identity.

For a governed behavior, tie each material acceptance condition to the trigger, the action through
the public path and the observable result. Supply the inputs the governing passage calls for, such
as the retained fixture, receiver and version. When a missing input changes what should happen,
exercise that case separately and observe what is held. Report a planned check as planned when the
public action did not run.

Consider the examples that match the risk.

- **Fixture or fallback:** If a loader should select a fixture but silently falls back to defaults,
  a successful load alone proves little. Give the fixture a distinctive permitted value and assert
  that value in the result; also exercise the relevant fallback when that behavior is in scope.
- **Published examples and tables.** Run changed examples using their documented setup,
  catalog and rule values. Make a fixture from the guide's own excerpts when they define the setup.
  For a changed Markdown table, check rendered row and column alignment, including escaped pipes
  and blank lines that can end the table.
- **Exact members or count:** If the contract requires a particular set of enabled roles, a count of
  three passes with the wrong three. Compare the actual set to the independently expected set,
  including unexpected members, unless only the count is the obligation.
- **Absence and a positive control:** To claim that a prohibited event was not emitted, first show
  that the observation channel sees a known emitted event under comparable conditions, and observe
  the relevant interval and scope. A disconnected listener cannot establish absence.
- **Public path:** A helper may correctly reject conflicting options while the command never calls
  it. Invoke the public command with both options when parser and command wiring matter; derive the
  expected rejection from the contract.
- **Selected target and effects.** When a command can act on a different repository, invoke it
  from a caller with a plausible competing configuration. Use a distinctive result to confirm the
  selected target. Compare relevant tracked and untracked state in both locations before and after
  the applicable preview, apply, or repeat run. For a read-only result, check that relevant bytes
  are unchanged and look for incidental state such as lock or journal files.
- **Setup preflight.** When changing a setup refusal, identify the state or guarantee it protects.
  Pair a supported existing or customized repository that must pass with a case that must refuse.
  Check the reason for refusal and inspect the protected state after the attempt.
- **Text and JSON:** For a command with both modes, exercise equivalent flag and JSON requests
  through the executable. Check both presentations against the same expected findings and
  coverage, including an incomplete result when supported. Inspect standard output, standard
  error and exit status separately for a rejected invocation or an execution failure in scope.
- **Instrument sensitivity:** A latency probe rounded to seconds cannot establish a millisecond
  threshold. Use an instrument and sampling method able to detect the required difference, and
  disclose resolution or coverage limits that affect the conclusion.

## Quantified and concurrent behavior

When a source scan estimates impact, distinguish candidate matches from observed behavior. Check
representative cases through the actual consumer before calling them defects. A count of matches
alone cannot tell how many are false positives.

For a numeric claim identify the quantity and unit, threshold or comparison baseline, workload and
relevant environment. Record controls such as configuration, concurrency, data size and warm-up
where they affect the result. Choose measurement duration, sampling and instrument resolution that
can meaningfully distinguish the claim; report variation and uncertainty rather than implying more
precision than the observation supports. A timing result in one environment is evidence for that
setting, not automatically a guarantee for another.

For concurrency or ordering, describe the participants, contested resource and schedule or
interleaving exercised. A single successful run may show one permitted execution, but rarely rules
out a race; use a controlled interleaving or suitable repeated observations when the claim and risk
warrant them, and report which cases remain unobserved. An interrupted or missing observation, or
zero workload, does not establish a rate, timing bound or successful concurrent behavior. Zero
failures across a measured nonzero workload can support an empirical rate for that observation, with
its sample size and uncertainty; it does not prove failures are impossible.

When a coordinator takes on potentially blocking work, hold that work at a controlled point.
Exercise cancellation, deadlines or other independent actions that must remain available. Check
which requests complete before releasing the hold and whether a late result can still affect a
cancelled or superseded request.

## Assess and report observations

Identify the candidate, configuration, method and observed outcome sufficiently to judge coverage
and applicability. Distinguish an observed product failure from interrupted or unavailable test
infrastructure; report an unresolved gap when the intended observation did not occur. Do not turn a
missing observation into a pass. Judge the observations against the requirements for the assigned
scope.

For a command discrepancy, preserve the exact shell and invocation, including argument boundaries.
In zsh, expanding a single scalar containing a command and options passes one argument; it can
produce a usage error before the intended command runs. Reproduce with separate literal arguments,
or use a quoted argument array for repeated checks, and compare the result with command help before
attributing a failure to the tool. When checking an OKF concept ID, test the leading-slash form
directly with `okf show`. Retain the smallest reproducible command and environment, and report a
remaining discrepancy as unresolved when the literal result does not establish its cause.

For example, in zsh, with `bundle` set to a bundle directory and `concept` to a known ID:

```zsh
okf show "$concept" "$bundle"
args=(show "$concept" "$bundle")
okf "${args[@]}"
```

## Check OKF bundles

For an affected tooling bundle, validate its manifest and declared resources, validate concepts with
its bundle profile, and inspect advisory lint findings:

```sh
okf --bundle-id BUNDLE bundle validate
okf --bundle-id BUNDLE validate --profile bundle
okf --bundle-id BUNDLE lint
```

Replace `BUNDLE` with the registered identity. For a review, use the following command to
distinguish findings inherited from an exact local Git revision:

```sh
okf --bundle-id BUNDLE lint --baseline-ref REVISION
```

Inspect the complete result and report unavailable baseline data rather than assuming
findings are new or inherited. If the native cache is inaccessible, use a fresh writable canonical
absolute cache path via `OKF_CACHE_DIR`. On macOS, `mktemp -d /private/tmp/okf-cache.XXXXXXXX`
provides one; `/tmp` is a symlink and an alias can distort baseline comparisons.

## Recover an interrupted runner

Before rerunning an external runner, inspect its actual state, retained partial observations and
known effects. Distinguish a still-running job from a terminal or uncertain run; preserve completed
observations and reconcile partial effects before deciding which checks or effects must run again.
Recover any pending native transaction first where applicable; transaction recovery alone does not
establish the runner's disposition or authorize replay. Report remaining uncertainty.
