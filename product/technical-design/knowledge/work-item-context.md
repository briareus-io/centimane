---
type: TechnicalDesign
title: Compile WorkItem context
description: Standalone assignment reads and shared context compilation for Planning.
refinement: Sketched
realizes:
- /architecture/knowledge-model/work-item-context
status: draft
---
# Compile WorkItem context

Compile the authored WorkItem brief and selected Product text once per request. Use the adopted
standalone `plan context` to read any current WorkItem regardless of state, including work paused
on a dependency. The adopted `plan prepare-dispatch` command reuses the result for each
otherwise-ready WorkItem and reports individual readiness separately from batch compatibility.
The batched reader uses external OKF to acquire eligible passages per checked source. It confirms
the exact-read capability first, then preselects the compatible per-selection `show` route for
selections whose bounds are uncertain or exceed the exact-read budgets. Both routes retain the
shared public request and report contracts.
[WorkItem context contract](../../architecture/knowledge-model/work-item-context.md) ·
[Decision context coverage](../../capabilities/knowledge/criteria/decision-context-coverage.md) ·
[Recipient use and reuse](../../capabilities/knowledge/criteria/decision-context-scope-and-reuse.md)

## Request and retrieval

Use the shared JSON exchange with wire `operation` set to `context`. The request's sole scope
entry selects one registered Planning bundle. Its only field is `bundle`. `input.record`
holds one WorkItem selector in that bundle. This operation reads the current selected sources.
Use `{ "bundle": "invoice.planning", "planning_id": "EXPORT-2" }` or the exact path selector
`{ "bundle": "invoice.planning", "id": "/increments/export/tasks/EXPORT-2-write-csv" }`.
The flags `--bundle-id` and `--record` are required once in the flag form. Use
`--bundle-id=<bundle>` for a registered ID beginning with a hyphen, for example
`--bundle-id=--invoice.planning`. The JSON request uses the exact registered ID as the
`bundle` value in both the scope and record selector. `--request` accepts a file or standard
input with `-` and replaces both input flags. Both forms accept `--json`.
[Common exchange and failures](../../architecture/coordination/cli-assessments.md#proposed-command-interface) ·
[Planning selection](planning-workflow.md#resolve-record-selectors)

Resolve the Planning selector only in the declared Planning bundle and load the authored WorkItem,
including its reading field, using the existing Planning acquisition path. Resolve each declared
reading through its exact qualified locator. Include the selected Planning bundle and each bundle
named by the readings in `scope.requested`. Record unavailable locators on their affected rows.
Use each bundle's registered selection and verify the read baseline as described below. Reuse one
observed payload for repeated identical source and heading selectors within the request. Preserve
separate output rows if the declaration lists the source twice. Catalog and native process access
determine what the command can read. The caller decides whether the declared reads and any
forwarding are within the assignment. The command request contains no recipient access policy.

Determine the selected external reader's capability before the first passage acquisition. Use
version 0.7.0 or later. Confirm the native exact-read contract, then choose the per-selection
native `show` path for oversized or uncertain selections under the bounds below. Check exact section
identity and full coverage of that section even where the `show` result reports only section
coverage for the document. Surface an absent or incompatible contract, an unreadable capability
result or a runtime failure as a finding.
[Release qualification](../runtime/harness-distribution.md#release-qualification)

For each independently verified bundle, group the distinct concept and full heading selectors
eligible for exact read.
Use one required keyed row per distinct selector with its selected body or heading and authored
purpose in an exact request version 1 document. Run native `read --from - --json` in the
consumer checkout, on its effective catalog and the verified source selector. Prefer one native
request per source within the applicable limits. Validate scoped bundle instructions for the
operation. Associate each verified native outcome with every authored declaration that selected
it, retaining authored order and purposes in Centimane output.

For `read`, validate operation stream version 2 and acquired result version 1. Require a single
expected result in the complete start and terminal framing, agreement with the actual process
exit, expected operation, and supported schema. Process exit, delivery, examination, acquisition,
required satisfaction and returned scope are separate checks. A native failure with a complete
result can retain usable rows. Match each outcome to the originating key, required row,
bundle and exact body or heading. Join it to the actual returned passage with the expected
qualified document, observed revision or working-tree binding, and complete original Markdown.
Require usable source evidence and matching passage length. Check one outcome per expected key,
reject duplicate or unknown keys, and check passage identity through supported native evidence.
Use the native selection receipt as the working-tree binding. Under that receipt, issue one
metadata-only exact read per mutable source that contributes exact passages. Compare the opaque
native selection digest it returns against every passage response, including subdivisions. This
checks source identity even when native guidance has no origin to report. Keep private root
representations outside the adapter contract. Accept an exact section's coverage when its full
selected section is present. Reject incompatible, incomplete or contradictory evidence before
consuming affected rows. Read prerequisite outcomes through the existing brief path and preserve
their evidence limits.
[Native acquisition](planning-workflow.md#planning-graph-for-assessments)

### Handle native acquisition limits

OKF 0.7.0 defaults to 8 MiB of retained passage bytes per exact request. Native source and encoded
result limits also apply. Before acquiring passages from a checked source, establish each singleton
request's eligibility from verified metadata or a conservative bound on the containing document's
bytes. Include the full document for the source limit, the possible selected text for the passage
limit, and escaping and request-derived metadata for the encoded-result limit. Bound the overhead
of the request framing, selection identity and source evidence. Obtain bounds from the selected
source within the read baseline. If a bound is unavailable or exceeds the applicable budget,
preselect the guarded per-selection `show` path. A checked source can contribute readings through
both routes. Use the original access, root and version for both. A sizing result by itself cannot
establish acquisition coverage or authorize a cross-source read. Keep previously supported inputs
usable through this preselected compatible route. A change to supported inputs requires an explicit
owner decision.

An explicit keyed resource-limit outcome can coexist with a complete passage for a peer from the
same source. When aggregate examination is partial, keep a peer only when native returns a passed
requirement, validated exact selection and usable document evidence for that peer. For mutable
sources, verify its native document consistency evidence as well as Centimane's surrounding read
baseline. Keep separately verified source batches throughout.

Partition a request only when trustworthy native evidence identifies a resource limit within the
checked group and the same source binding remains valid. A keyed aggregate limit permits retrying
the unresolved resource-limited selectors. A well-framed request-level limit attributable to that
group permits partitioning the checked request when row-level outcomes are unavailable. In either
case, use deterministic, strictly smaller partitions before the final baseline comparison. Retain an
earlier verified row without retry. Stop partitioning at one selector. A singleton limit, an
unattributed limit or an interrupted result leaves the affected selectors unresolved in the chosen
route. A changed or unverified baseline invalidates all affected source observations from both
routes, including observations from earlier partitions. A nearby or broader selection cannot satisfy
an unresolved exact heading.

Preserve existing Centimane machine codes and report more precise native detail in the reason. For
example, an exact heading positively known to be absent can return `heading-unavailable`. Use
`incomplete-content` for ambiguity or an unavailable passage budget. An unresolved required row
keeps the reading incomplete. Bounds apply to the native acquisition, independently of the
size of the context later delivered to the recipient. The
[text presentation](#present-the-text-report) separately bounds what the readable report shows.

The public CLI and example entry use the shared Planning selector reader and compiler.
Fixtures can supply the compiler with an acquired brief and native OKF outcomes. The public
entry renders the same result in text and JSON. This path needs no model or live host.
[CLI implementation](../runtime/cli.md#planning-request-and-report-implementation)

### Verify the read baseline

For a working-tree bundle, acquire the native `bundle select --json` token and bind the
acquisition reads to it with `--selection`. Bracket the reads from that bundle with successful
`changeset digest --json` results using the same selection and compare their `base_digest`
values. Start the Planning bracket before selector resolution and include all WorkItem, membership
and prerequisite reads used to build the result. In dispatch preparation the bracket includes
the Planning reads used for both the context and the readiness report. Start a bracket for each
knowledge bundle before its first required read. Verify all brackets before reporting their
contents. A verified bracket establishes unchanged observed baseline endpoints for that selected
bundle. It cannot detect changes that are reverted between checks and supplies no shared snapshot
across bundles. Use digests within the request. Planning records need no stored digest for these
reads.

A stale selection, changed digest or unreadable bracket makes affected working-tree data
unavailable. Return `incoherent-source` rows for readings that depend on that data and set scope
completeness to false. When the Planning bracket fails, withhold the brief and reading list,
mark the selector unresolved and explain that its source could not be verified. Apply the
Planning finding to items that depend on those reads in dispatch preparation. Independently
verified sources may supply passages when the WorkItem declaration itself was verified.

For a source already selected at an immutable revision, use that exact revision for all reads from
the source and check native snapshot evidence. Preserve current working-tree selection for a mutable
bundle even if it also has a Git commit. Pinning a native comparison to a commit does not verify the
contents currently selected from the working tree.

Native OKF 0.6.11 accepted one selection token for `show` and `changeset digest` in an
isolated catalog. A section read preserved the digest, a working-tree edit changed it, and
retargeting the registered bundle invalidated the selection. A native read of the original Git
revision delivered the original section after its working-tree version changed.

For an immutable source under the exact-read design, distinguish its registered source root from a
native materialized snapshot directory. Require native evidence of the requested and resolved
immutable revision and the relationship of the snapshot to the verified source. Validate unchanged
source identities and selected roots across all native subrequests. For a transient busy working
tree, report unresolved source unless the native read can be retried within the verified binding and
existing workflow. A pending transaction follows the existing native recovery procedure. Treat
public report delivery and completion of the examined scope as distinct outcomes. A digest check can
initialize a native coordination lock. Compare authored records and the Git index when checking
read-only effects and preserve native coordination metadata.

## Reconcile reading locators

Native impact and backlink queries do not discover the nested `reading[].concept` scalar as
a relationship. When reconciling a Product move, removal or heading change, run the exact locator
search in each authorized Planning bundle. For example, look up the old invoice CSV locator
after a move.

```sh
okf --bundle-id invoice.planning search \
  --facet-filter 'reading[].concept = "okf://invoice.product/contracts/csv"' \
  --view planning-review --full-scan --json
```

Check scope and search completeness. Inspect all matching reading entries in each WorkItem.
Check heading paths at the intended current concept using native `show --section`. Send the
affected WorkItem, old locator, intended locator or unresolved decision, and impact on execution
to the role that owns the Planning record. Keep the order and purpose when rebasing an
unchanged reading. Repeat the lookup for other affected locators or authorized plans as needed.
[Change reconciliation](../../architecture/coordination/knowledge-lifecycle.md#reconciling-a-change)

## Report

Use the shared `result.selection` selector result. If selection resolves, include `result.context`.
Its `brief` contains the WorkItem `body`, `specifications` (qualified Product identities),
`prerequisites` (dependency identities and observed dispositions), and `write_resources` when
assessed. `prerequisites` lists the WorkItem's own prerequisites first, then those inherited from
each owning Increment, nearest owner first, each with `inherited_from` naming the declaring
Increment. Without inherited prerequisites the list has only the own rows. Preserve an explicitly
empty write scope. The brief also retains unresolved evidence findings from the acquisition.
`reading_status` is `undeclared`, `complete` or `incomplete`. `reading` is an array in declaration
order, empty for an omitted or empty declaration. A malformed stored declaration is a finding on the
reading, distinct from a malformed request. The outer `scope.complete` describes acquisition for the
report. An undeclared list may coexist with complete acquisition, and a complete reading list may
coexist with an unresolved prerequisite.

Each reading row contains the declared `concept` locator, `purpose`, and `heading` when
present. A `delivered` row is a resolved selection whose complete text this JSON report carries.
It contains `status`, `source` with the examined qualified identity and either
`working_tree: true` or the exact `revision`, and `text`. Preserve Markdown as supplied
by native OKF, including headings and links. An `unavailable` row contains `status`, a reason
`code` and explanatory `reason`. Use codes such as `bundle-unavailable`, `concept-unavailable`,
`heading-unavailable`, `incomplete-content`, or `incoherent-source` as applicable. Preserve the
locator and available authoring fields on a `malformed-reading` row. The text report presents the same
WorkItem brief and readings, labels each passage with its locator, heading, version and purpose,
and makes unavailable entries and undeclared or incomplete reading visible. It shows a resolved
passage inline or defers it as described below. The JSON report is unchanged by the text
presentation and gains no fields.

Exit `0` when a report was delivered, including a report with a missing WorkItem or incomplete
declared reading. Exit `2` on malformed invocation or request. Exit `1` if execution or delivery
cannot produce the report. An unresolved WorkItem selector has no `context`. Dispatch exposes the
same value as `result.items[].context` for an item for which it compiled the context.
[Dispatch output](planning-commands.md#prepare-dispatch)

### Present the text report

Render the text report in this order: the report heading and scope; the WorkItem identity or the
unresolved selection; the reading summary and index; the brief, Specifications, prerequisites,
expected write resources and brief findings; the passages under `Readings`; and the end line.
Keep rows in authored order, numbered from 1 as declared, in both the index and the passages. The
Planner orders the list by what the recipient needs first, and JSON uses the same order. Sorting
by size or source kind was rejected because it would override that order and make text and JSON
rows disagree. The size limits already keep short governing passages in the text, and the index
ahead of the brief shows a recipient that reads only the start what the report holds and defers.

Measure each delivered passage by the UTF-8 bytes of its JSON `text`. The defaults are a passage
limit of 8192 bytes and a report target of 24000 characters, counted as Unicode scalar values, for
the whole default text report of each WorkItem context. The target covers every part of the report:
the scope, identity, summary, index, brief, prerequisites, expected write resources, deferred
entries, shown passages and the end line. Compute every part other than shown passages first, with
each resolved passage in its deferred form. Those parts always appear and are never cut. Visit rows
in authored order. Show a delivered passage whole when it is no larger than the passage limit and
the complete report, rendered with that passage shown, stays within the target. Otherwise defer it
with the reason `report limit`, and continue with later rows so that a later short passage can still
appear. A passage larger than the passage limit stays deferred for exceeding that limit. A row that
repeats an earlier row's examined source, version and exact heading or whole-body selection takes
the earlier row's outcome and adds no characters. If the parts other than passages alone reach or
exceed the target, show no passage. A passage over the passage limit keeps the reason `passage
limit` and every other resolved passage is deferred as `report limit`, so the measured report is the
one delivered; relabeling an oversized passage would shorten the measured report and could bring it
under the target. Still print the index and the end line, and add a summary note that the report
reaches the target before any passage and shows none. The output can then exceed the target, because
the report never truncates any part. Never cut, excerpt or summarize a passage; partial text could
omit a governing qualification while appearing delivered. Define the passage limit and the report
target as named constants in `cli/src/plan_context.rs`.

The defaults come from a consumer report whose 21 readings ranged from 588 to 123076 bytes. Its two
Method sections and three project guidance rules were each at most 7678 bytes, while fourteen of its
sixteen whole-body Product concepts exceeded 12 KB. The text report had 7129 lines and 608 KB. In
twelve observed Claude Code runs, recipients read only the first 200 to 440 lines, one 200-line cut
dropped two governing rules, and recipients fetched the Product sections they needed separately. An
earlier design limited only the passages to 24576 bytes in total. The briareus3 report then reached
about 39 KB, because the index, brief, prerequisites and deferred entries sat outside that total.
That is above the display limit of about 30,000 characters observed in Claude Code, so recipients
still received a stored file and a preview. The report target therefore counts the whole text
report. The passage limit stays in bytes because it bounds one passage, and the report target counts
characters because host output limits count characters and one footnote line can exceed 500 bytes.
Measured on the briareus3 consumer report after the change, the default text report is 22,252
characters and 245 lines, against 7129 lines and 608 KB before. Two short readings appear inline and
19 are deferred, and the brief itself is about 12.4K characters. Treat the values as defaults to
recalibrate from recipient observations. Changing them changes only the presentation. No target
option is offered. A Planner narrows a large reading with a heading selection, and `--full` serves a
recipient that needs every passage in the text.

The summary line is `Reading <status> for <WorkItem>` with the declared, resolved and unavailable
counts. `<status>` is the JSON `reading_status`. The next line gives the inline and deferred row
counts, the distinct inline passage bytes, the passage limit and the report target. When the
parts other than passages reach the target, a further line says that no passage is shown for that
reason. When a row is deferred, a further line
says that deferred text is read from its source when retrieved and that `--full` or `--json`
returns the examined text. Each index line gives the declaration number in brackets; `inline`,
`deferred` or `unavailable`; the passage bytes, `repeats [n]` or the unavailable code; and the
locator with its heading path joined by ` / ` or `whole body`.

An inline, repeated or unavailable row starts with `[n] <locator> · <heading path|whole body>`. A
passage that is delivered inline or repeated then adds `· <bundle>:<id> · <version>`, the examined
source and version, and every row continues with its purpose. An inline row then shows the passage.
A deferred row is compact. Its header is `[n] <locator> · <heading path|whole body> · <version>`;
the `<bundle>:<id>` field is dropped because the locator and the `Read:` command name the same
bundle and concept. After the purpose line, one line reads `Deferred · <bytes> bytes · <reason> ·
Read: <command>`. The reason is exactly `passage limit` or `report limit`. The line has no line
count and no `Outline:` line. The `Read:` command retrieves exactly the declared selection with
native `show`, using `--body` for a whole body or `--section` with the compact JSON heading path. It
names the registered bundle with `--bundle-id` and the concept path beginning with `/`. Use the
`--bundle-id=<id>` and `--bundle-revision=<...>` forms when the identity begins with a hyphen. For a
source examined at an exact revision, add `--bundle-revision <bundle>=<revision>` inside the
command. When any row is deferred, the summary adds one sentence after the line about deferred text
saying that a `Read:` command with `--outline` in place of `--body` or `--section` and its path
lists the concept's headings. Quote each argument for a POSIX shell. Leave an argument made only of
ASCII letters, digits and `_./:=@%+,-` bare. Otherwise wrap it in single quotes and write each
embedded quote as `'\''`. The commands assume the directory and catalog of the original invocation.
A repeated row shows `Text shown at [n]` or `Deferred at [n]` in place of the passage or command. An
unavailable row keeps its code and reason and has no commands.

End with `End of WorkItem context for <WorkItem> · <n> inline · <n> deferred · <n> unavailable`.
The counts are declarations and sum to the declared count. An undeclared or empty list ends with
zero counts. An unresolved selection ends with `End of WorkItem context for <selector> ·
selection <status>`. With `--full`, every delivered row is inline, the second summary line says
the passage limits are off and no row is deferred. Dispatch preparation renders each item's
context through the same formatter with the target applied to that item and ends its report with
`End of dispatch preparation · <n> items`, with `item` singular for one and plural otherwise;
the other counts agree with their numbers in the same way. Both commands accept `--full` with either input form
and reject it with `--json` as a usage error with exit `2`.

This invoice fixture declares five readings: the empty-export heading, a 40213-byte, 512-line
whole-body export guide, the line-ending heading, the empty-export heading again with a different
purpose and a missing quoting heading. Its default text report reads as follows.

```text
WorkItem context for invoice.planning · EXPORT-2
Scope incomplete
Requested invoice.planning
Requested invoice.product
Requested shared.formats
Examined invoice.planning · working tree
Examined invoice.product · working tree
Examined shared.formats · working tree

WorkItem okf://invoice.planning/increments/export/tasks/EXPORT-2-write-csv · EXPORT-2

Reading incomplete for EXPORT-2 · 5 declared · 4 resolved · 1 unavailable
Text shows 3 readings inline (119 bytes) and defers 1 · passage limit 8192 bytes · report target 24000 characters
Deferred text is read from its source when retrieved; use --full or --json for the examined text.
A Read command with --outline in place of --body or --section and its path lists the concept's headings.
[1] inline · 71 bytes · okf://invoice.product/contracts/csv · Invoice CSV / Empty exports
[2] deferred · 40213 bytes · okf://invoice.product/guides/export · whole body
[3] inline · 48 bytes · okf://shared.formats/reference/csv · CSV conventions / Line endings
[4] inline · repeats [1] · okf://invoice.product/contracts/csv · Invoice CSV / Empty exports
[5] unavailable · heading-unavailable · okf://shared.formats/reference/csv · CSV conventions / Quoting

Add a regression for an empty export in tests/export_csv.rs and fix write_invoice_csv.

Specifications
- okf://invoice.product/contracts/csv

Prerequisites
None

Expected write resources
- src/export/csv.rs
- tests/export_csv.rs

Readings

[1] okf://invoice.product/contracts/csv · Invoice CSV / Empty exports · invoice.product:/contracts/csv · working tree
Identify the bytes to emit for an export with no rows.

## Empty exports

Emit the header row even when there are no invoices.

[2] okf://invoice.product/guides/export · whole body · working tree
Follow the guide's column naming conventions.
Deferred · 40213 bytes · passage limit · Read: okf --bundle-id invoice.product show /guides/export --body

[3] okf://shared.formats/reference/csv · CSV conventions / Line endings · shared.formats:/reference/csv · working tree
Match the test fixture's record terminator.

## Line endings

Write CRLF after every record.

[4] okf://invoice.product/contracts/csv · Invoice CSV / Empty exports · invoice.product:/contracts/csv · working tree
Confirm that the regression expects only the header row.
Text shown at [1]

[5] okf://shared.formats/reference/csv · CSV conventions / Quoting
Quote header cells consistently.
Unavailable · heading-unavailable · The heading path is absent from /reference/csv.

End of WorkItem context for EXPORT-2 · 3 inline · 1 deferred · 1 unavailable
```

A deferred section uses its exact JSON path, for example
`okf --bundle-id invoice.product show /guides/export --section '["Export guide","Column names"]'`.

## Rust composition for context

The standalone command follows one path from a normalized request through checked acquisition,
context assembly and report delivery. The example entry and public commands use the same assembler.
Dispatch preparation supplies own and inherited prerequisite observations from its readiness
assessment, matching each to the finding whose chain is the own `depends-on` edge or the
`part-of` path to the declaring owner followed by its edge.
`PreparationRead` in `cli/src/plan_read.rs` uses the same brief reader and passage acquisition.
It brackets its Planning reads across readiness and brief acquisition and batches exact passage
locators across items. One successful payload can supply multiple item contexts, with the authored
purpose and the observed source on each declaration. The exact-read adapter is `ReadingBatch` in
`cli/src/plan_read.rs` with an operation-specific decoder. Other native operations retain their
existing stream contract. Use the unit tests in `cli/src/plan_read/tests.rs` for native evidence
and failure fixtures, `cli/src/plan_context/tests.rs` for the adapter-to-report seam and
`cli/tests/plan_multi_repository.rs` for actual repository, scope, revision and dispatch behavior.
The public-path tests in `cli/tests/plan_prepare.rs` exercise the minimum reader version and
exact-read contract for both commands before any passage acquisition.
[CLI entry and exchange](../runtime/cli.md#planning-request-and-report-implementation) ·
[Shared reader and identity](planning-workflow.md#native-reader-and-identity-ownership)

Batching can reduce passage-acquisition calls when distinct eligible passages share a source.
In the historical OKF 0.7.0 comparison on Apple Silicon macOS, Context and Prepare Dispatch each
used two passage calls where the earlier path used three. The singleton kept one passage call.
Public reports matched. Across the narrow and deep/wide fixtures, the selected passages stayed
fixed, and reader checks added native calls, transfer and median elapsed time. Use these measures
when considering an acquisition change. Count capability and metadata-only selection calls and
native transfer separately from the material a recipient receives.
The acquisition change preserves the checks for Planning census, graph traversal, catalog
resolution and source digests. Compare complete outcomes at fixed reading text while varying selected
root size, active owners, registered inactive roots, and shared writer contention. Investigate a
narrower graph or census separately and compare retained-owner coverage against the full result.
Any incremental source verification needs equivalent evidence after additions, removals, edits,
and retargeting. A multi-bundle native request would need equivalent per-source bindings and
isolation of partial results before replacing checked per-source batches.
[Dispatch guard](planning-commands.md#prepare-dispatch)

The compilation seams use validated `serde_json::Value` objects so the initial units can compile
and test independently. Each producer owns its input decoding and may use typed records within
its module. The join supplies the checked acquired object to the assembler. Native NDJSON stays
inside the adapter.

```rust
// cli/src/plan_read.rs
fn read_context(cwd: &Path, selector: &Value) -> anyhow::Result<Value>;

// cli/src/plan_context.rs
fn compile_context(acquired: Value) -> anyhow::Result<Value>;
fn format_context(report: &Value, presentation: TextPresentation) -> anyhow::Result<String>;
```

Pass the normalized `input.record` selector directly to `read_context`. The acquired object
contains the report's `scope` and `selection` values and, on a resolved coherent WorkItem,
a `brief` and optional `reading` value. The brief supplies `body`, `specifications`,
`prerequisites` and optional `write_resources` and `findings`. Each prerequisite entry has its
qualified `record`, an optional `planning_id`, a `disposition` of `met`, `unmet` or `unknown`,
and its `reason`, and an inherited entry adds `inherited_from`. In the standalone brief, read the
outcomes of the WorkItem's own recorded dependencies, then follow the declared `parent` chain and
read the outcomes each owning Increment declares. Stop where an owner is missing or is not an
Increment; readiness reports that ownership gap. A failed owner read is a brief finding.
Use the recorded state rules for these dispositions. A missing dependency, unsupported outcome,
or unconfirmed disposition for a Cancelled prerequisite remains unknown. Pass unresolved
acquisition details in the brief's findings and scope. Compilation leaves readiness to the
operation that requested it.
[Recorded prerequisite rules](planning-workflow.md#assess-available-work)

The acquired `reading` value is absent when undeclared. A list is an ordered array with one object
per declaration, including duplicate locators. Each object has `declared`, the original
declaration. For a valid declaration, the adapter supplies `passage` and omits the `malformed`
field. A delivered `passage` has `status`, `source` and `text` in the public reading-row shapes.
An unavailable `passage` has `status`, `code` and `reason`.

For a malformed declaration, the adapter sets `malformed: true`, omits `passage` and marks
acquisition incomplete. A non-list stored value produces one entry in this shape, with the whole
original value in `declared`. A mapping stored where a list was expected still takes this path
when its fields would form a valid declaration inside a list. Acquire no passage for that entry.

Deduplicate acquisition by exact bundle, concept and full heading, then associate each outcome
with every declaration that selected it. Keep an explicit empty list as `[]`.

The compiler moves these observations into the documented report envelope, retains the
declaration's locator, heading and purpose, and derives `reading_status` from the declarations
and outcomes. For each entry marked `malformed: true`, it emits one unavailable row with code
`malformed-reading` and projects any usable authoring fields. The marker stays internal. An
entry must supply either `passage` or the literal marker. Missing or contradictory outcomes and
invalid marker values are internal execution errors. Selection without a verified WorkItem omits
`result.context`. Only the adapter acquires sources. The text formatter consumes the same report
value as the JSON serializer. `TextPresentation` is `Bounded` by default and `Full` for `--full`;
`format_prepare` takes the same value and passes it to each item's context.

The unit tests in `cli/src/plan_context/tests.rs` make the first assertions directly against the
acquired object. Start with two entries from the invoice example,
then change one passage result to `unavailable` with code `heading-unavailable`. Expect the
remaining delivered text, both declaration purposes, the unavailable reason and an incomplete
reading in both report formats. A renderer that falls back to the entire source body or discards
the surviving passage fails this check. Also test duplicate declarations with different purposes,
a malformed row, omitted and empty readings, an explicit empty write scope, and unresolved
Planning selection.

Use the first invoice declaration as the stored value of `reading` without its enclosing list.
Expect one unavailable `malformed-reading` row with the original locator, heading and purpose
and incomplete scope. Feed the compiler the same `declared` object with both `malformed` and
`passage` omitted and expect an internal execution error. The integrated public test also checks
that two different registered plans using `EXPORT-2` return different briefs, Markdown and source
identities.

## Check context acquisition and delivery

For a change to Context or its shared acquisition, run the public flag, JSON file and stdin forms
against the same inputs and compare the brief, scope, attribution and passages in both report
formats. Exercise colliding Planning IDs in separate plans, an exact path after a WorkItem move, a
blocked item, and whole-body and full-heading requests including duplicate labels under different
parents. The report's exit, source coverage and reading status each need their own assertion. For a
moved concept or changed heading, replay the locator search and verify that rebasing it to the same
passage restores the reading without changing its purpose or order.

Use separate source roots, including a retained typed reference outside the prepared batch. With
its owner unavailable, the otherwise-ready items can be reported with their passages while the
guarded base is absent. Before launching an independently eligible item, use a fresh preparation
with complete applicable scope and a checked base, and pass that base to Start after observing the
launch. Exercise a missing declared reading separately and ensure that an independently ready
context stays usable.
[Lifecycle regression checks](planning-commands.md#lifecycle-regression-checks)

For reader changes check mixed exact and preselected compatible routes. Exercise the native
retained-passage, source and encoded-result limits independently with large or highly escaped
Markdown. Include an uncertain bound, an attributable request-level limit, an unassignable limit, a
singleton limit, interrupted framing and a non-resource failure. Verify that only attributable
limits trigger smaller requests, and preserve any verified peer from the same source. Confirm that
both routes reject a stale or retargeted source. Check a pinned source despite a divergent live
checkout, a wrong materialized snapshot and an unavailable revision. Exercise concurrent reads and
recovery after an exclusive native writer lock. Use the same read-only and provenance assertions on
the public outcomes.

For release qualification, exercise both commands with the extracted candidate and selected
external reader, including the compatible route, and check adjacent guidance and rendering. For
each claimed host and deployment route, observe recipient receipt separately. Give a detached
recipient a rule with a relative link to a governing exception and a same-named document elsewhere.
Resolve the exact exception from the original containing concept and deliver it as a separately
declared passage. Exercise the variant where the target document resolves but the necessary heading
is gone. Check the decision against the delivered text and require the affected decision to stay
pending when the exception is unavailable.
[Release qualification](../runtime/harness-distribution.md#release-qualification)

Historical qualification exercised the extracted Apple Silicon macOS release with OKF 0.7.0.
Repository-local recipients in Codex and Claude Code used the supplied exception, applied a fresh
source change, and held when the required heading was absent. The same replay held launch when the
guarded base was absent. Marketplace activation, production access controls, network performance and
rollout require evidence from their own deployment.

### Check the text presentation

Use `cli/src/plan_context/tests.rs` for the formatter and `cli/tests/plan_context.rs` and
`cli/tests/plan_prepare.rs` for the public path. No live host is needed. Generate passages of known
byte sizes in the invoice fixture and assert text and JSON from the same request.

- A 40213-byte whole-body reading is deferred as one compact entry: the header without the
  `<bundle>:<id>` field, the purpose, and `Deferred · 40213 bytes · passage limit · Read: <command>`
  with no line count and no `Outline:` line. The summary adds the `--outline` sentence. Substituting
  `--outline` for `--body` in the `Read:` command lists the concept's headings. Its JSON row is
  `delivered` with the full text, `reading_status` stays `complete` and dispatch readiness is
  unaffected. In the fixture, the `Read:` command returns the JSON `text`.
- A short heading selection appears inline with its complete passage.
- A heading selection larger than the passage limit is deferred with `--section`. A heading with a
  space and an apostrophe still round-trips through `sh -c`.
- A passage of exactly 8192 bytes is inline and one of 8193 bytes is deferred for the passage limit.
- Size the fixture's non-passage parts so that adding the next passage would take the complete
  report past 24000 characters. That passage is deferred with the reason `report limit` and its
  `Read:` command appears. A later passage short enough to keep the complete report within the
  target is shown inline.
- When every resolved passage is no larger than the passage limit and all of them fit, the whole
  text report has at most 24000 characters, counted as Unicode scalar values. Include multibyte text
  so that a byte count or a UTF-16 count would give a different result.
- When the parts other than passages alone reach or exceed 24000 characters, no passage is shown. A
  passage over 8192 bytes keeps `passage limit` and each other resolved row is deferred as `report
  limit`, and the measured report is the one delivered. The index, the summary note and the end line
  are present, no part is cut, and the output exceeds the target.
- A repeated selection with a different purpose shows the text once and both purposes, and the
  characters it adds to the report count once.
- An unavailable heading shows its code and reason in the index and its row, without commands. The
  reading is incomplete and delivered peers remain inline.
- Undeclared and empty lists and an unresolved selection each end with the end line.
- For a source selected at a revision, the `Read:` command adds `--bundle-revision` and returns the
  examined text after the working tree changes.
- `--full` shows every delivered passage inline. `--full --json` exits `2` with a diagnostic and
  empty standard output. For the same fixture, JSON output matches the output before this change.
- Prepare dispatch applies the target to each ready item's context separately, applies `--full` to
  each and ends with its own end line. Help for both commands lists `--full`.

The same assertions reject a passage cut to fit the target, a cut or omitted non-passage part, rows
sorted by size, and a deferred row reported as unavailable, making the reading incomplete or leaving
its item unknown. They also reject a command that reads a whole body for a heading selection, a
missing or miscounted end line and JSON that omits text or requires a new field. Assert each
declaration's index line and row; a check of output length alone would accept a renderer that drops
rows.

After the change, replay a large consumer report read-only. Expect the report to stay within the
target or carry the overflow note, and every declaration to appear in the index with its outcome.
Governing passages that do not fit are deferred with an exact Read command and never cut; short
passages are inline when room remains. On the measured report only two short readings are inline,
because the 12.4K brief and 19 deferred entries leave about 1.7K; a brief planned with heading
selections leaves more room. A formatter check does not establish what a host recipient read.

## Invoice export example

The Planner authors this WorkItem field in `invoice.planning`. The Builder can use it to find
the invoice CSV writer and exercise the declared boundary case. A second plan registered as
`archive.planning` can issue its own `EXPORT-2`, with its own brief and readings. The example
request uses the item from `invoice.planning`.

The WorkItem body identifies `write_invoice_csv` in `src/export/csv.rs` as the entry point.
It calls for a regression in `tests/export_csv.rs` using a report with zero invoices and a
single `Invoice` column. The fixture expects `Invoice\r\n`. An empty file fails this
check even if the writer returns success. When comparing assignment delivery paths, give a fresh
executor the same brief and governing passages and check whether it identifies that edit and
rejects empty output. Compare source correctness, retrieval turns, input tokens including delivered
text, and time to identify the first edit. Count native calls separately from model-mediated turns.
[Standalone adoption comparison](planning-workflow.md#adopt-a-centimane-planning-operation)

```yaml
reading:
- concept: okf://invoice.product/contracts/csv
  heading:
  - Invoice CSV
  - Empty exports
  purpose: Identify the bytes to emit for an export with no rows.
- concept: okf://shared.formats/reference/csv
  heading:
  - CSV conventions
  - Line endings
  purpose: Match the test fixture's record terminator.
```

From the invoice project, run either form to retrieve the Builder's brief and both declared passages.
Save the JSON object to a request file and pass its path to `--request` for the equivalent file
form.

```sh
centimane plan context --bundle-id invoice.planning --record EXPORT-2
centimane plan context --request - --json <<'JSON'
{
  "operation": "context",
  "scope": [{"bundle": "invoice.planning"}],
  "input": {"record": {"bundle": "invoice.planning", "planning_id": "EXPORT-2"}}
}
JSON
```

With this fixture the report exits `0`. The reading summary precedes the brief and the passages
follow it. With the scope and brief omitted, the text rendering of the reading parts can read as
follows.

```text
Reading complete for EXPORT-2 · 2 declared · 2 resolved · 0 unavailable
Text shows 2 readings inline (119 bytes) and defers 0 · passage limit 8192 bytes · report target 24000 characters
[1] inline · 71 bytes · okf://invoice.product/contracts/csv · Invoice CSV / Empty exports
[2] inline · 48 bytes · okf://shared.formats/reference/csv · CSV conventions / Line endings

Readings

[1] okf://invoice.product/contracts/csv · Invoice CSV / Empty exports · invoice.product:/contracts/csv · working tree
Identify the bytes to emit for an export with no rows.

## Empty exports

Emit the header row even when there are no invoices.

[2] okf://shared.formats/reference/csv · CSV conventions / Line endings · shared.formats:/reference/csv · working tree
Match the test fixture's record terminator.

## Line endings

Write CRLF after every record.

End of WorkItem context for EXPORT-2 · 2 inline · 0 deferred · 0 unavailable
```

The JSON projection of `result.context` onto the reading fields is as follows. Both views also
deliver the surrounding scope and record identity and the brief.

```json
{
  "reading_status": "complete",
  "reading": [
    {
      "concept": "okf://invoice.product/contracts/csv",
      "heading": ["Invoice CSV", "Empty exports"],
      "purpose": "Identify the bytes to emit for an export with no rows.",
      "status": "delivered",
      "source": {"bundle": "invoice.product", "id": "/contracts/csv", "working_tree": true},
      "text": "## Empty exports\n\nEmit the header row even when there are no invoices.\n"
    },
    {
      "concept": "okf://shared.formats/reference/csv",
      "heading": ["CSV conventions", "Line endings"],
      "purpose": "Match the test fixture's record terminator.",
      "status": "delivered",
      "source": {"bundle": "shared.formats", "id": "/reference/csv", "working_tree": true},
      "text": "## Line endings\n\nWrite CRLF after every record.\n"
    }
  ]
}
```

If a fixture change renames `Empty exports` without updating its declaration, rerun the same
request. The delivered report still exits `0`. It shows incomplete reading with the unavailable
heading and keeps the delivered line-ending passage.

### Native fallback and locator inspection

If the installed executable lacks `plan context`, use native OKF to retrieve the brief and inspect
each declared locator. First check complete coverage for the Planning ID lookup and confirm the
unique WorkItem in the chosen plan. Use its current path in the second command. Read the resulting
brief and its prerequisite records as needed, then read the exact declared headings. Omit
`--section` and use `--body` for a whole-body declaration.

This sequence can also inspect a missing locator or reproduce individual source reads for a
comparison. Individual reads establish the identity, coverage and text observed in each response.
The compiled operation additionally brackets working-tree reads to verify the observed baseline of
each bundle.

```sh
okf --bundle-id invoice.planning search --field planning_id=EXPORT-2 \
  --full-scan --json
okf --bundle-id invoice.planning show /increments/export/tasks/EXPORT-2-write-csv
okf --bundle-id invoice.product show /contracts/csv \
  --section '["Invoice CSV", "Empty exports"]' --json
okf --bundle-id shared.formats show /reference/csv \
  --section '["CSV conventions", "Line endings"]' --json
```
