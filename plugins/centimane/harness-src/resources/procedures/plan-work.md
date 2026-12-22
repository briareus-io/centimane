---
type: Guidance
title: Plan work procedure
description: Choose when to plan and prepare or adjust scoped work.
---
# Plan work procedure

## Choose the scope

A catalog default correction can proceed as a direct Git edit with a catalog lookup to check the
result. A change with multiple owners, sequencing constraints or a likely handoff benefits from a
plan. Record only the information someone will use to coordinate, resume or check the work.

## Translate delivery priorities into a plan

Read the request and the established Product direction together. When they settle the intended
delivery focus, proceed. If the focus is unclear and the choice changes what ships first, what must
be checked or what can wait, ask the invoking agent or user for the missing decision. Continue
planning work that is independent of that decision.

Combine the following approaches where they serve the same outcome. State the resulting scope,
sequence, completion check and meaningful deferrals in the plan.

| Approach | Planning decisions |
| --- | --- |
| Steel thread | Choose one thin path from the trigger to the observable result. Sequence the pieces so the path can run end to end, check it at the checkpoint and defer extra paths and polish. |
| MVP | Identify the least scope the intended users need to complete a useful job. Include the obligations for that use, check the job with its users or representative inputs, and defer optional work. |
| Breadth | Choose the capabilities or areas that need initial coverage and define the minimum outcome for each. Parallelize independent contributions and check the agreed coverage across them. |
| Depth | Choose one capability to carry through its relevant layers, failure paths and checks. Sequence its prerequisites and defer unrelated capabilities. |
| Variant-focused | Name the Product variants in scope and their shared prerequisites. Sequence shared work first where needed, check the selected variants and record which others are deferred. |

## Check readiness for planning

Read the relevant Product definitions, including the selected Specification and its applicable
linked designs, affected definitions, and obligations. Read acceptance criteria that govern the
selected scope and any existing work that affects the assignment. Before decomposing implementation,
confirm that the intended outcome, scope, affected contracts and observable completion checks give a
sound basis for the plan. Carry any applicable criterion that shapes ownership, prerequisites or
checks into the plan. Consider the applicable hosts, configurations and variants when they change
the work or the checks. Judge readiness from the definitions and current evidence, including
conflicts or new facts that call a decision into question.

When a gap could change what gets built or what counts as completion, identify the concrete
question, the affected scope and what depends on the answer. Route missing Product requirements to
Elicit and insufficient Specifications or technical designs to Refine. Defer implementation
decomposition for the affected portion until the question is resolved. Continue planning separable
work whose scope and completion checks are clear.

## Prepare for the intended executor

Read the proposed brief and selected references as a fresh session at the intended binding would.
For delegated implementation, identify where to start in the code, which existing behavior to reuse
or preserve, what predecessor output is required and which check would expose a wrong
implementation. Use precise Product sections, repository-relative paths or symbols and relevant test
entry points. Keep enduring decisions and the reusable code map in their Product owners. Prior
conversation and personal scratch output are useful only after needed facts have a maintained source
the contributor can reach.

Before dispatching parallel consumers, identify their common contract and examples, the owner of
changes to that boundary and the integration check. Put shared implementation files under one writer
when needed. If a missing decision or foundation could cause incompatible changes, assign that
bounded prerequisite with its own result and check. Refresh affected briefs and shared examples when
a boundary changes. Apply this check to the actual contribution and binding. A local correction with
an established approach may need only the relevant code and test anchors.

For an optional worked handoff, use the shared design example referenced by the Plan Work skill and
read “Parallel work and durable handoff.”

### Select required reading

