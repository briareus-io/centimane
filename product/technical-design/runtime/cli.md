---
type: TechnicalDesign
title: Centimane command-line interface
description: Rust executable, shipped command surface, and proposed command families.
refinement: Sketched
realizes:
- /architecture/assets/composition
- /architecture/coordination/workflow
status: draft
---
# Centimane command-line interface

The Centimane executable is `centimane`, built from the Rust crate under `cli/`. It ships the `guidance`
and `plan` command families. Planning operations cover guarded record creation, assignment
reads, dispatch preparation, confirmed starts and checked completion. Their contracts define
the invocations, results and failure guarantees.
[WorkItem context contract](../../architecture/knowledge-model/work-item-context.md)

Maintainers compose native host files with `python3 scripts/package-harness.py`. See the
[local marketplace build](local-marketplace-build.md) for the maintainer workflow and the
[historical render contract](../../architecture/assets/render-command.md) for the retired CLI.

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

Each candidate compares the same outcome with existing tools before adoption. The proposed
inspection commands concern the Centimane installation. Planning operations use a consuming
project's registered Planning bundle.

| Command or option | Subcommand | Status | Purpose |
| --- | --- | --- | --- |
| `centimane --help` | | Shipped | Show existing commands and global flags. |
| `centimane --version` | | Shipped | Print the executable name and release version. |
| `centimane guidance` | `check` | Implemented | Validate enrolled target guidance and return matching rule metadata for the selected workflow decisions. [Checker contract](project-guidance.md#invoke-the-structural-checker) |
| `centimane guidance` | `list` | Implemented | Browse shared and project consultations and enrolled rule candidates without a decision key. [Discovery design](project-guidance.md#browse-consultations-and-candidates) |
| `centimane plan` | `add` | Adopted | Preview or create a WorkItem or Increment with its ID reservation in the selected plan. [Add](../knowledge/planning-commands.md#add) |
| `centimane plan` | `available` | Adopted | Explain recorded prerequisites and remaining evidence for readiness. [Availability](../knowledge/planning-workflow.md#assess-available-work) |
| `centimane plan` | `context` | Adopted standalone | Return the WorkItem brief and selected passages for one assignment. [WorkItem context](../knowledge/work-item-context.md) |
| `centimane plan` | `parallel` | Adopted | Find groups that could run together within the supplied capacity and evidence. [Parallel work](../knowledge/planning-workflow.md#list-parallel-work) |
| `centimane plan` | `check` | Adopted | Find structural conflicts in a candidate plan. [Plan checks](../knowledge/planning-workflow.md#check-plan-structure) |
| `centimane plan` | `scope` | Adopted | Trace declared relationships between Planning and Product. [Attributed scope](../knowledge/planning-workflow.md#trace-the-intermediate-relationships) |
| `centimane plan` | `prepare-dispatch` | Adopted | Check an assignment and prepare its handoff for the Orchestrator. [Prepare dispatch](../knowledge/planning-commands.md#prepare-dispatch) |
| `centimane plan` | `start` | Adopted | Record confirmed starts and applicable ancestor state changes in one guarded write. [Start](../knowledge/planning-commands.md#start) |
| `centimane plan` | `complete` | Adopted | Record an authorized WorkItem or Increment completion with evidence. [Complete](../knowledge/planning-commands.md#complete) |
| `centimane plan` | `retirement-preflight` | Adopted | Check Planning references and recoverable Git evidence before deciding removal. [Retirement evidence](../knowledge/git-history.md#check-retirement-evidence) |
| `centimane inspect` | `host-output-comparison` | Optional diagnostic candidate | Compare rendered files with explicit checkout destinations and a baseline. [Output comparison](selected-host-output-updates.md#proposed-read-only-comparison) |
| `centimane inspect` | `host-bindings` | Optional diagnostic candidate | Inspect configured Centimane agent bindings and compare them with supplied host observations. [Bindings](renderer-configuration.md#inspect-effective-bindings) |
| `centimane <family> --help` or `centimane <family> <subcommand> --help` | | On adoption | Show the adopted subcommands or the selected subcommand's options. |

Standalone help and version read no project configuration, invoke no OKF command, and make no file
changes. A bare `centimane` reports the missing command on standard error and exits `2`.
`centimane render` reports an unknown command or global option and exits `2`.

Consumer bundle setup, review evidence comparison and source impact tracing use the direct
workflows linked here. Standalone automation is deferred until repeated work demonstrates a
need for the corresponding command.
[Consumer bundle setup](../knowledge/bundle-setup.md) ·
[Review evidence](assessment-workflows.md#compare-evidence) ·
[Source impact](assets-and-hosts.md#trace-source-impact)

### Proposed command invocations

Use operation flags to specify common inputs and a complete JSON request for compound inputs.
These forms serve the adopted Planning operations and remaining command designs. The wire
`operation` identifies the computation independently of the public command spelling.
Planning mutations and dispatch preparation define their input flags and outcome semantics in the
[Planning command design](../knowledge/planning-commands.md).
[JSON exchange and output formats](../../architecture/coordination/cli-assessments.md#proposed-command-interface)

```text
centimane <family> <subcommand> <operation-options> [--json]
centimane <family> <subcommand> --request <file|-> [--json]
```

| Command | Wire operation | Flags and normalization |
| --- | --- | --- |
| `plan available` | `available-work` | `--bundle-id <bundle> [--increment <record>] [--compact]` or `--bundle-id <bundle> --record <work-item>`. Use `input.increment` or `input.record` for the qualified selector and `input.compact: true` for a disposition summary. The JSON request can also supply `input.prerequisite_dispositions`. |
| `plan context` | `context` | `--bundle-id <bundle> --record <work-item>`. Put the qualified WorkItem selector in `input.record`. Resolve declared readings through the consumer catalog and existing access. |
| `plan parallel` | `parallel-work` | `--bundle-id <bundle> --builders <positive-int> [--increment <record>] [--alternatives <nonnegative-int>] [--repository <path>] [--execution-file <file>]`. Set builder capacity, the optional Increment selector and the alternative limit, which defaults to one. The UTF-8 JSON file supplies the same `input.execution` as in `plan prepare-dispatch`. |
| `plan check` | `plan-structure` | `--bundle-id <bundle> [--increment <record>] [--repository <path>]`. Select the Planning population or the Increment's relevant closure. Supply overlap pairs and classifications using JSON. |
| `plan prepare-dispatch` | `prepare-dispatch` | `--bundle-id <bundle> --record <work-item> [--record <work-item>]… [--execution-file <file>]`. Put the selected WorkItems in `input.records` and the file's UTF-8 JSON object in `input.execution`. Compound requests can also supply prerequisite dispositions, repository scope and resource kinds. |
| `plan start` | `start` | Supply one observation by flags or several with `--starts-file`. Pass the checked preparation base with `--expect` on apply. [Start invocation](../knowledge/planning-commands.md#start) |
| `plan depend` | `depend` | `--bundle-id <bundle> --record <record> [--add <record>]… [--remove <record>]… [--expect <base>] [--dry-run]`. Put the qualified selectors in `input.record`, `input.add` and `input.remove`. Without additions or removals, inspect the record read-only. Pass the checked preview base on apply. [Depend invocation](../knowledge/planning-commands.md#depend) |
| `plan complete` | `complete` | Supply one record, the checked outcome and evidence locators. Pass the checked preview base on apply. Use the full request for direct member dispositions. [Complete invocation](../knowledge/planning-commands.md#complete) |
| `plan scope` | `attributed-scope` | `--bundle-id <bundle> --root <record> --direction <direction>`. For `work-item-to-product`, select a WorkItem in Planning. For `design-to-planning`, give the design's exact `okf://<bundle>/<concept>` reference and trace attribution within the selected plan. |
| `plan retirement-preflight` | `retirement-preflight` | `--bundle-id <bundle> --record <record> --repository <directory> --final-file <path> [--revision <commit> --baseline-path <path>]`. Use an exact path for records with no Planning ID. Supply both baseline flags or omit both. Reference findings cover the selected plan. |
| `inspect host-output-comparison` | `selected-output-comparison` | `--repository <directory> --candidate <directory> [--baseline-revision <commit> \| --baseline-candidate <directory>] --path <path> [--path <path>]...`. Compare explicit rendered paths. The candidate render selects hosts, and the comparison consumes paths. |
| `inspect host-bindings` | `effective-host-bindings` | `--config <file> [--host <host>] [--agent-id <id>]`. Omit `--host` to list every configured host. Use the JSON request for host-identified observations and assignment overrides. |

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
[WorkItem context design](../knowledge/work-item-context.md)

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

Each invocation exits `0` with an empty standard error stream and the following result on standard
output. JSON whitespace and object field order can differ.

```json
{
  "operation": "available-work",
  "scope": {
    "complete": true,
    "examined": [
      {
        "bundle": "invoice.planning",
        "working_tree": true
      }
    ],
    "requested": [
      {
        "bundle": "invoice.planning"
      }
    ],
    "unavailable": []
  },
  "result": {
    "selection": {
      "planning_id": "EXPORT",
      "record": {
        "bundle": "invoice.planning",
        "id": "/increments/export"
      },
      "selector": {
        "bundle": "invoice.planning",
        "planning_id": "EXPORT"
      },
      "status": "resolved"
    },
    "work_items": [
      {
        "findings": [
          {
            "chain": [
              {
                "from": {
                  "bundle": "invoice.planning",
                  "id": "/increments/export/tasks/EXPORT-2-naming"
                },
                "kind": "depends-on",
                "to": {
                  "bundle": "invoice.planning",
                  "id": "/increments/contracts/tasks/CONTRACTS-2-replacement"
                }
              }
            ],
            "disposition": "met",
            "reason": "CONTRACTS-2 is Done.",
            "recorded_state": "Done"
          }
        ],
        "planning_id": "EXPORT-2",
        "prerequisites": "met",
        "read": [],
        "reason": "All recorded prerequisites are met.",
        "work_item": {
          "bundle": "invoice.planning",
          "id": "/increments/export/tasks/EXPORT-2-naming"
        }
      }
    ]
  }
}
```

Omitting `--json` gives the same finding in text and also exits `0`. For example, the terminal
report can read as follows.

```text
Available work (recorded prerequisites)
Planning scope complete for invoice.planning
  Examined invoice.planning (working tree)
Increment EXPORT  invoice.planning:/increments/export
EXPORT-2  met  All recorded prerequisites are met.
  invoice.planning:/increments/export/tasks/EXPORT-2-naming
  met (recorded Done) · CONTRACTS-2 is Done.
    invoice.planning:/increments/export/tasks/EXPORT-2-naming depends-on invoice.planning:/increments/contracts/tasks/CONTRACTS-2-replacement
```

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

### Assessment prototypes

Start the computation prototype as a Rust example target local to the crate, with the request
file as its only argument and JSON as its result. The example target is `cli/examples/assess.rs`.
Run it from the repository root. Evaluate the public flag and terminal paths for operations
selected for adoption.

```sh
cargo run --locked --manifest-path cli/Cargo.toml --example assess -- "$request"
```

The comparison runner builds the target once before timing cases. A single entry decodes the
request, dispatches by `operation`, and writes the JSON response to standard output. It reports
an invalid request on standard error with exit `2` and an execution failure that prevents a
response with exit `1`. A response with conflicts, known unknowns, or incomplete coverage exits
`0`. Retain the scope and available findings when a source read fails but the report can explain
the resulting evidence limits. The example target runs independently of public command dispatch.
[Prototype exchange](../../architecture/coordination/cli-assessments.md#prototype-exchange)

Use separate functions for input acquisition and assessment so a fixture can exercise the
decision without running every input tool. The dispatcher and shared exchange have one
implementation owner. Register one operation only after its operation-specific fixture can
exercise the same entry. Share the Planning reader and identity types among availability,
parallel work, structure and attribution.
Expose the smallest crate interfaces the prototype needs. Register shared modules in
`cli/src/lib.rs` and keep `cli/src/main.rs` as the public command entry.

| Start here | Inputs consumed and boundary supplied |
| --- | --- |
| [Planning graph](../knowledge/planning-workflow.md#planning-graph-for-assessments) | OKF reads produce typed records, relationships and coverage for the Planning operations. |
| [Bindings](renderer-configuration.md#inspect-effective-bindings) | The earlier proposal assumed the former renderer's binding inputs. The caller supplies host observations. |
| [Selected output comparison](selected-host-output-updates.md#proposed-read-only-comparison) and [retirement evidence](../knowledge/git-history.md#check-retirement-evidence) | Git and contained file reads supply observed baseline bytes and modes. Each operation owns its report and preserves unavailable inputs. |

Use known input records and expected findings for function tests, then send the same cases through
the example entry to check decoding, output and failure status. Compare the full workflow, including
request preparation and follow-up judgment, before deciding which operation warrants a public
command. If adopted, exercise the public entry through the affected skill and primary walkthrough.
The adoption check uses the Centimane command for the operation's own result, with any remaining
direct reads and supported fallback called out in that workflow.
[Adoption criteria](../../architecture/coordination/cli-assessments.md#criteria-for-adopting-an-operation)

### Planning request and report implementation

One exchange module owns Planning request normalization, JSON validation, and report delivery.
An operation owns its input fields and findings. Keep the format and exit conventions in the
[CLI assessments contract](../../architecture/coordination/cli-assessments.md#proposed-command-interface).
The first candidate can add `cli/src/plan_exchange.rs` with these seams.

```rust
fn parse_context(args: &[OsString], stdin: &mut dyn Read, cwd: &Path)
    -> anyhow::Result<(Value, OutputMode)>;
fn parse_context_request(bytes: &[u8]) -> anyhow::Result<Value>;
fn write_report(
    report: &Value,
    json: bool,
    text: impl FnOnce(&Value) -> anyhow::Result<String>,
    output: &mut dyn Write,
) -> anyhow::Result<()>;
```

The `args` slice starts after `plan context`. The parse result returns the normalized JSON
request and the output mode: `Json`, bounded `Text` or `FullText` for `--full`. Context and
Prepare Dispatch accept `--full` with either input form and reject it with `--json` as a usage
error. The text closure passes the matching `TextPresentation` to the operation's formatter.
Resolve request file paths from `cwd` and use `stdin`
only for `--request -`. Decode requests against their documented fields before converting to the
normalized value. Reject duplicate object members during decoding, before a map can collapse them.
Check the selector's bundle matches the sole scope bundle and require exactly one selector form.
Use this same normalizer for file, stdin and prototype JSON. The flags produce the same request
object. The output helper receives the computed result, writes one JSON object followed by a
newline when selected, and calls the operation's formatter for text. An error reading the explicit
request is a usage failure. An error executing or delivering the report is an execution failure.

The module has its own unit tests in `cli/src/plan_exchange/tests.rs`. Compare the three request
forms for the invoice context fixture and reject a request with two identical `record` members.
A parser that silently retains the last member fails. Exercise a failing `Write` implementation.
The public binary applies the exit mapping and writes diagnostics to standard error using the
existing `report` and stdout conventions in `cli/src/main.rs`.

The public context command and the prototype use the same native acquisition, compilation and
report exchange. Standalone `plan --help` and `plan context --help` follow the existing help
dispatch path before any request reads. Operation help for Context and Prepare Dispatch lists
`--full` as showing every resolved passage in the text report. Check the no-configuration help
path in
`cli/tests/cli.rs` and the command in the consumer fixture in `cli/tests/plan_context.rs`. The
standalone handoff decision covers context in public help. The adopted `plan add`,
`plan available`, `plan check`, `plan depend`, `plan parallel`, `plan prepare-dispatch`,
`plan start`, `plan complete`, `plan scope` and `plan retirement-preflight` appear in family help
and offer their own help.
Each future subcommand needs its own adoption check before appearing there.
[Context composition](../knowledge/work-item-context.md#rust-composition-for-context)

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
