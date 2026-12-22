---
type: Contract
title: WorkItem context
description: Selection and delivery of the governing reading required for a WorkItem.
refinement: Sketched
depends_on:
- /architecture/knowledge-model/planning-model
status: draft
---
# WorkItem context

A Planner prepares a WorkItem for its intended contributor. The WorkItem links to the governed
Product scope in `specifications` and can declare the text the contributor needs in `reading`.
The Planner chooses the smallest set that covers the governing definitions, working method,
applicable rules and qualifications, identifies why each entry matters, and updates locators if the
assignment changes. The selected passages remain with their owning authors.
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
component and must identify one section. The declaration selects text from registered bundles
through the Planning repository's catalog and existing access. Readings may select Product
definitions, the owning Increment's `Method` section, eligible project guidance or other knowledge
within the assignment scope. A locator never
grants access or promotes text into runtime instructions. Scope links, link labels and prose do
not implicitly declare readings. Nested links in delivered text remain references for the reader.

Follow [project guidance lookup and handoff](../coordination/workflow.md#assignments-and-handoffs)
to establish applicable rules before declaring their passages. A guidance reading is eligible only
when the Planning catalog resolves it to the same effective root and version checked for the
assignment target. Otherwise carry the target, qualified concept identity and heading in the brief
through the guidance handoff procedure. Compiled readings do not replace the recipient's applicable
target consultation and receipt checks.

Keep relative Markdown links as authored and identify their containing concept and examined source.
When a relative link supplies a governing qualification, the Planner resolves it from that concept
in the checked source state, checks the full target heading, and declares that passage separately. A
handoff to a recipient without lookup access includes the required passage. An unresolved
qualification holds the dependent decision. The source document can resolve even when the linked
heading is absent.

Planning owns the reading locators. The selected passages belong to their respective knowledge
owners. Product contains no references back to the consuming plans. When a definition moves, a
heading changes, or a definition is removed, reconcile affected reading entries in the authorized
Planning bundles.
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
declared qualified locator to its exact concept in the registered bundle where access allows. The
caller checks the declared locators and establishes each source's allowed access and applicability
within the assignment before invoking `plan context` or `plan prepare-dispatch` to acquire passages.
For enrolled guidance this includes the applicable target consultation and source binding described
above. If a declaration cannot be cleared for acquisition, use authorized bounded reads for
independent work and hold the action that depends on it. The caller checks the recipient's scope
before sharing the result. The command respects registered source selection and native process
access. Missing registration, insufficient process access and unavailable data each leave
a scoped gap. The command never searches other plans or looks for replacement concepts across
the catalog.
[Planning identity](planning-identity.md#selection-by-planning-id) ·
[CLI command interface](../coordination/cli-assessments.md#planning-command-interface)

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
Centimane owns source selection, checked coverage, report outcomes and dispatch guards. One
dispatch assessment selects one Planning authority. WorkItems can read from several independently
selected knowledge owners, within the declaration and access constraints above.
[Context design and examples](../../technical-design/planning/work-item-context.md) ·
[Dispatch behavior](../../technical-design/planning/dispatch-commands.md#prepare-dispatch)

### Readable report

The JSON report carries every resolved passage in full and is the documented machine interface. The
default text report keeps the selected scope, complete brief, prerequisite dispositions and assessed
write scope visible. It indexes every declaration in authored order before the brief, including each
resolution outcome, its size and whether its text appears in the report. The core report and index
remain complete even when they exceed the presentation target.

Text presentation bounds the amount of inline passage text. It displays complete passages in order
or explicitly defers them, keeping the locator, heading or whole-body selection, version, purpose,
size, reason and a native command to retrieve the same selection. A deferred passage remains
resolved and deferral alone cannot change readiness. The recipient checks the entire report and
retrieves every deferred passage its decision needs, holding dependent work if retrieval fails. A
command for a mutable source reads that source when it runs. A command for a revision-selected
source reads the examined revision. For the examined working-tree observation, use the JSON report
or the full-text option. Repeated selections may share the delivered text while retaining each
declaration and its own purpose.

The text report ends with counts of inline, deferred and unavailable readings. The recipient
checks that end line to detect an incomplete display. `--full` shows every resolved passage inline,
applies only to text output and is rejected with `--json`.
Dispatch preparation applies the same guarantees to each item's context. The dispatcher checks
that the intended recipient received the governing passages, including any material deferred or
omitted by host display limits, or can retrieve them within its actual scope and access. Report
resolution alone establishes neither receipt nor sufficiency for the assignment.
[Text presentation design](../../technical-design/planning/work-item-context.md#present-the-text-report)