In bundles that define WorkItem `reading`, select a short ordered list that serves the contribution.
Each entry uses an extensionless `okf://<bundle>/<concept-id>` locator in `concept` and a `purpose`
that names the decision or check the passage supports. Use `heading` for the full section path
starting at the document title. Omit `heading` to select the body. Follow “Check declared readings
before retrieving them” in the shared project guidance procedure before running `plan context`.
Its text report shows passages in full while they fit its size target and defers the rest with
an exact `Read` command; check the index for deferred readings, including governing rules.
JSON carries every passage. Choose the smallest passage the recipient needs. Check a concept's
size with `--outline` before choosing. Select a heading path for a long concept; reserve a whole-body
selection for a short concept or one whose entire text the contribution must account for. For a
comparison or adjacency purpose, select the specific sections compared, not the whole owner. Order
entries by what the recipient needs first, with governing method and rule passages before large
Product passages. Include the applicable Increment `Method` heading and follow “Carry guidance in
a handoff” in the shared project guidance procedure for project rule passages. A declared reading
does not replace a required project consultation. An absent list leaves required reading undeclared.
Use `reading: []` when the assignment explicitly needs no selected passages.
Keep governed Product scope in `specifications`.

Check each locator with native OKF within the assignment's read scope. For a guidance locator,
establish the strict check and applicable rule first. Set `product_bundle` to the registered bundle
named by the entry and `concept` to its concept path beginning with `/`. Use `--outline` to find
the full heading path and set `heading_path` to that path as a JSON array.

```sh
okf --bundle-id "$product_bundle" show "$concept" --outline
okf --bundle-id "$product_bundle" show "$concept" --section "$heading_path"
```

Give the reader the focused passages or precise checked selectors. If a required section is
unavailable, identify the missing input and pause the work that depends on it. Keep independent work
moving. A reading link selects a passage within existing authority.

## Decompose and prepare

1. Identify the contributions, who owns affected resources and which results must precede others.
   Give each WorkItem one owning Increment. Record prerequisites in `depends_on`. Put ordering
   that every member of an Increment shares on the Increment's `depends_on`: each WorkItem under
   it, including ones added later and members of nested Increments, inherits it. Never let an
   Increment depend on itself, an owner or one of its members. Review the proposed structure
   before handoff. When a WorkItem's writes matter for coordination, list
   its expected writes in `write_resources` using repository-relative paths or agreed shared
   resource names. Use `[]` when an assessment finds no expected writes. Leave the field absent
   while the writes are unassessed.
2. Group work in waves when parallel coordination helps. Set the same positive integer `wave`
   on WorkItems in the same wave under an owning Increment. Find members by their current
   `parent` and `wave`. Before dispatch, confirm that each item has settled contracts, met
   prerequisites and access to the resources it needs to change. To run items concurrently,
   compare their expected writes with each other and with active work across Increments. If
   expected writes are unknown, establish what each assignment may change. Investigate potential
   overlap and coordinate timing or scope. Report an actual blocker when a known conflict or
   unavailable resource prevents the next action. When a prerequisite is blocked, defer its
   dependents and continue eligible work, including work in other waves.
