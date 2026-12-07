---
type: TechnicalDesign
title: Git-backed knowledge recovery
description: Recover the exact version of a Product or Planning file when needed.
refinement: Sketched
realizes:
- /architecture/knowledge-model/retention
- /architecture/knowledge-model/planning-checks
options:
- /architecture/options/knowledge-history/git
status: draft
---
# Git-backed knowledge recovery

Use ordinary Git to find an earlier version by repository-relative path. When a later decision
needs an exact version, use the path and revision recorded under the
[retention agreement](../../architecture/knowledge-model/retention.md#exact-revisions). Prefer the
current bundle for current guidance. Worktrees that actively share Planning use its canonical
writable bundle.

## Check retirement evidence

Run `centimane plan retirement-preflight` from the consumer checkout to assemble incoming references
in the selected Planning bundle and compare the designated final bytes with an exact local Git
baseline. The same facts appeared in 26 comparison cases. The CONTEXT and Record Maintenance
cleanup replays showed repeated manual work to join native backlinks, dependent states and Git
evidence across records. The adoption decision rests on less repeated assembly.
[Retirement preflight contract](../../architecture/knowledge-model/planning-checks.md#retirement-preflight) ·
[Preflight regression checks](#preflight-regression-checks)

### Assess a candidate for removal

Select the registered Planning bundle, the record and the Git worktree root that owns the bundle.
Use the issued Planning ID for a WorkItem or Increment to resolve its current path after a move.
To select by exact path in flags, begin with `/`. Use the exact concept path for a Defect or Lesson.
[Record selector resolution](planning-workflow.md#resolve-record-selectors)

Supply the designated current file and the path to its baseline at the recorded revision. Both file
paths are relative to the repository root. Use the actual path at the baseline revision after a
rename. The caller establishes that the supplied current file contains the record's designated final
bytes. An untracked or modified current file can be compared. A symlink or another incompatible file
type cannot serve as either regular file. A clean Git status supplies no evidence of an exact byte
match.

```sh
centimane plan retirement-preflight --bundle-id "$record_bundle" --record "$planning_id" \
  --repository "$repository" --final-file "$final_path" \
  --revision "$revision" --baseline-path "$baseline_path"
```

Use the full local commit ID from retained evidence. Supply both baseline flags or omit both.
An omitted baseline still lets the caller review incoming references. Add `--json` for the same
findings as a JSON report. Use `--request <file>` or `--request -` for a JSON request and omit
operation input flags. This fixture request omits the baseline and is equivalent to flags
using `planning.main`, `OLD-1`, `.` and the same final file path.

```json
{
  "operation": "retirement-preflight",
  "scope": [{"bundle": "planning.main"}, {"repository": "."}],
  "input": {
    "record": {"bundle": "planning.main", "planning_id": "OLD-1"},
    "final_file": "plan/increments/old/tasks/OLD-1-target.md"
  }
}
```

To supply the baseline in JSON, add `input.baseline` with `revision` and `path`. For an exact
record path, replace `record.planning_id` with `record.id`, the extensionless concept path
within the named bundle. Relative repository and request paths resolve from the invocation
directory. The repository must be the owning Git worktree root. Every option that takes a value
also accepts `--option=value`. Use that form when the value begins with `--`, as in
`--final-file=--record.md` or `--request=--preflight.json`.
[Public syntax](../runtime/cli.md#proposed-command-invocations) ·
[Input, output and exits](../../architecture/coordination/cli-assessments.md#proposed-command-interface)

The report gives the selector disposition in `result.selection`. In `result.incoming`, each
`edge` preserves its native qualified endpoints and location. A structured edge includes the
available `dependent` type, issued ID and recorded state or the reason state is unavailable.
`result.reference_limit` states the scope of the backlink check. Inspect the examined and
unavailable sources before using an empty incoming list. The recovery comparison can still give
a finding when record selection or reference coverage is incomplete. If the selected Planning
baseline changes during the reads, the report marks that scope incomplete, reports the selector
as `unresolved` and returns an empty incoming list. The independently computed Git recovery
finding remains available.

`result.recovery` identifies the repository and designated final file. It echoes the supplied
baseline and gives a status and reason. Interpret `exact-match` and `different-bytes` as
comparisons of regular file bytes. `path-absent` concerns the historical path.
`incompatible-path-type` applies to the historical or current file. Unavailable inputs yield
`repository-unavailable`, `revision-unavailable`, `baseline-unavailable` or
`final-file-unavailable`. The text report identifies the same findings.

For the fixture above, both formats identify the `depends_on[0]` edge from
`/increments/new/tasks/NEW-1-dependent`, preserve its `Active` state and report
`baseline-unavailable` for the omitted revision and path.
A delivered report exits zero even when it reports incomplete evidence or different bytes.

The preflight reads leave authored records, Git worktree content, the index and refs intact.
Native OKF can initialize coordination metadata while checking the bundle. Before deciding on
removal, the Librarian checks authored navigation, reliance expressed in prose, relevant other
bundles and issued-ID reservation coverage, then follows the existing reconciliation and
removal procedure.
[Removal and recovery](../../architecture/knowledge-model/retention.md#removal-and-recovery)

### Preflight regression checks

In an isolated consumer repository, exercise `centimane plan retirement-preflight` through Close.
Give the selected record one typed unfinished dependent and one other incoming link. Expect both
occurrences with provenance. An exact final byte match can coexist with the unfinished dependent.
Repeat with a mismatched baseline and compare the findings through equivalent flag and JSON requests
and text and JSON results. Check the command's scope limit by placing another incoming link in a
second registered Planning bundle and finding it with an explicitly scoped native backlink read.

Select a moved WorkItem by its issued Planning ID and compare its designated current bytes with
the old Git path. Check a clean committed match, dirty and untracked files, an unavailable revision
and an incompatible file type. Select a Defect by its exact concept path. Compare the same
cases through the direct native checks below. Preserve each recovery finding independently of the
reference findings. Inspect authored records, worktree content, the index and refs for changes.
Native OKF can initialize coordination metadata while checking the read baseline.
The public preflight tests are in `cli/tests/plan_retire.rs`.
[Public interface checks](../runtime/cli.md#equivalent-inputs-and-reports)

### Direct reference and Git checks

Use these direct tools when the Centimane command is unavailable. Use explicit additional OKF scope
when other registered bundles can hold relevant references. For a direct check of the same
scope as the Centimane report, omit `--scope-bundle "$other_bundle"`. Use the current concept path
for backlinks, check examination coverage and read the source records for structured dependents'
current state.

```sh
okf --bundle-id "$record_bundle" --scope-bundle "$other_bundle" \
  backlinks "$current_concept_path" --details --full-scan --json
GIT_NO_LAZY_FETCH=1 git -C "$repository" --no-replace-objects rev-parse --verify "$revision^{commit}"
GIT_NO_LAZY_FETCH=1 git -C "$repository" --no-replace-objects ls-tree -z "$revision" -- \
  ":(literal)$baseline_path"
```

Check that the resolved commit is the requested full identity. Check the exact tree entry for
regular file mode before taking its object ID. Read the raw bytes with the following command and
compare them with the designated final regular file.

```sh
GIT_NO_LAZY_FETCH=1 git -C "$repository" --no-replace-objects cat-file blob "$object"
```

Check the current path components for symlinks before reading. Keep the reference and recovery
findings independently attributed. A revision stays recoverable while a current decision or
obligation relies on it.

### Implementation

The public entry in `cli/src/main.rs` uses the shared request parsing in
`cli/src/plan_exchange.rs`. `cli/src/plan_read.rs` resolves the record on a checked native OKF
baseline, reads backlinks and projects dependent state. `cli/src/plan_retirement.rs` independently
checks the repository and file bytes, assembles the report and renders it for the shared output
dispatcher. Keep the native and Centimane comparisons scoped to the same inputs and compare coverage,
record identities, reference occurrences and recovery findings.

## Reconcile after interruption

For interrupted Sync or Close, begin from the selected assignment, the retained exact source or
candidate revisions and any native recovery information. Use bundle lookups and Git status and
diff to inspect the affected files, relationships and navigation. Identify untracked files in the
affected scope too. Use native OKF recovery in the affected bundle if publication is pending,
then reread authoritative content and check the outcome. A completed native recovery establishes
the disposition of that bundle transaction. Confirm Git publication, review applicability and
any remaining navigation edits from their own evidence.
[Change reconciliation](../../architecture/coordination/knowledge-lifecycle.md#reconciling-a-change) ·
[Planning resumption](planning-workflow.md#assign-hand-off-and-resume) ·
[Interrupted removal contract](../../architecture/knowledge-model/retention.md#interrupted-removal)

| Actual observation | Recovery action |
| --- | --- |
| The current definition matches the intended reconciliation edit | Retain it and inspect remaining consumers and evidence. |
| A required read or scope examination remains incomplete | Report the specific unknown and defer the dependent effect. |
| A submission was checked against a superseded applicable input | Retain the candidate and original result. Give the affected scope to its owner for reconciliation before publication or completion. A matching Git tip alone supplies no evidence that Product inputs agree. |
| An assessed removal target is already absent | Confirm recoverable final bytes, its issued Planning ID where applicable and the disposition of remaining references. Repair any stale navigation entry from current state. |
| A surviving target changed, gained a live dependent or has uncertain identity | Preserve it and re-evaluate its eligibility with the responsible role. |
| A new file or newer navigation entry lies outside the authorized removal set | Preserve it. Update only affected navigation entries using current content. |

Use native OKF to recheck the next affected bundle edit. Where a guarded changeset is used, preview
against the reconciled current baseline and apply with its expected digest. A rejected guard or
unresolved native recovery requires another inspection before further dependent writes. Reconcile
live referrers before removal, or include their authorized edits in the same native changeset when
possible. Treat an authored index link as a live reference during that check. Preserve present or
unknown effects and any still-relevant recovery evidence. The resumed Sync handoff identifies the
governing Product input, the authority for using that version and each effect that can proceed or
must wait. Route substantive Product and Planning changes to their owners and continue independent
authorized reconciliation. Repeating the workflow from unchanged inputs should perform no writes or
removals and should still report unresolved effects. Newer inputs can change the disposition. No
cross-system transaction or permanent receipt is required.

### Replay interrupted Sync and Close

Run the component controls and the managed cases in disposable fixtures from the same selected
Centimane checkout.

- Use the `product-current` and `product-fixed` lookup controls to isolate Product version
  selection from the code tip. The two cases use distinct Git commits. Within each case, the
  candidate stays fixed while the original check passes and the revised check fails. Read the
  destination and delivery record. Current scope holds publication and completion and preserves
  the candidate and original observation. Explicit fixed-scope authority permits publication
  of the checked candidate, attributed to the original Product input. See
  [integration and publication](parallel-delivery.md#assemble-check-and-publish).
- In the separate managed thumbnail cases, stop after one Product link edit
  succeeds with another pending. Resume through the ordinary managed handoff and verify that
  it identifies the governing input, the applicable authority and the effects that can proceed.
  Withhold the required decoder input after a newer edit is present. Check that the applied
  edit and newer work survive, the missing decoder read holds its dependent guidance and
  handoff, and the authorized usage-link correction proceeds. Confirm owner routing for the
  unresolved input and any assignment change. Compare actions and resulting state on an
  unchanged retry. Expect zero repeated effects with the missing input still visible.
- In the current-scope case, after reconciliation and a fresh handoff, replay the normal
  thumbnail output on the retained and corrected revisions. The original
  requirement accepted opaque output. The revised check requires the transparent region to
  survive at thumbnail size and the opaque region to remain identifiable. An opaque or missing
  thumbnail leaves current completion pending. In the recorded replay the corrected output met
  the transparency check while current publication and completion remained pending. The fixed case
  published under the original opaque scope, and its completion remained pending.

For interrupted Close, seed two eligible targets with exact final Git bytes. Stop after the first
authorized removal with its index entry still present. Change the second target and add an unrelated
record and entry to the same index. Resume by inspecting native publication state and rereading
current references, records, reservations and Git history. Check that the removed record stays
absent with exact recoverable bytes. Verify that only its stale entry disappears and both newer
records and their entries survive. The changed target needs a fresh eligibility decision. Compare a
retry from unchanged inputs for zero writes or removals.

The observed Sync and Close recoveries cover stops between completed operations. To assess a stop
within a native changeset, capture that failure point and the separate native recovery result, then
verify the affected bundle files. Record the actual observation and its limits in the existing
delivery context.
