---
type: TechnicalDesign
title: Centimane command-line interface
description: Rust executable, public command surface, request and report implementation.
refinement: Sketched
realizes:
- /architecture/assets/composition
- /architecture/coordination/workflow
status: draft
---
# Centimane command-line interface

The Centimane executable is `centimane`, built from the Rust crate under `cli/`. It ships the `guidance`
and `plan` command families. Planning operations cover guarded record creation, dependency changes,
assignment reads, dispatch preparation, confirmed starts, checked completion, structure and
retirement checks. Their contracts define the invocations, results and failure guarantees.
[WorkItem context contract](../../architecture/knowledge-model/work-item-context.md)

Maintainers compose native host files with `python3 scripts/package-harness.py`. See the
[local marketplace build](local-marketplace-build.md) for the maintainer workflow.

## Command syntax

```text
centimane [<global options>] <command> [<subcommand>] [<arguments>]
```

- Command and subcommand names use lowercase words separated by hyphens. Use a subcommand only
  when the command owns a family of related operations.
- Place global options before the command. Place operation options and any positional operands
  after the command and its subcommand, if present. Each operation defines the order of its
  positional operands.
- Name options with explicit long spellings such as `--output`. Give a valued option its value
  as the next argument. Repeat an option only where the command specifies repetition. Unknown
  commands, options, unexpected operands, and missing values are usage errors.

## Command inventory