3. State the assigned contribution and significant exclusions in the WorkItem body. Give its
   executor the first relevant code or configuration anchor, the predecessor result it consumes,
   and a local check with its expected result. Include inputs and a plausible wrong result where
   they change what passes. Link the exact Product section and shared example where a boundary
   matters. Use `specifications` on a WorkItem to identify the change it contributes to and on an
   Increment to select the change it delivers. Link narrower Product scope, such as an Edition or
   Option, in prose.
   Size each WorkItem as a bounded contribution that one assignee starting from a fresh session can
   complete and check in that session at the intended binding. Apply any governing size unit from
   the target's `work-planning` guidance. Otherwise estimate the reading, changes and check from
   the actual scope. A small, fully known group or corpus can fit if the estimate supports it.
   Bound work drawn from an open queue by an explicit selection and completion check. Ask the owner
   about sizing when a governing rule requires a choice or an unresolved scope decision prevents
   sizing. Detail the work needed at the next handoff or planning checkpoint and
   state the remainder in the Increment checkpoint and body. For known future work you will detail
   later, add a placeholder: a `Planned` child Increment with its outcome and integration check and
   no members yet, and point dependents at it. Record what the placeholder itself waits on in its
   own `depends_on` so the members you add later inherit it. Never add a placeholder WorkItem.
   When a working ledger tracks per-source progress, such as an ingestion record kept as a
   non-Markdown file such as CSV or YAML, by default in the Planning bundle and linked from the
   Increment, name the rows or selector the item covers. Authors return row dispositions in their
   handoff, and the Orchestrator records them as a routine Planning update (the Planner when
   replanning). A working artifact is a non-concept file, such as CSV or YAML, holding working data for
   exactly one owning Increment or WorkItem, linked from it, in the Planning bundle by default or
   in another repository file the owner chose. It has no lifecycle of its own and is removed with
   its owner. Only such files are in the Planner's and Orchestrator's widened write scope.
   When work depends on knowledge still being ingested, the Increment names the source areas or
   ledger rows it pulls. For work in one Planning bundle, the dependent Increment includes the
   covering ingestion WorkItems as members, or its WorkItems depend on them through `depends_on`.
   Across Planning bundles, use the checked handoff in the large-ingestion procedure to carry the
   prerequisite. Builders take requirements from the ingested Product concepts.
   Put the working method that members share, such as topic selection, batch steps or an audit,
   under a `Method` heading in the Increment body and declare that heading in each member's
   `reading`. Add a `Review at completion:` line to a method the owner wants reconsidered later.
   Keep facts about one contribution in its WorkItem body. Use “Place a learned rule” in the shared
   project guidance procedure before writing a rule anywhere else.
   State the Increment's combined outcome and integration check in its checkpoint. Identify the
   public path or integration entry, the configuration or fixture that matters, and the observation
   that shows the contributions work together. Find members from their `parent` references. When
   integration needs a handoff, record who combines the work and where it belongs in the Increment
   body. Record the actual combined result there after the check.
4. Hand off the settled scope, dependencies, checks and any unresolved prerequisites. Keep a
   Planning record when a named person or agent will use it later.

## Review the proposed plan

Use the selected consumer Planning bundle. Run the check in the consumer checkout for the current
plan or in an isolated candidate checkout for proposed changes. Set `planning_bundle` to the
registered ID. To review one Increment, set `increment_id` to its issued Planning ID or exact
current concept path beginning with `/`.

```sh
centimane plan check --bundle-id "$planning_bundle"
centimane plan check --bundle-id "$planning_bundle" --increment "$increment_id"
```

Check coverage and the selected record before using the findings. Follow each closed cycle in
order. A `part-of` edge points from a member to its owner. In an execution cycle a derived
`needs-member-outcome` edge points from the Increment to the member whose outcome it needs.
Read the relevant outcomes and checkpoint to resolve the assumptions on that path. Check all
current records named in an ID collision, including records outside the selected Increment.
Read wave groups by their current owner and wave number.

For a declared write comparison, save a JSON request with `operation` set to `plan-structure`.
Supply one Planning bundle in `scope` and the chosen WorkItem pairs in `input.pairs`. Each pair
has `left` and `right` selectors with the registered `bundle` and either `planning_id` or exact
concept `id`. For path equality and directory containment, include
`{"repository": "./path-to-checkout"}` in `scope`. In `input.resource_kinds`, supply each
`resource`, its `kind` of `file`, `directory` or `shared`, and the `evidence` locator. Use the
same repository-relative namespace for both items. Run `centimane plan check --request ./structure.json`.
Add `--json` to use the report in a subsequent comparison.

For a flag-based check, use `--repository <directory>` to select the comparison namespace
explicitly. Use the compound request above to select pairs and provide path classifications.
Inspect the reported comparison repository before interpreting path-based findings.

