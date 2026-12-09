---
type: Guidance
title: Reconcile and record Planning completion
description: Reconcile WorkItem outcomes and record checked WorkItem or Increment completion.
---
# Reconcile and record Planning completion

Follow Sync's “Reconcile the observed delivery outcome” instructions before using this procedure.
Reuse any consultation that is current for the outcome.

## Report a WorkItem outcome

Read the assigned portion in the selected Planning WorkItem and follow its links to the Product
Specifications. To trace the declared Product scope, run this from the consumer checkout using the
actual registered Planning bundle and the WorkItem's issued ID or exact concept path.

```sh
centimane plan scope --bundle-id "$planning_bundle" --direction work-item-to-product --root "$work_item"
```

Check the examined scope and the ordered edges through each Specification. Retain separate paths
when two Specifications reach the same definition. Resolve and read the linked designs and
acceptance criteria that govern the assigned outcome. Read any other definitions the delivered
change affects. Compare the recorded contribution with those obligations before assessing its
evidence. For each materially distinct obligation, record what establishes it for this candidate and
configuration, the governing basis for leaving it outside this delivery, or an applicable authorized
disposition with its scope. Identify any remaining obligation, who owns the next decision or check,
and the completion it affects. Leave affected completion pending when a required definition or
observation remains unresolved. A checked WorkItem can cover a smaller scope than its Specification.
Keep any remaining Specification scope visible.

To trace a changed TechnicalDesign to the Increments that select its Specifications and the
WorkItems that contribute to them, select the relevant Planning bundle and pass the exact qualified
`okf://<bundle>/<concept>` reference as `design`.

```sh
centimane plan scope --bundle-id "$planning_bundle" --direction design-to-planning --root "$design"
```

For direct relationship inspection, native tracing when `plan scope` is unavailable, or distinct
terminal definitions from the `work-item-product-scope` saved query, see
[“Trace Product and Planning scope” in Trace change impact](trace-change-impact.md#trace-product-and-planning-scope).
Use the saved query when the active Planning manifest defines it. Run it with `--json`, because
OKF 0.7.0 text output omits the delivery fields and trailer.

For each linked Specification, read the project's implementation lifecycle definitions and allowed
values. Where status applies, compare the stored `implementation` value with the value supported by
observed delivery across the declared scope. In the standard Product lifecycle:

- `Not started` applies before implementation work begins.
- `In progress` applies when work has begun or a checked portion is delivered with scope pending.
- `Implemented` applies when evidence establishes the full declared scope.

Use the project's own values and meanings if they differ. The definition's content can still apply
when its implementation status needs updating. Report both the stored and evidence-supported values
for any mismatch, with the reason, to the Product owner. In the WorkItem outcome, link the
definitions and criteria actually checked, record which were updated or confirmed current, and
identify any unresolved discrepancy and its owner. Record the relevant revision when available.

When completing a WorkItem or Increment that links a bounded Specification, assess its live use as
you confirm or reconfirm full delivery. Check structured Product and Planning references and
authored navigation. Ask who still needs the live definition and for which decision, including other
Increments selecting it and consumers with pending migration or support obligations. Keep the
Specification live while a current decision, open portion, or obligation recorded only there depends
on it. In the existing Planning outcome, name any reader who still needs it and their decision, and
identify any outstanding rule and its owning writer. Have the responsible Product writers carry
durable rules into their owning concepts before retirement.

When only historical use remains, hand off proposed retirement to the authorized Product writer
(Architect for a standard Specification). Before that writer removes the definition, Librarian and
the affected owners reconcile live dependencies and authored links and confirm that the exact final
definition is recoverable from Git. Keep the definition live while any of these checks is
unresolved. Record supported Planning completion while Product retirement is pending.

Follow `parent` from the WorkItem through all owning Increments. When the handoff establishes that
work has started, reconcile any still-Planned owning Increment to `Active` within your authority.
Keep the pending contributions and checkpoint visible. Route broad reconciliation to Librarian and
substantive edits to the authorized Product writer. Report a Specification complete when the
evidence covers its full declared scope.

## Record supported completion

Use `centimane plan complete` after reconciling the selected Active record and establishing its checked
outcome. Put the observed result in a UTF-8 Markdown file. Supply recoverable evidence as
files relative to the Git root that owns the selected Planning bundle or as qualified
`okf://<planning-bundle>/<concept>` locators in that bundle. Keep any exact revision in its
structured evidence. Check what each locator establishes before recording completion. When the
code candidate lives elsewhere, use the split-repository example from Sync's
“Record supported completion” instructions.

From the consumer checkout, select the canonical Planning bundle and record. Repeat `--evidence`
for additional locators. Check the transition and examined scope in the preview, then pass its
`result.base` unchanged as `--expect`.

```sh
centimane plan complete --bundle-id "$planning_bundle" --record "$record" \
  --outcome-file "$outcome_file" --evidence "$evidence" --dry-run --json
centimane plan complete --bundle-id "$planning_bundle" --record "$record" \
  --outcome-file "$outcome_file" --evidence "$evidence" --expect "$base"
```

Before completing an Increment, read its `Method` section. For each method with a
`Review at completion:` line, give the owner a recommendation, with the evidence observed during the
Increment, to keep it for similar Increments, widen it to project guidance or retire it. Changing
project guidance remains the owner's decision.

A completed WorkItem leaves the owning Increment Active. For an Increment, account for the
outcome of each direct WorkItem and child Increment. When an authorized disposition covers a
member, use the JSON request's `input.member_dispositions` to give its `record` selector and
`evidence` locator. Describe and cite the separate observed combined check in the Increment's own
outcome and evidence. A shared report can support both levels when the outcome identifies the
distinct observation for the combined check. Check its coverage against the Increment's selected
scope and any obligations that emerge when the members work together. If a required obligation or
the combined observation is unresolved, leave the Increment Active and report what remains.

Check the committed record with native OKF and inspect the Git diff. On `changed-baseline` or
`inspect-existing-effect`, reconcile current ownership, state and recorded evidence before
preparing another write. If the effect is unresolved, inspect the native transaction and run
`okf --bundle-id "$planning_bundle" changeset recover` when pending. Re-read the affected records
and compare them with the actual observed delivery before retrying.

Use guarded native OKF when Complete is unavailable or when an applicable authorized disposition
establishes an otherwise unresolved prerequisite. Reconcile the prerequisite, membership and
observed outcome first. Determine the scope of retained typed references and use `changeset digest`
to guard the selected Planning reads. Prepare one `edit` that appends the outcome and evidence and
replaces `state` with `Done`. Check it with `changeset plan --require-ontology-gate --expect` and
apply with `changeset apply --expect` under the same guard and validation scope. Inspect the
recorded effect and Git diff.
