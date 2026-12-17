---
type: Skill
title: Close
description: >-
  Reconcile live references and recoverable final Git evidence before eligible record
  removal under Librarian authority.
includes:
- fragments/authority
- fragments/evidence
resources:
- source: resources/procedures/project-guidance.md
  shared: true
- source: resources/procedures/product-decision-review.md
  shared: true
sources:
- id: planning-model
  resource: okf://product.main/architecture/knowledge-model/planning-model.md
- id: retention
  resource: okf://product.main/architecture/knowledge-model/retention.md
- resource: okf://product.main/technical-design/knowledge/git-history.md
  id: git-history
- resource: okf://harness.assets/resources/procedures/project-guidance.md
  id: procedure-project-guidance
- resource: okf://harness.assets/resources/procedures/product-decision-review.md
  id: procedure-product-decision-review
---
## Remove records that have served their purpose

Confirm which records the assignment selects and who still uses them. Check live references and
outstanding work before changing the bundle. Preserve information that an actual consumer still
needs. The role whose write scope covers a record removes it; the Librarian reconciles the
references to it and checks that its last revision remains recoverable. Check the recorded state and
the supporting outcome or disposition for work and defects. If a materially distinct design or
acceptance obligation is still open, confirm where it remains actionable and who owns it before
removing a record that carries it.

Use {{resource:resources/procedures/project-guidance.md}} as consumer `close`. Resolve
`change-reconciliation` before choosing what to retain or retiring a record whose evidence
survives. Confirm that surviving consumers can recover earlier evidence under the existing
retention rules. Resolve `external-source` before relying on an external source for those checks.