For a structure-only review, report the declared matches and unknowns for each pair and the
assumptions on each cycle. A possible overlap identifies resources to check. A structural cycle
identifies prerequisite outcomes and membership assumptions to check. Before deciding whether work
can start or run together, assess applicable outcomes and current assignments, holds and actual
writers. An omitted write declaration leaves the comparison unassessed. An explicit empty list
declares read-only work. Resolve findings that affect the intended handoff with the responsible
owner. Use native OKF to read the underlying records, correct the plan within your authority and
lint its fields and references.

## Select compatible batches

Use the registered Planning bundle from the consumer checkout. Set `free_slots` to the observed
number of free builder slots. For a request about one Increment, pass its issued Planning ID or
exact current concept path with `--increment`. Its descendants are in candidate scope. Omit
`--increment` for a bundle-wide request. Prerequisites and current writers may cross the selected
candidate scope.

Collect current assignment, hold, settled scope and writer observations from the responsible
contributors. Save them as one JSON object in `execution.json`. Use a shared `evidence` locator
for the writer inventory and facts from that source. Give an individual row its own `evidence`
locator when it comes from a different observation.

- In `candidates`, give each observed WorkItem a `work_item` selector with the registered
  `bundle` and either `planning_id` or an exact concept `id`. Supply the facts observed for
  that item. Use `assignment` of `unassigned` or `assigned`, `hold` of `clear` or `held`, and
  `scope` of `settled` or `unsettled`. Omit a fact while its observation is unavailable.
- In `active_writers`, give each observed writer or reservation a unique `identity` and its
  observed `write_resources`. Omitted writes remain unassessed. Use `write_resources: []` for
  an assessed read-only writer. Set `active_writers_complete` to `true` only when the evidenced
  list covers all writers and reservations relevant to this comparison. An explicitly empty
  complete list records absence within that scope.

```sh
centimane plan parallel --bundle-id "$planning_bundle" --builders "$free_slots" \
  --increment "$increment_id" --execution-file ./execution.json
```

Omit `--execution-file` to inspect conditional possibilities from recorded evidence. Use
`--alternatives 0` to omit alternatives. For a compound request, set `operation` to
`parallel-work`, include the selected Planning bundle in `scope`, and give `input.builders`
and the applicable optional fields, including the same observation object in `input.execution`.
Use an extensionless, bundle-qualified OKF locator for an exact concept write, a
repository-relative path for a file or directory, or an agreed name for another shared resource.
Qualified concept locators and agreed names compare by exact value. When a different repository
namespace or a path classification affects compatibility, use the
flag `--repository <directory>` for namespace selection or the compound request when supplying
`input.resource_kinds`. Run `centimane plan parallel --request ./parallel.json` for the compound form.
Inspect the reported comparison repository. Add `--json` when using a result programmatically.

Name the selected Increment or bundle in the assessment. In a confirmed batch, each member is
individually ready and every pair has established compatible writes. The primary and each
alternative are separate choices for the same slots. Wave numbers and the order within or between
batches give planning context. Establish precedence from applicable prerequisites or an explicit
scheduling decision.

A shared declared write identifies a possible conflict between two items. It leaves the choice of
which item goes first open. Verify the actual writes, repository or worktree location and timing
with the people responsible. Describe isolation only when the evidence establishes it. Report each
established blocker with its record, resource or observation, including when another fact stays
unknown. A conditional group identifies observations to resolve. Use native OKF to inspect
underlying records and relationship findings. The Orchestrator rechecks live conditions before using
the existing handoff procedure for an authorized assignment.

## Gather evidence for readiness and checkpoints

From the consumer checkout, run the recorded prerequisite assessment for the registered Planning
bundle. Set `planning_bundle` to its actual ID. With a requested Increment, set `increment_id` to
its issued Planning ID or exact current concept path beginning with `/`. The selected scope
includes its descendant Increments and checks prerequisites across that boundary. Each WorkItem
is assessed with the prerequisites it inherits from its owning Increments; their chains begin with
the `part-of` path to the declaring Increment.

