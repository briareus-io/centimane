---
type: TechnicalDesign
title: Acquire the Planning graph
description: >-
  Shared native reader, typed execution graph, identity selection and baseline
  verification.
refinement: Sketched
implementation: In progress
realizes:
- /architecture/knowledge-model/planning-checks
- /architecture/knowledge-model/planning-identity
status: draft
---
# Acquire the Planning graph

## Planning graph for assessments

Build the normalized input once for availability, parallel listing, assignment preparation and
structural checks. These operations consume the same record collection and typed edges. Attribution
uses the same identity and edge shape with an explicitly selected Product scope. Use the
[Planning request exchange](../../architecture/coordination/cli-assessments.md#planning-request-exchange).

Each record contains its qualified identity and concept type. Preserve its issued Planning ID,
recorded state, wave and declared write scope when available. Represent ownership by the
recorded `part-of` edge from child to parent and explicit execution dependency by the
`depends-on` edge from dependent to prerequisite. Build lookup indexes by qualified identity
and by issued Planning ID. Reconcile projected `parent` and `depends_on` declarations with native
relationship evidence. Verify that the native edge and its typed relationship agree on their
canonical source and target identities. A localized contradiction makes that edge unresolved.
Carry its source, target and evidence limit into the response and keep independently verified
relationships. If the contradiction makes the affected source unverifiable, report that scope
as incomplete. The assessor derives completion edges
from Increment to members as needed and retains native edge orientation for evidence. Defer
prose-dependent outcomes and checkpoint interpretation to the skill.

Use these reads to start the report-export fixture. Read relevant bodies separately where an outcome
or disposition affects interpretation.

```sh
okf --bundle-id planning.main search --facet-filter 'type in ["WorkItem", "Increment"]' \
  --project '$id' --project '$bundle' --project type --project planning_id --project state \
  --project wave --project write_resources --project parent --project depends_on --full-scan --json
okf --bundle-id planning.main graph --kind part-of --kind depends-on --json
```

Check the selected scope and completion for both responses. Inspect the status of individual
relationship edges as well. Use native OKF 0.7.0 or later. A typed `depends-on` edge can carry a
`missing-target` status while the relationship scan and delivery remain complete. The declaration
was observed, and the prerequisite outcome remains unknown. Use a stable fixture or pinned revision
in a comparison. If multiple working-tree reads cannot establish one coherent snapshot, mark the
affected scope incomplete. Keep retrieval, normalization and assessment separate. One owner supplies
the shared reader to the operation implementers, who can exercise their computations first with the
same normalized records and edge fixtures.

### Resolve record selectors

Resolve caller-supplied Planning IDs in the selected canonical Planning bundle after acquiring its
WorkItem and Increment identities. Search both types before restricting the result to the type or
Increment scope the operation requires. Native reads continue to use the resolved current concept
path. For a direct OKF comparison, look up the requested value in the selected catalog.

```sh
okf --bundle-id "$planning_bundle" search --facet-filter 'type in ["WorkItem", "Increment"]' \
  --field "planning_id=$planning_id" --project '$id' --project '$bundle' --project type \
  --project planning_id --full-scan --json
```

For a Planning ID selector, check examination, matching and delivery completeness before choosing
a single WorkItem or Increment. For an exact path, a verified projection or native exact read
can establish the record and type independently of incomplete population enumeration. Report
traversal coverage separately. Use the current `parent` for membership after reparenting. Keep known
duplicate matches, a complete absence, a wrong type and an unresolved lookup distinguishable. For an
unresolved root, return the selection finding without traversing guessed paths. For unresolved pair
or disposition selectors, attach the finding to the affected input and preserve independent results.
Use qualified concept paths in graph edges and evidence findings. Include the issued Planning ID
where the operation reports a selected record.
[Planning record identity](../../architecture/knowledge-model/planning-identity.md#selection-by-planning-id) ·
[CLI selectors](../../architecture/coordination/cli-assessments.md#planning-record-selectors)

For a human lookup in a bundle with the `planning-review` view, use the same filter and the
view to display the stable ID, current path, type, state and parent alongside the title.

```sh
okf --bundle-id "$planning_bundle" search --facet-filter 'type in ["WorkItem", "Increment"]' \
  --field "planning_id=$planning_id" --view planning-review --full-scan
```

Use the consumer project's registered bundle IDs from its OKF catalog. An isolated consumer catalog
can use different Planning and Product IDs and directory names. These Planning reads need the
selected catalog and any requested Git inputs. Host discovery and a Centimane render configuration
play no part in Planning selection.

### Native reader and identity ownership

One shared reader owns Planning ID resolution, native OKF subprocesses, scope verification and
normalization in `cli/src/plan_read.rs`. The availability path starts at `read_graph` and passes
the normalized graph and its coverage to `cli/src/plan_available.rs`. The shared
`Reader::run_with_input` invokes native OKF from the consumer's working directory.
`Stream::decode` checks UTF-8 NDJSON, operation name, stream version, start and terminal
records, and process status. It accepts framed partial results whose coverage the calling operation
checks. The consumer catalog is selected by native OKF from the invocation directory. There is no
harness configuration prerequisite.

Pass native OKF options, selectors and JSON through `Command` argument values. For a registered
bundle ID beginning with a hyphen, pass `--bundle-id=<bundle>` as one argument so OKF treats
the ID as the option value. Apply this to both Planning and reading bundles.
For working-tree acquisitions keep each bundle's `bundle-selection.token` and
guarded `baseline.base_digest` request-local. Bind reads and both digest calls to that selection.
Verified identity, body and Product payloads feed the operation. A native search must report the
selected bundle in its scope, verified examination, matching and delivery, complete scan and all
requested matches delivered before it can establish uniqueness or absence. Check both the query
summary and trailer. A visible collision survives incomplete coverage if its read baseline
verifies. Otherwise distinguish one or zero matches under incomplete scope from a known unique
or absent ID. Later operations use the same reader and selector behavior.
[Resolve record selectors](graph.md#resolve-record-selectors) ·
[Read baseline and immutable sources](./work-item-context.md#verify-the-read-baseline)

Validate a supported Planning selection with its declared `WorkItem` and `Increment` types
and the values the operation consumes. Native `ontology list --json` supplies type presence.
Use the canonical field and relationship meanings for consumed data. Display views, saved queries,
local directories and reusable type aliases are project choices. An unsupported bundle or meaning
limits the affected result. Use a complete exact-ID query across both types or an index built
from the complete selected Planning population. Resolve an exact path through native lookup and
check its observed type. Read the selected WorkItem's frontmatter projection and body under
the same baseline because native `show` selects `--project` or `--body` per invocation.
Use the typed prerequisite references and observe their state in the same Planning baseline.
Keep references to governing Specifications in the brief. Acquire textual passages from the exact
qualified reading locators, with a separate source bracket for each new working-tree bundle.

For a native `show` read of an exact heading, check the `section` payload with `id`,
`path`, and `text`, complete examination and delivery, and partial overall content with the
sole reason `section-only`. Accept that exact observed payload after checking its identity,
path and baseline. For a whole body require a matching `body` payload and complete content.
A truncated stream, unexpected payload identity, or mismatched scope cannot substantiate
the affected selection. When a successful report is possible, qualify the gap at its source.
An invocation or protocol failure that prevents the operation from establishing any bounded
report uses the shared execution-failure path.
[Context acquisition and report](./work-item-context.md#request-and-retrieval)

The isolated fixture in `cli/src/plan_read/tests.rs` constructs a temporary catalog, invokes the
reader from a nested directory, and interposes a test executable on native OKF. Test exact lookup
from a nested invocation directory inside an isolated consumer, with two plans using one ID and at
least two knowledge bundles. Rename one WorkItem and confirm its ID reports the new current path.
Inject incomplete search coverage with one apparent match and confirm selection stays unresolved.
Change selected bytes between opening and closing baselines. The affected working-tree contents must
be withheld, and a separately verified Product bundle can still supply its passage when the Planning
baseline holds. A successful native process exit or two identical bundle IDs alone cannot establish
any of these observations. Use that fixture's interposition and stream decoding checks for malformed
framing, exit handling and operation-specific coverage.