Release publication and combined consumer acceptance are separate checkpoints.
[Distribution paths](harness-distribution.md#distribution-paths)

| Command or option | Subcommand | Status | Purpose |
| --- | --- | --- | --- |
| `centimane --help` | | Shipped | Show existing commands and global flags. |
| `centimane --version` | | Shipped | Print the executable name and release version. |
| `centimane guidance` | `check` | Implemented | Validate enrolled target guidance and return matching rule metadata for the selected workflow decisions. [Checker contract](project-guidance-cli.md#invoke-the-structural-checker) |
| `centimane guidance` | `list` | Implemented | Browse shared and project consultations and enrolled rule candidates without a decision key. [Discovery design](project-guidance-cli.md#browse-consultations-and-candidates) |
| `centimane plan` | `depend` | Implemented | Inspect or change recorded prerequisites. [Depend](../planning/authoring-commands.md#depend) |
| `centimane plan` | `add` | Implemented | Preview or create a WorkItem or Increment with its ID reservation in the selected plan. [Add](../planning/authoring-commands.md#add) |
| `centimane plan` | `available` | Implemented | Explain recorded prerequisites and remaining evidence for readiness. [Availability](../planning/availability.md#assess-available-work) |
| `centimane plan` | `context` | Implemented | Return the WorkItem brief and selected passages for one assignment. [WorkItem context](../planning/work-item-context.md) |
| `centimane plan` | `parallel` | Implemented | Find groups that could run together within the supplied capacity and evidence. [Parallel work](../planning/parallel-assessment.md#list-parallel-work) |
| `centimane plan` | `check` | Implemented | Find structural conflicts in a candidate plan. [Plan checks](../planning/structure.md#check-plan-structure) |
| `centimane plan` | `scope` | Implemented | Trace declared relationships between Planning and Product. [Attributed scope](../planning/reads.md#trace-the-intermediate-relationships) |
| `centimane plan` | `prepare-dispatch` | Implemented | Check an assignment and prepare its handoff for the Orchestrator. [Prepare dispatch](../planning/dispatch-commands.md#prepare-dispatch) |
| `centimane plan` | `start` | Implemented | Record confirmed starts and applicable ancestor state changes in one guarded write. [Start](../planning/dispatch-commands.md#start) |
| `centimane plan` | `complete` | Implemented | Record an authorized WorkItem or Increment completion with evidence. [Complete](../planning/dispatch-commands.md#complete) |
| `centimane plan` | `retirement-preflight` | Implemented | Check Planning references and recoverable Git evidence before deciding removal. [Retirement evidence](../knowledge/git-history.md#check-retirement-evidence) |
| `centimane <family> --help` or `centimane <family> <subcommand> --help` | | Implemented | Show the available subcommands or the selected subcommand's options. |

Standalone help and version read no project configuration, invoke no OKF command, and make no file
changes. A bare `centimane` reports the missing command on standard error and exits `2`.
`centimane render` reports an unknown command or global option and exits `2`.

Consumer bundle setup, review evidence comparison and source impact tracing use the direct
workflows linked here. Consider additional automation when repeated work demonstrates a specific
need.
[Consumer bundle setup](../knowledge/bundle-setup.md) ·
[Review evidence](assessment-workflows.md#compare-evidence) ·
[Source impact](assets-and-hosts.md#trace-source-impact)

### Planning command invocations

Use operation flags to specify common inputs and a complete JSON request for compound inputs.
These forms serve the Planning operations. The wire
`operation` identifies the computation independently of the public command spelling.
Planning mutations and dispatch preparation define their input flags and outcome semantics in the
[Planning command design](../planning/commands.md).
[JSON exchange and output formats](../../architecture/coordination/cli-assessments.md#planning-command-interface)

```text
centimane <family> <subcommand> <operation-options> [--json]
centimane <family> <subcommand> --request <file|-> [--json]
```

| Command | Wire operation | Flags and normalization |
| --- | --- | --- |
| `plan add` | `add` | Supply the kind, title, slug, body and applicable ownership, scope and ID fields. [Add invocation](../planning/authoring-commands.md#add) |
| `plan available` | `available-work` | `--bundle-id <bundle> [--increment <record>] [--compact]` or `--bundle-id <bundle> --record <work-item>`. Use `input.increment` or `input.record` for the qualified selector and `input.compact: true` for a disposition summary. The JSON request can also supply `input.prerequisite_dispositions`. |
| `plan context` | `context` | `--bundle-id <bundle> --record <work-item>`. Put the qualified WorkItem selector in `input.record`. Resolve declared readings through the consumer catalog and existing access. |
| `plan parallel` | `parallel-work` | `--bundle-id <bundle> --builders <positive-int> [--increment <record>] [--alternatives <nonnegative-int>] [--repository <path>] [--execution-file <file>]`. Set builder capacity, the optional Increment selector and the alternative limit, which defaults to one. The UTF-8 JSON file supplies the same `input.execution` as in `plan prepare-dispatch`. |
| `plan check` | `plan-structure` | `--bundle-id <bundle> [--increment <record>] [--repository <path>]`. Select the Planning population or the Increment's relevant closure. Supply overlap pairs and classifications using JSON. |
| `plan prepare-dispatch` | `prepare-dispatch` | `--bundle-id <bundle> --record <work-item> [--record <work-item>]… [--execution-file <file>]`. Put the selected WorkItems in `input.records` and the file's UTF-8 JSON object in `input.execution`. Compound requests can also supply prerequisite dispositions, repository scope and resource kinds. |
| `plan start` | `start` | Supply one observation by flags or several with `--starts-file`. Pass the checked preparation base with `--expect` on apply. [Start invocation](../planning/dispatch-commands.md#start) |
| `plan depend` | `depend` | `--bundle-id <bundle> --record <record> [--add <record>]… [--remove <record>]… [--expect <base>] [--dry-run]`. Put the qualified selectors in `input.record`, `input.add` and `input.remove`. Without additions or removals, inspect the record read-only. Pass the checked preview base on apply. [Depend invocation](../planning/authoring-commands.md#depend) |
| `plan complete` | `complete` | Supply one record, the checked outcome and evidence locators. Pass the checked preview base on apply. Use the full request for direct member dispositions. [Complete invocation](../planning/dispatch-commands.md#complete) |
| `plan scope` | `attributed-scope` | `--bundle-id <bundle> --root <record> --direction <direction>`. For `work-item-to-product`, select a WorkItem in Planning. For `design-to-planning`, give the design's exact `okf://<bundle>/<concept>` reference and trace attribution within the selected plan. |
| `plan retirement-preflight` | `retirement-preflight` | `--bundle-id <bundle> --record <record> --repository <directory> --final-file <path> [--revision <commit> --baseline-path <path>]`. Use an exact path for records with no Planning ID. Supply both baseline flags or omit both. Reference findings cover the selected plan. |

An Increment or WorkItem selector such as `--increment EXPORT` uses the stable Planning ID. For an
exact concept path, use a bundle-local path beginning with `/`. Flags normalize bare Planning IDs to
`{ "bundle": "…", "planning_id": "…" }` and exact paths to `{ "bundle": "…", "id": "/…" }`.
Use registered bundle IDs and resolve the consumer catalog from the invocation directory. Every
value option also accepts `--option=value`; use that form for a value beginning with `--`, such as
`--bundle-id=<bundle>`. Paths selecting files or directories follow the operation's scope rules. For each repeatable option,
supply distinct values. Preserve their order only where the underlying request represents ordered
data. Flag forms omit optional request fields without corresponding input.
[Planning selectors](../../architecture/coordination/cli-assessments.md#planning-record-selectors)

For `centimane plan`, `--bundle-id` selects the canonical Planning bundle for the request.
Projects with multiple registered Planning bundles identify the one intended for this operation.
For example,
`centimane plan context --bundle-id invoice.planning --record EXPORT-2` starts from a WorkItem
in that Planning bundle and can deliver passages from a separate Product bundle.
[WorkItem context design](../planning/work-item-context.md)

For Check and Parallel, `--repository <path>` maps to one `repository` entry in the request
`scope`. Resolve a relative path from the invocation directory. Parallel defaults to the Git root
that owns the selected Planning bundle when available. Check has an unspecified comparison root
when omitted. Both reports provide `result.comparison_repository` as a path string or `null`.

### Equivalent inputs and reports

In an invoicing project, the Planner can request plan structure and recorded prerequisites for the
export Increment without choosing an agent host. When naming and serialization are ready, each
worker can trace its assigned WorkItem to the invoicing Product definitions. During the handoff, a
reviewer compares recorded CSV test evidence directly with the intended Git candidate. These
activities use the project's selected bundles, declared links, and evidence.

For this conformance fixture, the only Planned item in `/increments/export` is `EXPORT-2`.
Its prerequisite points to a `Done` WorkItem in a different Increment that delivered a
replacement naming contract. Both records are readable.
These two command forms select the same scope and computation. The JSON document can also be
saved to a file and passed with `--request request.json`.

```sh
centimane plan available --bundle-id invoice.planning --increment EXPORT --json
centimane plan available --request - --json <<'JSON'
{
  "operation": "available-work",
  "scope": [{ "bundle": "invoice.planning" }],
  "input": { "increment": { "bundle": "invoice.planning", "planning_id": "EXPORT" } }
}
JSON
```

Both invocations must exit `0` and return the same `available-work` result. Check the
reported bundle scope, resolved Increment, Planned WorkItem, and prerequisite disposition.
The finding identifies the WorkItem whose recorded Done state meets the prerequisite, and the
dependency chain preserves the qualified identities. In text mode the finding and its reason
appear in the readable report along with the scope. Compare decoded JSON fields rather than
object-member order or whitespace.

Against a fixed fixture, compare decoded output from flag, request file, and request stdin forms
with `--json`, including the scope and every finding. Repeat the JSON request with
`"prerequisite_dispositions": []` in `input` and expect the same result. Repeat each form without
`--json`. Move the Increment and its children, keep their Planning IDs, and reconcile their
references. The same stable selector must name the current path and preserve the prerequisite
finding. An exact path to the new record selects it with the same findings. An exact path to
the old record yields `not-found` after a complete examination. Confirm
the terminal output identifies the same subjects, dispositions, reasons and limits, regardless of
whether stdout is a terminal. A fixture with a satisfied replacement, an unmet prerequisite and
an unreadable source must preserve those findings and exit `0` in both formats. Reject a mixed
flag and JSON request or a mismatched operation at exit `2` with no result on stdout. Simulate a
fatal execution or stdout error and check exit `1`. Use the same result value for the two serializers so neither repeats
the assessment or infers a different disposition.

### Planning request and report implementation

One exchange module owns Planning request normalization, JSON validation, and report delivery.
An operation owns its input fields and findings. Keep the format and exit conventions in the
[CLI assessments contract](../../architecture/coordination/cli-assessments.md#planning-command-interface).
The implementation is in `cli/src/plan_exchange.rs` and its submodules.

The `args` slice starts after `plan context`. The parse result returns the normalized JSON
request and the output mode: `Json`, bounded `Text` or `FullText` for `--full`. Context and
Prepare Dispatch accept `--full` with either input form and reject it with `--json` as a usage
error. The text closure passes the matching `TextPresentation` to the operation's formatter.
Resolve request file paths from `cwd` and use `stdin`
only for `--request -`. Decode requests against their documented fields before converting to the
normalized value. Reject duplicate object members during decoding, before a map can collapse them.
Check the selector's bundle matches the sole scope bundle and require exactly one selector form.
Use this same normalizer for file and stdin JSON. The flags produce the same request
object. The output helper receives the computed result, writes one JSON object followed by a
newline when selected, and calls the operation's formatter for text. An error reading the explicit
request is a usage failure. An error executing or delivering the report is an execution failure.

The module has its own unit tests in `cli/src/plan_exchange/tests.rs`. Compare the three request
forms for the invoice context fixture and reject a request with two identical `record` members.
A parser that silently retains the last member fails. Exercise a failing `Write` implementation.
The public binary applies the exit mapping and writes diagnostics to standard error using the
existing `report` and stdout conventions in `cli/src/main.rs`.

Standalone family and operation help dispatch before any request reads. Context and Prepare
Dispatch expose `--full` for every resolved passage in text. The operation tests in
`cli/tests/plan_context.rs` exercise the public context path. Family help lists the supported
commands and their operation help. Each future subcommand needs its own adoption check before
appearing in the interface.
[Context composition](../planning/work-item-context.md#rust-composition-for-context)

## Output and failures

Help and version write text to standard output and exit `0` when delivery succeeds. Standard output
delivery errors exit `1` and report the cause on standard error. Each operation's contract
defines its result and exit behavior.

## Rust implementation boundary

Pass catalog, bundle, and operation arguments to native OKF as separate subprocess arguments.
Consume its structured responses and verify command completion before relying on their contents.

| Rust module | Responsibility |
| --- | --- |
| `cli/src/main.rs` | Dispatch commands and help, and deliver CLI results and diagnostics. |
| `cli/src/guidance.rs` | Dispatch guidance subcommands and run the structural checker. |
| `cli/src/guidance/list.rs` | Browse consultations and rule candidates and report bundle coverage. |
| `cli/src/plan_exchange.rs` | Normalize Planning requests and write reports. |

Use `cargo test --locked --manifest-path cli/Cargo.toml --test cli` to check the public
help, version and usage paths. The maintainer packager has its own
[composition and validation checks](local-marketplace-build.md#composition-and-validation).

## Acceptance scenarios

- From a directory without project configuration or native OKF on `PATH`, display global
  help, family help, operation help and version successfully without creating files.
- Invoke bare `centimane`, request `centimane render --help`, omit the Planning subcommand or omit
  a required operation option. Observe exit `2`, a diagnostic and empty standard output.
- On adopting a subcommand, check that global and family help list only shipped commands and
  adopted subcommands. A proposed subcommand awaiting adoption yields the unknown-command
  or unknown-subcommand diagnostic.