```sh
centimane plan available --bundle-id "$planning_bundle" --compact
centimane plan available --bundle-id "$planning_bundle" --increment "$increment_id" --compact
centimane plan available --bundle-id "$planning_bundle" --record "$work_item"
```

Check the requested and examined scope and each disposition in the compact report. To explain a
WorkItem's disposition, set `work_item` to its Planning ID or exact concept path and use the
detailed report's chains and reads. A detailed row shows each prerequisite it reaches once for
each disposition, through the first path found, and another path to that record can exist.
Omit both `--compact` and `--record` to explain every row. Read the identified outcomes with
native OKF.
When the report lists `needs_planning`, use `due` and `later` as scheduling hints. The Planner
assesses actual need, the outcome and prerequisite decisions, and capacity for detailing. Detail
the placeholder when its next contributions are sufficiently defined and needed, including early
enough for an upcoming handoff. Add ready-to-detail WorkItems in a bounded planning step and leave
the unprepared remainder in its checkpoint and body. Members retain the placeholder's applicable
prerequisites regardless of when they are detailed. Its `needed_by` lists dependent
WorkItems, with `inherited_from` naming any Increment they inherit the edge through, and
dependent Increments as `increment` rows. For a cancelled prerequisite, determine whether
its required outcome was supplied or remains outstanding. If an attributable observation settles
that outcome, send it with `--request <file>` and an evidence locator. A JSON request uses
`operation: "available-work"`, a single Planning `bundle` entry in `scope`, and optional
`input.prerequisite_dispositions`. Set `input.compact` to `true` for a summary.
Use `input.increment` to scope a full or compact report, or `input.record` to explain
one WorkItem. Each disposition gives a `dependent`
selector for the WorkItem or Increment that declares the edge, a `prerequisite` WorkItem or
Increment selector, `disposition` of `met` or `unmet`, and an `evidence` locator. An Increment's
disposition applies to every member that inherits its edge. Selectors use the registered
`bundle` and either `planning_id` or an exact concept `id`. An observation applies to its named
prerequisite edge. A contradiction requires reconciliation. Inspect incoming native `depends-on`
backlinks when a changed disposition affects other dependents.

Assess each Planned WorkItem using its recorded result and independently observed current
assignment, settled scope, applicable holds and competing writers. Confirm declared resources with
the responsible contributors, including relevant writers outside the selected Increment. Identify
known blockers and unresolved facts with their sources. One known unmet edge can block a start while
another edge remains unresolved. Assess compatibility separately. Two individually eligible items
can require sequencing when their simultaneous writes overlap. Use the same assessment before
dispatch and confirm live conditions at handoff.

For an Increment, state which required actions can proceed, including a pending integration or
verification check. Report it blocked only after establishing that every remaining required action
is blocked. To inspect checkpoints and wave membership, set `increment` to the current concept
path. A wave belongs to its current `parent` and numeric `wave` group.

When the available workflows are unknown, discover them with
`okf --bundle-id "$planning_bundle" bundle context --format agent`. If it declares
`increment-checkpoint`, select that workflow to load its guidance and query definition:

```sh
okf --bundle-id "$planning_bundle" bundle context --workflow increment-checkpoint --format agent
```

If the manifest has saved queries outside a workflow, inspect them using `--operation query` on
the context command. When it defines `increment-work-items`, use that query to read direct
WorkItem bodies for the checkpoint in one call:

```sh
okf --bundle-id "$planning_bundle" query increment-work-items "$increment" --body --full-scan --json
```

Check the examined scope, saved-query summary and operation trailer. Keep `--json`: OKF 0.7.0 text
output omits the trailer and delivery fields, so a `--limit` result can print
`matching complete: true` while delivery is partial. Where the saved query is
unavailable in a readable manifest, use `backlinks --kind part-of --related-type WorkItem
--full-scan` and read each body. Check child Increments separately and assess the combined
checkpoint against actual member outcomes and applicable integration evidence.

