---
type: Contract
title: WorkItem context
description: Selection and delivery of the Product reading required for a WorkItem.
refinement: Sketched
depends_on:
- /architecture/knowledge-model/planning-model
status: draft
---
# WorkItem context

A Planner prepares a WorkItem for its intended contributor. The WorkItem links to the governed
scope in `specifications` and can declare the Product text the contributor needs in `reading`.
The Planner chooses the smallest set that covers the governing definitions and qualifications,
identifies why each entry matters, and updates locators if the assignment changes. The governing
Product definitions stay with their authors.
The Orchestrator checks the brief against the actual assignment and live evidence. A Builder uses
the delivered text and inspects the current implementation where the assignment requires it.
[Planning scope](planning-model.md#scope-and-completion) ·
[Dispatch preparation](planning-lifecycle.md#prepare-dispatch) ·
[Decision-scoped context](../../capabilities/knowledge/decision-scoped-context.md)

## Reading declaration

A WorkItem may declare an ordered `reading` list. Each entry supplies a `concept` containing an
extensionless `okf://<registered-bundle-id>/<concept-id>` locator, a nonblank `purpose`, and an
optional `heading` containing the exact full Markdown heading path expected by native OKF. Omit
`heading` to select the whole Markdown body. An explicit heading path has at least one nonblank
component and must identify one section. The declaration selects Product text within the
consuming project's registered bundles and existing access. A locator never grants access or
promotes text into runtime instructions. Scope links, link labels, and prose do not implicitly
declare readings. Nested links in delivered text remain references for the reader.

Keep relative Markdown links as authored and identify their containing concept and examined source.
When a relative link supplies a governing qualification, the Planner resolves it from that concept
in the checked source state, checks the full target heading, and declares that passage separately. A
handoff to a recipient without lookup access includes the required passage. An unresolved
qualification holds the dependent decision. The source document can resolve even when the linked
heading is absent.

Planning owns the reading locators. Product owns the passages and contains no references
back to the consuming plans. When a definition moves, a heading changes, or a definition is
removed, reconcile affected reading entries in the authorized Planning bundles.
[Change reconciliation](../coordination/knowledge-lifecycle.md#reconciling-a-change)

An omitted list is `undeclared`. An empty list explicitly declares zero readings and is
`complete`. A populated list is `complete` when every declared selection resolved to its exact
passage from a checked source and the relevant reads are coherent. It is `incomplete` if a
required selection cannot be resolved or coherence cannot be established. Completeness measures
resolution of the declared list. It does not say how much passage text a particular presentation
shows or what a recipient has read. The Planner owns whether the list is sufficient for the
contribution and the order in which the recipient needs it. Include separately
selected qualifications or use the whole source when a heading would omit a governing condition.
[Source reads](../coordination/skill-composition.md#source-reads)

## Public behavior

Invoke the standalone read-only operation as follows.

```text
centimane plan context --bundle-id <planning-bundle> --record <work-item> [--json | --full]
centimane plan context --request <file|-> [--json | --full]
```

`--bundle-id` selects one registered Planning bundle. A WorkItem selector is its Planning ID
or an exact concept path in that bundle. If two plans use the same Planning ID, the selected
bundle determines which WorkItem supplies the brief and reading. The command follows each
declared qualified locator to its exact concept in the registered Product or knowledge bundle
where access allows. The caller checks assignment scope before compiling and checks the recipient's
scope before sharing the result. The command respects registered source selection and native
process access. Missing registration, insufficient process access and unavailable data each leave
a scoped gap. The command never searches other plans or looks for replacement concepts across
the catalog.
[Planning identity](planning-identity.md#selection-by-planning-id) ·
[CLI command interface](../coordination/cli-assessments.md#proposed-command-interface)

Return the authored WorkItem brief, assigned Specification links, observed prerequisite
dispositions, including prerequisites inherited from owning Increments with the declaring Increment,
assessed expected write scope, and the actual selected Markdown passages in authored order. Identify
the bundle, concept, heading when applicable, and examined version. A shared acquisition preserves
every declaration and purpose. Keep verified readings when a peer selection fails or reaches an
acquisition limit. This also applies to independently verified rows from the same source. Identify
each unresolved reading and why it could not be resolved. An unresolved heading cannot select a
whole document implicitly. A coherent report can carry complete, incomplete or undeclared reading. A
coherent report and a complete reading list can still leave readiness undecided. When a bundle
changes during acquisition or the command cannot verify that bundle's read baseline, withhold
passages that depend on those reads. Preserve independently established passages. If the Planning
baseline cannot be verified, withhold the selected brief and its reading list and explain the
uncertain selection.

Dispatch preparation uses the same compiled context for each otherwise-ready WorkItem. Shared
passages preserve source attribution and the authored purpose on each item. An unresolved declared
reading leaves the affected otherwise-ready item unknown for dispatch.
Preserve known blockers and independently ready items. An undeclared list remains visible and
existing readiness rules still apply. Standalone context can compile a blocked WorkItem.
Context delivery leaves Product and Planning records, assignments, holds, and host state intact.
The target realization delegates exact passage batches to the external OKF CLI. Centimane owns source
selection, checked coverage, report outcomes, and dispatch guards. One dispatch assessment selects
one Planning authority. WorkItems can read from several independently selected Product owners.
[Context design and examples](../../technical-design/knowledge/work-item-context.md) ·
[Dispatch behavior](../../technical-design/knowledge/planning-commands.md#prepare-dispatch)

### Readable report

The JSON report is the complete machine form. It carries the text of every resolved passage, and its
fields do not depend on the readable presentation. The default text report is bounded so that a
recipient can read all of it in one ordinary read. It always shows the selection, scope, the
complete authored brief, prerequisite dispositions and assessed write scope. Before the brief, it
states reading resolution and indexes every declaration in authored order with its outcome, its size
and whether its text appears in this report. Passages then follow in the same order.

The default text report targets about 24,000 characters for the whole report of a WorkItem context,
below the display limit at which a host stores the output and shows a preview. The selection, scope,
index, brief, prerequisites, write scope, deferred entries and end line are always printed and never
cut. A resolved passage appears whole and inline, in authored order, only while it is within the
passage limit and the complete report stays within the target. Any other resolved passage is
deferred as a whole with the reason `passage limit` or `report limit`; the report never shows part
of a passage. A later short passage can still appear. When the parts other than passages alone reach
the target, no passage is shown, a passage over the passage limit keeps its reason and the others
are `report limit`, the report says so and its output can exceed the target, because it is never
truncated. A deferred row is compact. It keeps the locator, heading or whole-body selection,
version, purpose and size, says why its text is not shown, and gives one native command that
retrieves the same selection. The report states once that the same command with `--outline` in place
of the selection lists the headings of its concept. A deferred passage remains resolved. Deferral
does not make the reading unavailable or incomplete, change dispatch readiness, or judge that the
text is unneeded. The recipient decides which deferred text its decision needs, retrieves it, and
holds the dependent action when it cannot. A command for a working-tree source reads that source
when it runs, and a command for a revision-selected source reads the examined revision. A recipient
that needs the examined working-tree observation uses the JSON report or the full-text option. When
two declarations select the same observed passage, the text appears once and the later row refers to
it while keeping its own purpose.

The text report ends with a line that counts the inline, deferred and unavailable readings. A
recipient that does not see that line has not read the complete report. `--full` shows every
resolved passage inline and leaves the JSON report unchanged. It applies only to text output and
is rejected with `--json`. The technical design sets the presentation limits. Text output is a
presentation for readers, and only the documented JSON fields are a machine interface.
Dispatch preparation renders each item's context in the same way.
[Text presentation design](../../technical-design/knowledge/work-item-context.md#present-the-text-report)
