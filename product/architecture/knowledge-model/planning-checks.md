---
type: Contract
title: Planning checks
description: Read-only structural findings, attributed Product paths and retirement evidence.
refinement: Sketched
depends_on:
- /architecture/coordination/cli-assessments
- /architecture/knowledge-model/planning-model
- /architecture/knowledge-model/planning-identity
- /architecture/knowledge-model/retention
- /architecture/coordination/knowledge-lifecycle
status: draft
---
# Planning checks

These read-only checks serve the Planner and Orchestrator when reviewing a plan, Sync when
reconciling changed scope, and the Librarian when considering record removal. The caller selects the
canonical Planning bundle for the request. An operation derives additional knowledge from exact
qualified references relevant to its check. A caller can select a WorkItem or Increment by its
issued Planning ID or by its exact
bundle-qualified OKF path. Other record types use exact OKF paths. Keep selection coverage distinct
from traversal coverage. Preserve the Planning ID where it exists and the actual bundle-qualified
concept identity in findings so callers can recognize moves and follow relationships.
[Planning identity](planning-identity.md#selection-by-planning-id) ·
[CLI selectors](../coordination/cli-assessments.md#planning-record-selectors)

Apply the common request, coverage and read-only effects contract. Attribute each finding to
the records, edges or file evidence that produced it.
[CLI assessments](../coordination/cli-assessments.md#request-and-result)

## Structural checks

The caller selects the canonical Planning records, or an Increment and its affected dependency
closure, and can supply a proposed read-only snapshot. For overlap, the caller selects which
WorkItems to compare. Include every reachable prerequisite and owning Increment relevant to the
requested analysis, even when it lies outside the selected Increment. A bundle-wide claim about
Planning ID uniqueness requires the full current Planning population.

Detect containment cycles and execution cycles. For execution, follow explicit prerequisite
edges from a WorkItem or Increment to what it needs, the prerequisites each WorkItem and child
Increment inherits from its owning Increments, and completion dependencies from an Increment to
the member outcomes on which it depends. Write an inherited prerequisite as the `part-of` path
from the member to the declaring Increment followed by that Increment's `depends-on` edge, so an
Increment that depends on its own member, a nested Increment or an owner forms a cycle. Report a
cycle with a closed path and the kind of each edge. Every step that lies on a cycle among the
examined records appears in at least one reported path, including a cycle that passes through
records of another cycle, however the record IDs sort. Which paths are listed can depend on record
order where equally short cycles cover the same steps. A step is one relationship or one inherited
prerequisite. The number of distinct cycles can grow exponentially, so the report covers
each step rather than listing every cycle. Where evidence of a required outcome or an
authorized disposition is missing, identify the affected assumption so a structural path does not
become an unsupported live blocker. Report duplicate current Planning IDs with all known records
in collision. Ownership and wave membership use the current `parent` reference. A Planning ID's
historical prefix may differ.

### Declared write overlap

For selected pairs, flag identical declared resource values, including agreed shared names and
qualified OKF concept locators, independently of the repository namespace or path classification.
A qualified concept declaration uses an extensionless locator such as
`okf://product.main/specifications/report-export`. Compare the complete locator as declared.
This comparison needs no concept lookup. Distinct locators identify distinct declared resources
even when one concept ID has the other as a prefix or the IDs match in different bundles.
Exclude qualified concept locators from repository path comparisons. A contradictory file or
directory classification leaves that evidence unresolved and preserves any identical-value match.

For other distinct values, compare repository-relative path components in the same supplied
namespace. Compare relative paths without `..` components. Ignore `.` components and redundant
separators. Use lexical components and preserve the original declarations. A caller can classify
a path before it exists.

- Equal components establish possible overlap when evidence identifies both declarations as paths.
  If the evidence disagrees on file versus directory, retain the overlap and report the kind
  conflict with its evidence.
- Strict containment requires evidence that agrees the ancestor is a directory and identifies
  the descendant as a path. If the descendant evidence disagrees on file versus directory,
  retain the overlap and report the kind conflict with its evidence.
- A declaration consistently classified as shared participates in equal-value checks. For
  distinct values, it rules out an overlap based on path components.
- If a path match is possible and the namespace or classifications cannot establish it, report
  the affected comparison as unknown. Evidence that conflicts on shared versus path leaves the
  classification unresolved.

Apply the same test when checking selected structural pairs, assessing parallel work, and preparing
assignments. When assessing availability, check actual resource conflicts from current execution
evidence.

An omitted write scope is unassessed. An explicit empty list has no declared writes, so it cannot
overlap another declared scope. The report identifies possible overlap and its cause, and
retains any other unresolved comparisons. The Planner or Orchestrator confirms which writes
will occur, where they will occur, and whether concurrent work is compatible.
[Planning model](planning-model.md#execution-dependencies-and-waves) ·
[Planning identity](planning-identity.md#planning-ids)

## Parallel work

The caller sets a free builder capacity and optionally selects an Increment. Discover Planned
WorkItems in the selected Increment and its descendants, or across the canonical Planning bundle
when no Increment is selected. Assess each candidate and its prerequisites at the observed plan
state. Compare candidates with each other and with relevant current work across Increment
boundaries. Wave membership records planning context. A wave does not establish eligibility, a write
disposition or precedence between candidates.

Report a bounded, deterministic primary batch and bounded alternatives within the requested
capacity. Every confirmed member is individually eligible under the supplied execution evidence, and
every pair has an established compatible write scope for that comparison context. Explain candidate
exclusions and the findings behind conflicts. Incomplete evidence can still establish specific
blockers or support conditional candidate suggestions. Label conditional results and the missing
facts. Keep a complete empty batch distinguishable from one limited by missing evidence. The primary
and each alternative offer a separate assignment group for the same free slots. Batch sizes reflect
the bounded search. Determine start order from prerequisite outcomes and applicable scheduling
decisions.

The Orchestrator supplies or checks the live assignments, applicable holds, settled scopes and
competition for resources. A result applies to its inspected evidence. The responsible actor
rechecks live conditions before dispatch and exercises assignment authority through the normal
handoff.
[Availability](planning-model.md#inferred-blockers-and-next-available-work) ·
[Parallel listing design](../../technical-design/planning/parallel-assessment.md#list-parallel-work)

### Current execution evidence

Parallel assessment and assignment preparation use observations supplied by the Orchestrator or
responsible contributors. A source can establish facts only for the records, comparison context and
work window it covers. Attribute each observation to its own evidence locator or to an applicable
shared locator it inherits. Ignore unattributed values when deciding readiness and explain the
evidence gap. Preserve conflicting observations and qualify only the affected facts.

A complete writer inventory covers relevant writers and reservations, including work outside the
selected Increment or outside Planning. An explicitly empty inventory can establish absence in its
observed context when the evidence supports complete coverage. Missing or incomplete inventory
leaves coverage unknown. An attributed match with an active writer in the same context can still
block a start. An assignment with an explicit empty write declaration needs no writer comparison.
Recorded state and Git status alone supply no complete inventory of writers or reservations.

Report a known blocker even when another required fact is unknown. Recheck applicability before
handoff and preserve findings for independent assignments when an observation no longer applies.
[Execution inputs](../../technical-design/planning/parallel-assessment.md#compare-current-execution-evidence) ·
[Assignment preparation](../../technical-design/planning/dispatch-commands.md#prepare-dispatch)

## Attributed scope

Given a WorkItem, return the ordered relationship paths formed by `contributes-to` followed by
`changes`, `affects`, or `addresses`. Given an exact Product design reference as a filter,
read the selected plan's `selects` and `contributes-to` links to find Specifications and retain
paths whose `changes` edges reach that design. Identify Increments and WorkItems separately.
Derive this inbound view from recorded forward links and preserve their orientation. A complete
result concerns only the selected Planning bundle. Keep each
distinct typed path, including the intermediate Specification and bundle-qualified identities.
Where the same endpoint appears through two Specifications, retain both paths. Preserve
terminal-only retrieval for a caller that needs a distinct set of definitions. Report the scope
through declared links. The reconciliation owner determines the assigned portion and any
additional consumers from the actual change and authoritative records.

Check each relationship against the declaring concept type's ontology rule. Follow only the
bundles and types allowed for the particular reference and verify the exact target. A local type
target applies within the declaring bundle. A qualified target gives the permitted bundle and type.
Consumer-defined type names can serve the same role when they declare the required relationships.
The exact reverse filter selects a target of a matching `changes` edge. The filter alone grants
no additional scope. Report unresolved or unsupported declarations with their coverage and retain
established paths.
[Change reconciliation](../coordination/knowledge-lifecycle.md#reconciling-a-workitem-outcome)

## Retirement preflight

Given an explicitly selected Planning record and its owning repository, check incoming references
within the selected Planning bundle and the recorded state of known structured dependents. Report
each edge and current dependent state, including absent or unreadable state when it matters. Given
the final record's repository-relative path and exact Git revision, check that Git can read the
regular file at that revision and compare the recovered bytes with the designated final record
bytes. Distinguish an exact match, different bytes, an absent path, an incompatible path type, an
unavailable revision, and an unavailable final record. When a path was renamed, the caller supplies
its path at the recorded revision. Report the evidence for a mismatch at the supplied revision and
path.

Report examined and unavailable scope. An empty in-bundle result cannot establish the absence of
incoming links from another Planning or knowledge bundle. Where removal decisions require a wider
search, the Librarian selects that scope explicitly with native tools.

The Librarian determines actual reliance, including obligations expressed in prose, and which
references to reconcile. The authorized role decides whether and when to remove the record.
The preflight performs reads and confers no removal authority.
[Retention agreement](retention.md#removal-and-recovery)
