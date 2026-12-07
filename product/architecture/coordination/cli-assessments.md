---
type: Contract
title: CLI assessments
description: >-
  Inputs, coverage, evidence comparisons and adoption criteria for read-only Centimane
  CLI assessments.
refinement: Sketched
depends_on:
- /architecture/coordination/workflow
- /architecture/coordination/evidence
status: draft
---
# CLI assessments

A Centimane assessment takes a caller-selected scope and returns what can be determined from the
examined inputs. Product delivery uses the consuming project's registered bundles and evidence.
Separate optional inspection operations serve Centimane maintainers and troubleshoot installations.
The caller selects the relevant source, baseline, configuration, or evidence
and remains responsible for decisions that depend on context and authority.
[Centimane functions and base tooling](workflow.md#centimane-functions-and-base-tooling) ·
[Role and decision authority](role-authority.md#decisions)

## Request and result

A request identifies the operation and the inputs needed for its claimed scope. Use registered
bundle and concept identities for knowledge, and identify the repository, configuration, host,
revision, or artifact where the operation depends on it. Compound requests and results use JSON.
Each result identifies the scope requested and examined, the versions or working state actually
read, and the records or observations supporting each finding. Preserve distinct paths or sources
when their attribution changes what the caller can conclude. Consumers identify findings by the
record, path, or observation and its reported issue.

Accept explicit empty sets for scope and evidence only where the operation defines their meaning.
Report an absent, unreadable, stale or unexamined prerequisite when it limits the answer. An empty
result establishes absence only within a completely examined scope. If repeated reads can refer to
different versions and coherence cannot be established, report the affected scope as incomplete. A
known finding can coexist with incomplete coverage. A malformed input or failure to produce an
assessment yields a diagnostic. A completed assessment can report conflicts, gaps and unknowns.

An assessment is safe to repeat on the same inputs. It leaves authored Product, Planning,
candidate and checkout files and the Git index intact. Native OKF may initialize its own
coordination metadata while checking a read baseline. Keep it outside authored changes and
preserve outstanding native operations. An assessment never launches agents or calls a model.
Temporary comparison artifacts follow the operation's documented scratch boundary. Use native
OKF for knowledge resolution and coverage and Git for exact version retrieval where applicable.
[Scoped writes and observed host activation](../invariants/bounded-command-effects.md) ·
[Git-backed knowledge recovery](../../technical-design/knowledge/git-history.md)

### Prototype exchange

The prototype and proposed commands use the same request and result.

Use one JSON request object with `operation`, `scope`, and `input`. The request scope is
an array of the sources selected for the operation. The response echoes `operation` and
contains `scope.requested`, `scope.examined`, `scope.unavailable`, and the Boolean
`scope.complete`, plus the operation's result under `result`. The first three scope fields
are arrays. Entries identify the selected bundle and observed revision or working tree,
configuration and host, repository and file root, or evidence source as applicable. Include a
reason with each unavailable entry. An examined source can still provide insufficient evidence for
an individual finding. An incomplete result can carry established findings. A caller uses a complete empty result only
for the requested scope. Within the result, omit a value that was unavailable and give the reason
on the affected finding. Preserve supported explicit empty values, such as a read-only write scope.

For a bundle, the requested entry contains `bundle` and any selected `revision`. An examined
bundle entry contains its observed `revision` or Boolean `working_tree` set to true. An unavailable
entry identifies the selected source and carries `reason`.
Product delivery assessments use the selected consumer catalog and the compatible relationship and
state meanings defined for each assessment. Report unsupported meanings as unavailable wherever an
assessment would depend on them. Bundle IDs in examples are fixture selections.

Use `{ "bundle": "...", "id": "/..." }` for a concept identity. For an attributed path,
report an ordered list of edges, each with `from`, `kind`, and `to`; preserve original edge
orientation and put edges in traversal order for either direction. Compare findings by their
documented identities and reasons. Result array positions do not carry business meaning except
when the field explicitly represents an ordered path.

A successful assessment produces one response. Findings and known uncertainty are ordinary
results. The exchange is shared by the implementations and comparison fixtures.
[Prototype implementation](../../technical-design/runtime/cli.md#assessment-prototypes)

### Planning record selectors

For `centimane plan`, `--bundle-id` selects the consuming project's canonical Planning bundle
by its registered identity. The project may register several Planning bundles. Each invocation
selects exactly one, which is the only bundle entry a caller supplies in a JSON request's `scope`.
Use any non-bundle scope entries defined for the operation. The operation reads additional
knowledge through exact qualified references that it needs from the selected plan or new record
content. The reverse `plan scope` operation takes an exact qualified Product concept as its
query root and follows only attribution from the selected plan. Show examined and unavailable
sources in the report's scope. Selection and references operate within existing access and
assignment scope. Plan writes target the selected Planning bundle only.
Validate the primary bundle against the operation's supported Planning contract. Treat an
incompatible bundle as a rejected selection and report an unavailable bundle with its scope
limits. Never derive the primary bundle from a catalog default, an example name, or a secondary
reference.

Use `{ "bundle": "...", "planning_id": "EXPORT" }` to select a WorkItem or Increment by its
stable Planning ID. An explicit path selection uses `{ "bundle": "...", "id": "/..." }`; a
selector has exactly one of `planning_id` and `id`. Select Product concepts and records without
a Planning ID by their exact qualified concept path. Resolve Planning IDs within the full
Planning population of the selected snapshot before narrowing any traversal. A record's move or reparenting
does not change its Planning ID. Two or more current matches establish ambiguity, even within
partial scope. Zero matches establishes absence only with complete coverage. Partial scope with
fewer than two matches leaves selection unresolved. A unique match must still have the expected type.
The same ID in a different registered plan has no bearing on selection.

For an explicit root or Increment selector in a read-only assessment, return `result.selection` with the submitted
`selector` and a `status`. A `resolved` selection gives the current qualified `record` and its
issued `planning_id` where applicable. For `not-found`, `ambiguous`, `unresolved` or
`wrong-type`, give the `reason` and any known `matches` as qualified concept identities.
A delivered report exits `0`. For an unresolved nested selector, put the same finding on the
affected result and continue independent checks. Reject malformed selector input with exit `2`.
Results and relationship edges name the current qualified concept identity.
[Planning checks](../knowledge-model/planning-checks.md) ·
[Planning command design](../../technical-design/knowledge/planning-commands.md)

### Proposed command interface

Planning operations use `centimane plan <subcommand>`. Proposed optional Centimane diagnostics
use `centimane inspect <diagnostic>`.
The command inventory and owning designs specify each public subcommand and its wire
`operation`. Common requests use named flags. Compound requests use
`--request <file>`, with `--request -` reading one UTF-8 JSON request from standard input.
Both forms normalize to the same request. JSON selects its own scope and inputs.
The command rejects mixing `--request` with operation input flags, a mismatched wire operation in
the request, unknown options or fields, duplicate scalar options or JSON object members,
unexpected arguments, and missing required inputs. Use the invocation directory for ordinary
relative CLI and JSON input paths. A field whose contract supplies a repository or declaring
configuration context uses that context.

Use the native OKF bundle selector according to the native operation. Its `--bundle-id` can
name a registered Product, Planning, Centimane assets, or other bundle. Proposed Centimane
`inspect` operations use their own input selectors.

By default, print a readable report on standard output. Summarize the operation and coverage,
then show each finding with its subject, disposition, and reason, including why any evidence is
unavailable. An incomplete examination is visible even when the command finds no issue. With
`--json`, write one UTF-8 JSON result object followed by a newline, without status messages in
standard output. Both output modes render the same computed findings, attribution, and scope.
Only the documented JSON fields carry a machine interface commitment. Diagnostics go to standard
error.

For read-only commands, the exit status reports whether the command delivered a result.
Planning commands that change records use the same invocation and serialization conventions,
with write outcomes, refusal and recovery defined in their own contract.
[Planning command design](../../technical-design/knowledge/planning-commands.md)

| Exit | Read-only meaning |
| --- | --- |
| `0` | A report was delivered. Known blockers, conflicts, missing evidence, and incomplete scope are valid report results. |
| `1` | Execution or output failed and a complete report could not be delivered. Treat any partially written output as unusable. |
| `2` | The command line or request was rejected. Examples include an invalid JSON request, an unreadable explicit request file, or missing required fields. No report is produced. |

An adopted command family exposes standalone `--help` at the family and operation levels.
Help reports adopted operations or the selected syntax on standard output and performs no
input reads or operation. Exit `0` on successful help delivery and `1` on a delivery failure.
Before release, the owning design or Specification identifies the supported inputs and acceptance
evidence for the adopted operation.
[Operation syntax and normalization](../../technical-design/runtime/cli.md#proposed-command-invocations)

## Evidence comparison

The Orchestrator or Verifier compares selected evidence directly against the expected observation
scope. Identify the candidate by its repository, exact revision and relevant paths, or by an
explicit artifact identity. Use the same kind of identity on both sides. Each expected observation
names a check and its applicable configuration and scope. Each supplied observation identifies its
source and gives the available candidate, check, configuration, scope and actual producer and
checker identities. Use stable actor identities where a check depends on who contributed.

For each expected observation, report matching fields, exact mismatches and unavailable facts with
their sources. Compare scope using the identifiers explicitly selected for that check. One
observation can cover several explicitly named scope members. Separate observations support a
combined check only when the expectation explicitly allows that combination. Treat a missing
configuration value or unknown actor as unavailable, even if the expected setting or role name is
known. If the evidence of a claimed independent review identifies the reviewer as a producer of the
reviewed candidate, report that finding. Compare reviewer identity with producers associated with
that candidate. Distinct recorded identities establish an identity difference.
The responsible reviewer considers other limits on independence and determines applicability under
the existing evidence and assurance rules. A different candidate or configuration calls for that
applicability decision.
[Evidence for change outcomes](evidence.md) ·
[Product assurance](../knowledge-model/product-assurance.md#verification-evidence-and-validity)

## Criteria for adopting an operation

Assess the candidate against the best direct workflow on the same cases, effective inputs and
expected decisions. Compare correctness and attribution first. Count repeated queries including
underlying invocations where relevant, time, required manual comparisons and wrong or missed
dispositions. A demonstrated repeated cost can come from deterministic comparisons or
inconsistent application of a rule even when neither path calls OKF. Prefer the direct workflow
when it achieves the same result at comparable cost. For an adopted command, exercise equivalent
flag and JSON inputs with both output formats, including incomplete evidence. Verify the same
subject, disposition, evidence limits, and exit status through the public entry.
Deliver adoption by updating the affected skills and primary walkthroughs to use the command
for the operation it now owns. Direct OKF and Git steps remain part of the workflow where they
supply inputs, cover other work, or serve as an explicitly supported fallback. For a fallback,
state when it applies and what evidence it can establish. Technical designs may retain labeled
native examples as references that explain current behavior or evidence. Maintain those examples
against the current design and specify the scope of what they demonstrate. Keep prototype
comparisons separate from the primary walkthrough.
[Centimane command-line interface](../../technical-design/runtime/cli.md)

## Proposed Centimane diagnostics

Compare these operations against direct tooling for the maintenance or installation task at hand.
Adoption depends on demonstrated benefit to people doing that task. Each diagnostic remains optional
for repositories using an existing Centimane installation.

A project can use the output comparison when updating its generated Centimane files and use binding
inspection when investigating which agent definitions the host should discover. These tasks concern
the Centimane installation. The Planning workflow uses the consuming project's plan and evidence
independently of these diagnostics.
[Asset and host inspection](../assets/inspection.md) ·
[Command inventory](../../technical-design/runtime/cli.md#command-inventory)

## Direct tooling and judgment

Product layer review uses the native OKF presets. Native OKF provides digest-bound feedback export.
The feedback workflow still requires draft privacy review and approval of the exact preview.
[Product layer review](../../technical-design/knowledge/product-layer-review.md) ·
[Feedback capture and export](../../technical-design/runtime/okf-feedback-capture.md)

A semantic audit uses scoped retrieval and examines what the sources mean. An assessment can
supply explicit relationship paths or contradictions among structured facts as inputs to that
work. A future Product completion check could flag an explicitly required member with an observed
implementation state short of `Implemented` or show that a state or combined observation is
unavailable. A missing requiredness marker leaves that fact open. Evaluating configuration-dependent
applicability, combined behavior, and completion belongs to the applicable scope and evidence
decision. Evaluate further automation when a project has repeated assessments of such aggregate
scope.
[Semantic audit](../../capabilities/knowledge/semantic-audit.md) ·
[Product model](../knowledge-model/product-model.md#common-fields-and-statuses) ·
[Implementation status](../knowledge-model/product-lifecycle.md#implementation-status)