When retiring material superseded by a Product decision review, follow “Hand off remaining work”
in {{resource:resources/procedures/product-decision-review.md#hand-off-remaining-work}}.

Run preflight in the consumer checkout for each selected record. Resolve WorkItems and Increments
by issued Planning ID or exact concept path. Use an exact concept path beginning with `/` for a
Defect or Lesson. Supply the owning Git worktree root, the current file that holds the designated
final bytes, and the full local commit ID and file path from the retained evidence.

```sh
centimane plan retirement-preflight --bundle-id "$planning_bundle" --record "$record" \
  --repository="$repository" --final-file="$final_file" \
  --revision "$revision" --baseline-path="$baseline_path"
```

Both file paths are repository-relative. Use the prior path for the baseline if the record moved.
Use `--option=value` for a path beginning with `--`.
When the revision or baseline path is unknown, omit both flags and retain the unavailable recovery
finding while checking incoming references. Read examined and unavailable scope, each incoming
occurrence and its recorded dependent state, and the separate recovery result. A matching final file
can coexist with a live dependent. Preserve the record while a live reference or required recovery
evidence remains unresolved.

A Planning working artifact linked from the record being closed, such as an ingestion record,
follows that record. Never pass it as `--record` to retirement preflight; check it alongside its
owning record. Find referrers by searching the Planning bundle text for the artifact's file name,
and the repository text as well for an owner-chosen location; resolve each match against the linking
file's directory, since links are usually relative. Every referrer must be the owning record or a
record retiring with it. Do not rely on `okf backlinks` or `okf links` for an artifact; their
reports for non-concept files depend on the link form and bundle selection, so an empty report is
not evidence. Before removal, confirm its final content is recoverable at the retained revision with
the direct-recovery steps against the artifact path. The role whose write scope covers the owning
record, normally the Planner, removes it in the same change; leave no replacement archive.

Backlink coverage is limited to the selected Planning bundle. Check authored navigation and reliance
expressed in prose separately. Search other registered bundles explicitly with native OKF when they
can hold relevant consumers. The Librarian determines actual reliance and reconciles references. The
preflight supplies evidence for the removal decision under the existing authority.

If the Centimane command is unavailable, resolve the record to its current concept path with native OKF.
For an issued ID, search the selected bundle by `planning_id` with `--full-scan` and check for a
unique WorkItem or Increment.

```sh
okf --bundle-id "$planning_bundle" backlinks "$current_concept_path" --details --full-scan --json
```

Check examination and delivery coverage. Add `--scope-bundle` for each other relevant bundle.
Check each structured dependent's current state in its source record. A complete empty report
applies to the examined scope.

For direct recovery, run Git from the selected worktree. Use `--no-replace-objects` and set
`GIT_NO_LAZY_FETCH=1`. Use `git rev-parse --verify "$revision^{commit}"` and confirm the returned
full commit ID. Use `git ls-tree -z` at that commit with the literal repository-relative
baseline path and require a regular file mode. Read the selected raw blob with `git cat-file blob`
and compare its bytes with the designated current regular file after the read succeeds. Check the
current file and its path components for symlinks. Retain the reason if the revision, path or
regular-file bytes are unavailable.

Before removing a WorkItem or Increment, check that its issued Planning ID is recoverable with
its final record. Refer to retired work using that record's exact Git revision and path. In a plan
using Add, confirm that `/identity-reservations` covers each issued ID or reconcile missing or
incomplete coverage before removal. For a WorkItem or child Increment retired while its milestone
continues, keep its reservation entries until the milestone itself retires.

If a record still holds a lasting decision or reusable implementation detail, route it through Sync
and preserve the record until its maintained owner carries the needed fact. Confirm that remaining
contributors can reach the updated definition without the retired brief.

The Librarian identifies eligible record, link, navigation and reservation edits. On full
milestone retirement, assess `/identity-reservations` for its retired Increment and any of its
child Increments already retired or retiring with it. Establish actual milestone membership from
the current records or the final records recovered by exact Git revision and path. Identify each
exact issued Increment ID and check that no surviving Increment uses it. Check all surviving
WorkItems in the selected bundle, including items moved to a different owner. Compare the original
creation prefix in each WorkItem ID (the part before its final hyphen and counter) with the exact
retired ID. If neither a surviving
Increment nor a surviving WorkItem uses that ID or prefix, propose removing the exact ID from
`increment_ids` and its matching `owner` row from `work_item_counters`, if present. Preserve both
entries when either kind of surviving record uses them. Preserve unrelated and live entries and
keep both arrays, using `[]` when an array becomes empty. Retain entries when retirement
or coverage is unresolved. If a surviving record later retires, revisit its retained reservation in
an authorized reconciliation of the retired milestone. A released ID is available for new issuance.

The authorized Planning writer applies the checked edits to records, links, navigation and
reservations together. The writer includes the reservation edit with removal in the same guarded
native changeset when possible. After an interruption, reread the selected bundle and resolve actual
removal effects before retrying cleanup. Check the resulting reservations, records and references
through native OKF and inspect the Git diff. Report the disposition as removal. Only report
completed work when the work itself was completed.

## Retire a satisfied prerequisite

Use the same prior `change-reconciliation` consultation before retiring a prerequisite.

For each surviving dependent, establish the exact prior `depends_on` edge and the outcome it needed
from the selected prerequisite. Confirm the outcome is satisfied from recoverable evidence before
removing the edge. Describe the prior edge and outcome in the dependent. Preserve the prerequisite's
issued Planning ID and bundle, and use the existing structured evidence conventions for its full
final Git revision and repository-relative path. Use the preflight recovery finding to establish
that the revision and path recover the final record bytes. When retiring a child Increment,
preserve its combined checkpoint outcome and evidence where needed in its surviving parent as a
contribution to the parent checkpoint. Assess the parent checkpoint from its own evidence. Keep
missing, unresolved or live dependencies and their records.

Compare the same dependent before and after reconciliation using the existing Planning tools. Check
that the former edge is absent, the remaining blockers and outcomes are intact, and the retained
evidence explains the change. Assess siblings and other members separately for removal eligibility.
Retire eligible members within the assignment even when their Increment must remain. Ensure
surviving members have a live current owner if their Increment is removed. A satisfied prerequisite
does not establish another member's completion or authorize its removal.

Within the assignment and each writer's authority, reconcile records, references and navigation
using native OKF. Check dependency consistency, validate and lint the affected bundle, and inspect
the Git diff. Preserve live claims, holds and interrupted effects.