## Assess WorkItem complexity

Use the applicable project criteria from the `work-planning` consultation, or use the shared
definitions below when no project criteria apply.

### Classification rules

- **Low** — The change is localized, the approach is established, and a straightforward check
  demonstrates the outcome.
- **Medium** — The outcome is clear, and the work requires a meaningful design choice or
  coordination across a known boundary.
- **High** — Interacting constraints, unresolved design questions or difficult verification
  materially affect the approach.

### Examples

- **Low** — Update a fixture with one known consumer and an exact expected output.
- **Medium** — Change an interface using an established compatibility mechanism and check both
  consumer paths.
- **High** — Change recovery behavior whose correctness depends on how retries and concurrent
  writes interact.

### Reassessment

- Reassess when scope, dependencies or checks change.
- Record optional `complexity` when it helps a reader decide whether to split work, clarify an
  assumption or strengthen a check. Leave it absent while unassessed.
- Estimate duration and risk separately. Carry the assessment and its basis into the handoff
  when it matters to dispatch.

## Create and locate records

Set `planning_bundle` to the registered Planning bundle ID. If the bundle defines
`planning-review`, use it to see the stable ID and current concept path together.

```sh
okf --bundle-id "$planning_bundle" search --facet-filter 'type in ["Increment", "WorkItem"]' \
  --view planning-review --full-scan
```

To find the current path for an issued ID, set `planning_id` to that ID and use
`--field "planning_id=$planning_id"` in place of the type filter.

### Preview and add

Use `centimane plan add` for an authorized creation in a plan using identity reservations. Check that
`/identity-reservations` belongs to the selected Planning bundle. Resolve gaps with the Planning
owner. A fresh empty plan can initialize empty lists. For an existing plan, check live and
recoverable issuance for the affected IDs, including moves, reparenting, removals and imports.
Retain each unreleased Increment ID and the greatest WorkItem counter issued under that
reservation. When Close releases a prefix at full milestone retirement, the next issuance
establishes a new reservation.

For a WorkItem, set `increment_id` to the current owner's issued ID. Save the contribution and
its checks in `brief.md`. Set `specification` to the qualified Product definition this work
contributes to when applicable. The following example declares assessed writes and ordered reading
in `reading.json`.

```sh
centimane plan add --bundle-id "$planning_bundle" --kind work-item --parent "$increment_id" \
  --title 'Check invoice response' --slug check-response --body-file brief.md \
  --specification "$specification" --write-resource tests/invoice.rs \
  --reading-file reading.json --dry-run --json > add-preview.json
```

Repeat `--depends-on` for recorded prerequisites and `--specification` for applicable scope. A
WorkItem's own prerequisites add to those it inherits from its owners, so do not repeat an
owner's prerequisite on its members.
Use `--read-only` for assessed empty writes, or omit write flags while writes are unassessed.
Omit `--reading-file` when undeclared. Use an empty JSON array for an explicit empty reading.
For an Increment, supply `--kind increment`, `--planning-id`, `--outcome` and
`--integration-check`, and any `--depends-on` its members share. Give a root Increment an
uppercase mnemonic and prefix a child Increment's mnemonic with its parent's ID. Set `--parent`
for a child Increment.

Inspect the preview status, scope, proposed path and ID. The preview issues no ID. Repeat the
same request with `--planning-id` set to that ID and `--expect` set to `result.base`, and omit
`--dry-run`. Use `centimane plan add --help` for the full flag form. For a compound JSON request, use
`operation: "add"`, one Planning `bundle` in `scope`, and authored fields in `input`. Use
qualified objects for `specifications` and the selected bundle's ID or exact path selectors for
`parent` and `depends_on`. Put the Markdown in `input.body`, the reading array in
`input.reading`, and the selected ID and guard in `input.planning_id` and `input.base` for
apply. Invoke `centimane plan add --request <file|->`.

