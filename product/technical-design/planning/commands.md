---
type: TechnicalDesign
title: Planning lifecycle commands
description: Common lifecycle interface, guarded native publication and recovery.
refinement: Sketched
implementation: Implemented
realizes:
- /architecture/knowledge-model/planning-lifecycle
status: draft
---
# Planning lifecycle commands

These lifecycle operations cover a consumer project's canonical Planning bundle. Add creates and
reserves a Planning identity. Depend inspects and changes recorded prerequisites. Prepare dispatch
and Start handle assignment preparation and confirmed starts. Complete records checked outcomes.
Authorized people and agents make planning decisions, execute work and reconcile outcomes.
[Planning lifecycle contract](../../architecture/knowledge-model/planning-lifecycle.md) ·
[Native Planning workflow](./workflow.md)

Operations and examples:

- [Add and Depend](./authoring-commands.md) for creating records and editing prerequisites.
- [Prepare dispatch, Start and Complete](./dispatch-commands.md) for the checked lifecycle.
- [Consumer walkthrough](./lifecycle-example.md) for equivalent requests and results.

## Common interface

Use `centimane plan <operation> <flags> [--json]` for the regular flag form, or
`centimane plan <operation> --request <file|-> [--json]` for the full request. With `--request -`,
read one UTF-8 JSON object from standard input. The object contains `operation` matching
the subcommand, `scope` with exactly one bundle entry selecting the canonical Planning bundle,
and `input` containing the operation fields below. Flags use `--bundle-id <bundle>` for that
selection. Follow exact qualified references to the governing knowledge the operation needs.
Report those reads in the response. Writes affect the selected plan alone. In the flag form,
selectors use stable Planning IDs or exact bundle-local paths starting with `/`. JSON uses
the corresponding qualified selector objects.
Apply the same parser rules and output selection to both forms. Reject mixing a request file
with input flags, conflicting fields, duplicate scalar options, or duplicate set members.
`--dry-run` is available for writes in either form. It controls publication.
[CLI selectors](../../architecture/coordination/cli-assessments.md#planning-record-selectors) ·
[CLI command conventions](../runtime/cli.md#command-syntax)

The default output is a concise text report. The `--json` flag emits one JSON document on
stdout. The document contains `operation`, observed `scope` (`requested`, `examined`,
`unavailable`, and `complete`), and `result`. Identify records by their qualified OKF
identity and Planning ID, when present. A write result contains `status`
(`preview`, `committed`, `already-recorded`, or `rejected`), a `records` array with
the affected records and their observed or proposed `before` and `after` states, and any
`findings` with stable reason codes and explanatory text. Report a proposed new record with
the candidate path and proposed Planning ID. A preview includes `base`, the opaque write guard
for the selected plan and its reference-validation scope. Report a `changed-baseline` finding on
guarded rejection and identify the selected scope. The text form gives the same status, scope, record
states and reasons. Keep diagnostics on stderr.

Exit `0` after delivering a read, preview, known publication or confirmed same-effect retry.
Read results can carry blocked or unknown findings. Exit `2` for malformed requests and known
precondition rejections before effects. A well-formed request with a known precondition
rejection can return a `rejected` report, including the evidence for the reason. Exit `1`
on execution failures or when publication or report delivery cannot be established. Treat
a truncated report as unusable. Inspect the native transaction and observed Planning state
before retrying when the publication outcome is unknown.

## Storage and native reference

Use the shared selector and Planning graph acquisition. Keep the request parser, briefing and
assessment, change calculation, native publication adapter, and result formatting separable.
Use the binary conventions in `cli/src/main.rs`. Compare lifecycle changes against native
previews in a disposable consumer repository and exercise the public command through the consumer
fixtures in `cli/tests/plan_add.rs`, `plan_depend.rs`, `plan_start.rs` and `plan_complete.rs`. The
CLI leaves Product files, the Git index and host state intact.
[Shared Planning graph](./graph.md#planning-graph-for-assessments)

Append the supplied observation and evidence locators to the existing body without replacing
earlier findings. The body provides inspectable evidence under the Planning model. The command
uses the structured recorded state to guard the transition and leaves the semantic comparison
of observed evidence to the operator. This also covers records created before these commands.
A native change document uses `create` with the assembled frontmatter and body for add.
Include the corresponding reservation record update in that change document.
For state transitions, use one `edit` per record with its current concept identity, a
`replace` patch at `/state`, and the updated body. Record the whole owner chain change together
in one native change document.

Use native `changeset plan` and `changeset apply --expect` for the resulting single-bundle
change, with required ontology validation and the applicable Product reference scope. The
[guarded publication adapter](commands.md#guarded-publication-ownership) connects the caller's submitted
guard to the native changeset. On a precondition rejection, output the known authoritative
state when available. Keep the native operation's recovery information when it signals
interruption. The authorized operator runs native recovery before retrying. A pending recovery
prevents using a visible record as proof of publication or a same-effect retry.

```sh
okf --bundle-id consumer.delivery changeset plan --require-ontology-gate \
  --scope-bundle consumer.product --from "@$changeset" --json
okf --bundle-id consumer.delivery changeset apply --require-ontology-gate \
  --scope-bundle consumer.product --expect "$scope_guard" --from "@$changeset" --json
git status --short -- delivery/
git diff --check -- delivery/
```

The native example shows validation and guarded publication. Use the native preview's
`base_digest` as `scope_guard` with the same validation scope. Centimane derives its change document
from stable IDs and checked lifecycle inputs and carries that native guard inside its own base
value. Use native recovery and re-read the actual records after
interrupted publication. Inspect new untracked record contents explicitly. Git observes the diff and
delivered evidence. It is outside the native publication boundary.

`cli/src/plan_add.rs` calculates issuance bounds and equivalent creation retries.
`cli/src/plan_exchange.rs` normalizes flag and JSON inputs. The shared Planning reader and
publication adapter supply the checked consumer scope and guarded changeset.

### Guarded publication ownership

A single publication adapter owns the native changeset boundary for Start, Complete, Add and
Depend.
The operation-specific code supplies the selected Planning bundle, the checked selection and
baseline, the full native reference-validation scope, and one version 1 native change document.
The lifecycle operation owns the transition, affected record set and
assembled document. Add also owns the allocator and reservation update. These computations can
be tested against captured inputs and compared with a native preview before enabling writes.
[Publication and retry contract](../../architecture/knowledge-model/planning-lifecycle.md#publication-and-retry)

The adapter uses the shared native command and stream framing from the
[Planning reader](./graph.md#native-reader-and-identity-ownership) with explicit
write-result interpretation. Centimane's opaque string `base` carries the selected registered
Planning identity, the exact reference-validation scope and the native guard. Encode and
decode these fields together with a format version. Reject a malformed base, a different
primary selection or scope missing a reference bundle required by the submitted change.
Keep the same Product bundle IDs in the same canonical order for native validation and
publication. The token confers no process access or authority.

Before issuing a guard in a preview or preparation result, derive the scope of qualified
ontology references that the native write gate will examine. For a state-only change, that includes
the external typed references retained anywhere in the selected Planning bundle, including those
on the applicable owning Increments. An operation that creates references also includes their
targets. Obtain the retained target identities from the selected Planning bundle's native graph.
Its `reference_rule` identifies ontology references even when the target has yet to be examined.
The validation scope contains the required target bundles in a canonical order. Resolve the
observed revision or working-tree provenance of each validation bundle under the guarded
baseline and report it in the examined scope. Reading declarations and prose links have their
own acquisition and provenance rules.
[Scope exchange](../../architecture/coordination/cli-assessments.md#planning-request-exchange)

Verify the derived scope and the Planning data used for the result against a native
`changeset digest` bracket with that exact scope. Recheck the derived scope from the bracketed
reads, then use the same scope for the subsequent native preview. If the necessary scope changes
or the scoped guard cannot be established, withhold the guard and report the reason. Preserve
findings and contexts whose acquisition can be verified independently. Ordinary read bracket
limits still apply.

On apply, match the caller's original guard against current inputs under the preserved
validation scope, and check the preview against the same guard. Pass its original digest to
`changeset apply --expect` on the checked selection with the same validation scope and change
document. A confirmed subset uses the preparation's validation scope, even if it covers
additional prepared records. Require a fresh checked decision if the relevant scope changes
or a stale guard is rejected. The adapter owns publication mapping and the exchange layer
serializes the result and maps exits.

The native validation scope includes retained typed references on untouched records. Ordinary
Markdown links do not add ontology validation scope. Guards depend on the registered selection and
its effective root, so identical bytes in different consumer roots or registered aliases do not make
a guard interchangeable. Use the preview's digest for the same complete scope.

Treat a known stale base or other established precondition refusal as a rejected effect.
A preview reports the checked base value for subsequent publication. Report committed
only from a native completion with established publication. An interrupted, lost or contradictory
native result that leaves publication uncertain exits `1` and identifies the affected bundle
and recovery need in the diagnostic. Retain native recovery information and inspect the current
effect before another write. A retry that encounters existing records takes the operation's
specified reconciliation path. Recover pending effects before inferring a same-effect Add.
Product reads, host execution, Git staging and the delivery of the CLI report are outside the
native Planning transaction. An output failure after a native apply calls for current-state
inspection before repeating an effect.

Use a consumer fixture for the shared adapter check. Prepare two WorkItems with one owner and
different qualified Product Specification references. Submit one observed start using the original
scoped guard. Its state and applicable ancestor state record the observed start while the
unconfirmed item remains Planned. Give the Planned owner and an unselected record additional
qualified Specification references. A preview must cover these retained references. A publisher that
drops the unconfirmed item's validation bundle changes the native guard and fails this check. Repeat
from the original preparation with an intervening Planning edit or changed validation registration.
The native guard must refuse the intended write and preserve the intervening edit and all earlier
evidence. Include an interrupted or missing native completion and require effect inspection or
recovery before retry. Repeat in another registered plan sharing fixture IDs. Compare Product
records and the Git index. Complete, Add and Depend reuse this adapter and retain their own
transition and retry checks.

## Lifecycle regression checks

Use one disposable consumer checkout with differently registered Product and Planning bundles.
Replay the [two-builder example](./lifecycle-example.md#consumer-example) and compare
guarded native changes with the public Centimane commands using the same plan, observations and
expected effects. For command
adoption comparisons, account for caller preparation, invocations, elapsed time and repeated error
or recovery cost. The commands work from the consumer catalog without render configuration or a
host selector. The Planner and Orchestrator retain the actual authorization and handoff decisions.
The public lifecycle tests are in `cli/tests/plan_add.rs`, `plan_depend.rs`, `plan_start.rs` and
`plan_complete.rs`.
[Public interface checks](../runtime/cli.md#equivalent-inputs-and-reports)