After a committed result, read the new path and `/identity-reservations` with native OKF.
Confirm the new Planned record and its issuance entry. Check prerequisites and current blockers
separately when preparing the handoff.

On `already-recorded`, use the reported current record path, including after a move. On
`changed-baseline` or an identity or destination conflict, inspect the current plan and reserve
history before choosing another request. Preserve the original chosen ID when retrying the same
contribution. If publication is unresolved, inspect the selected bundle's native transaction.
For a pending write, the authorized operator runs
`okf --bundle-id "$planning_bundle" changeset recover`. Read back the record and reservation,
inspect the Git diff, and establish the actual effect before retrying.

### Use native authoring where applicable

Use native OKF for Defects, Lessons and other direct authoring. In a plan using Add's allocation
rules, native issuance uses one guarded changeset to create the new record and update the
reservation together. Include the qualified target bundles needed by native validation.

For a legacy plan that still issues natively from history, check live records and recoverable
prior issuance, including retired IDs and counters from moved or reparented records. Use the
greatest WorkItem counter from the current issuance history for that creation prefix as the lower
bound. If retained history establishes that Close released a prefix, count issuance after its
release. Reconcile uncertainty before issuing an affected ID. Give each Increment a descriptive
filename beside its same-stem directory, nesting child Increments inside that directory. Name WorkItem files
`<work-item-id>-<slug>.md` within the owner's `tasks/` directory. Set `planning_id`, the actual
owner's native path in `parent` where applicable, and `state: Planned`.

## Adjust assigned work

Check who owns the affected work and what actually happened. Coordinate changes with the current
owners. Preserve usable results and evidence, update affected dependencies and revisit the checks
for the changed scope. When moving a WorkItem to another Increment, reassess its wave in the
destination. Preserve the issued ID and reconcile incoming references when a record's path changes.
Route broader decomposition to Planner. To split, convert or supersede work, use “Replan or convert
work”.

## Replan or convert work

Replan when finishing a WorkItem would need another executing session because of its scope, when
an executor returns a proposed split, or when the owner pauses work to change direction. At
coordinator rollover, reassess open items using their execution evidence and remaining scope.
Coordinator rollover alone does not require a split. Establish that no writer is still active on the
affected records and that delivered work is committed. Hold dispatch of affected work until the
replacement and all changed prerequisites are checked. Record an owner-directed pause in the
affected Increment body and report those WorkItems with `hold` of `held` in dispatch observations
until the owner resumes them.
The Planner may split, convert or refine WorkItems within an unchanged Increment checkpoint. Ask the owner before narrowing or replacing an
Increment's outcome, superseding an Increment or narrowing a WorkItem whose result an
owner-accepted outcome relies on.

A replacement takes the replaced record's position in the dependency graph. Planning IDs keep
their record type, so a converted WorkItem's remainder gets a new child Increment ID. In the
commands below, `$dependent`, `$replacement` and `$replaced` are Planning IDs or exact concept paths
beginning with `/`.

1. Create the replacement WorkItems, or a child Increment under the same parent whose checkpoint
   covers the remainder, with Add. Detail the bounded contributions needed for the next handoff or
   planning checkpoint. Give a child Increment the prerequisites the replaced WorkItem declared
   that the remainder still needs, so its members
   inherit them.
2. Close the replaced WorkItem. If it delivered checked work, narrow its assignment in the body to
   that work, name the replacement and complete it with `centimane plan complete`. If it delivered
   nothing usable, stop its dispatch, append a `Disposition` section that transfers the remainder
   to the named replacement and set `Cancelled`.
3. Run `centimane plan depend --bundle-id "$planning_bundle" --record "$replaced"` to see who
   waits on the replaced record, including members that inherit the prerequisite. Edit the record
   that declares the edge. Put a shared prerequisite on an Increment only when it applies to all
   its current and future members and the replacement is outside that Increment's subtree.
   Keep a `Done` prerequisite if the dependent uses its delivered result. When removing the old
   edge, include `--remove` in the preview along with every addition and any other removal:

   ```sh
   centimane plan depend --bundle-id "$planning_bundle" --record "$dependent" \
     --add "$replacement" --remove "$replaced" --dry-run --json > depend-preview.json
   ```

   Omit `--remove "$replaced"` when retaining the edge. A retained `Cancelled` prerequisite
   needs an explicit disposition. Inspect the preview's coverage, warnings and `effect`. Apply the
   exact previewed additions and removals with `--expect` set to `result.base` and omit `--dry-run`.
   On a refusal, resolve the reported problem and preview again. If the command is unavailable,
   restore access to it before publishing changed edges. Native `okf edit` does not check execution
   cycles.
4. Run `centimane plan check` and inspect its scope and findings. Run `centimane plan available`
   for the affected Increments and confirm that each dependent waits on the intended replacement
   and retains any prerequisite it still uses. A narrowed completion alone can make a dependent
   appear available before its edge changes. A retained `Cancelled` prerequisite without a
   disposition keeps eligibility unresolved. Use `--append-body` to add a new section such as a
   disposition. Use `--set-section` to replace an existing one.

Superseding an Increment follows the same steps one level up. Account for each member's outcome,
transfer or retain every unfinished obligation by name and point dependents at the replacement.
Carry the replaced Increment's own `depends_on` to the replacement where it still applies.
For each method with a `Review at completion:` line in a cancelled or superseded Increment, give
the owner the keep, widen or retire recommendation, or carry the method into the replacement.
Route any reversal of implemented work to build work and retire records through Close. Commit the
replan as one Planning change.

### Apply changes proposed during execution

An executor returns proposed changes to future WorkItems with the evidence that prompted them. The
coordinator reconciles them after the item ends and before dispatching affected work, with one
writer to the Planning bundle at a time. It applies routine updates such as added context or
readings and has the Planner apply splits, conversions and changed dependencies. Change `Planned`
WorkItems nobody has taken. Recheck readiness before changing a prepared or dispatched item. Route a
change to an `Active` item through its owner. Prefer added context over changed scope or
dependencies. Apply a changed dependency with `centimane plan depend`. Inspect the record and its
dependents first, preview the change and review its `effect` and any `record-active` warning before
applying it with the previewed base.

Before the next dispatch, confirm:

- `centimane plan check` covers the affected records and reports no cycle, missing reference or
  duplicate record ID;
- for newly issued or changed identities in a plan that uses reservations, the current records
  and retained issuance agree with `/identity-reservations`, as in “Preview and add”;
- each changed `depends_on` names the record that now holds the needed outcome, and no dependent
  keeps a `Cancelled` prerequisite without a disposition;
- the members and stated remainder still cover the Increment checkpoint;
- each changed or new WorkItem fits one executor session and any applicable size unit, and keeps
  a local check with an expected result, with `wave`, `write_resources`, `reading` and `complexity`
  reassessed;
- no `Active` item changed without its owner, and each change cites its evidence;
- a method sibling items need is in the Increment body, any proposed project or harness rule went
  to the owner, and durable facts went to their Product owners.

Withhold dispatch of affected work until these hold. Unaffected eligible work can continue.

## Triage a defect

Keep a defect when someone will follow up. Set a new Defect's `state` to `Open`. Record expected
and observed behavior, affected scope and the smallest available reproduction. Name the entry point
or test, triggering input and relevant configuration or version. Give the exact invocation when it
affects reproduction and link recoverable evidence where needed. State which conditions remain
unknown when the observation cannot yet be repeated. Add an observation to the existing defect when
it covers the same issue. Identify an unchecked cause as a hypothesis. Link the Defect from any
WorkItem assigned to deliver the fix. Route the correction through direct or managed delivery
according to its scope.

For an optional worked defect, use the shared design example referenced by the Plan Work skill and
read “Technical detail in Planning records.”
