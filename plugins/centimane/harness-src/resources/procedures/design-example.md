---
type: Guidance
title: 'Worked definition: report export'
description: Hypothetical example of product refinement from request through bounded Specification.
---
# Worked definition: report export

This is a hypothetical, unexecuted example. Every product fact, decision, interface and criterion
below is invented to illustrate reasoning; none is Centimane policy, a real approval, or evidence of
a candidate. Apply the actual selected bundle guidance and fixed-role assignment when using this
example.

## From request to product meaning

A user says: “Let me export the report so I can send it to finance.” That leaves format, report
identity, authorization, freshness, size and failure behavior open. The Analyst asks which report
finance needs and how the requester will receive it. For this illustration, the fictional product
decision maker chooses these meanings:

- A signed-in user may export a report they can currently view, as a CSV download in the browser.
  Finance receives the downloaded file outside the product; email delivery is outside this change.
- The accepted request fixes the report's applied filters and column selection. After acceptance,
  one stable snapshot supplies the rows and values as of its displayed capture time; these may differ
  from the browser's view at the click. The export preserves the selected column order, includes a
  header even for zero rows, and uses the report's displayed row order with a stable row-ID
  tie-breaker. The snapshot time is included in the UI.
- A completed export remains downloadable by its requester for 24 hours after completion. The UI
  shows pending, ready or failed and allows a failed request to be started again. The requester must
  still be authorized to view the report when a download starts. A download already started may
  finish if access is revoked or the file expires while it is in progress.

These choices reject two plausible interpretations: automatically emailing finance would require a
recipient and delivery authorization; silently exporting live-changing rows could give finance an
inconsistent report. If the decision maker had not resolved these points, the Architect would expose
them instead of selecting either interpretation as fact.

## Criteria and public behavior

The fictional Product criteria are scoped to this report and CSV configuration:

1. From the report with filters applied, request export and download a CSV with the accepted filter
   and column selection and the later snapshot's values, order and header. An empty snapshot
   downloads a header-only file.
2. Changes to the underlying report after the request's snapshot do not alter that export. The UI
   exposes the snapshot time and eventual ready or failed outcome.
3. Another user cannot start a download, and the requester cannot start one after report access is
   revoked or the file expires. A download already started may finish. The UI states when a new
   download is unavailable.
4. Repeating the same submission within the deduplication window after an ambiguous response does
   not create a second export. A deliberate new request can create a fresh snapshot. A failed request
   is visible and can be deliberately retried as a new request.

A completion check follows the browser's real report-to-download path and inspects the CSV,
including an empty report, changed underlying data, access revocation before and during download,
expiry, and a repeated submission within the deduplication window. This is a proposed observation,
not a claim that any check was run. Large-volume performance is not silently invented: the actual
product must establish its supported size and response expectations before a mechanism can claim to
meet them.

## Boundary contract

The browser is the request producer and export service the consumer; the service then produces a
status and file for the browser. The browser submits the report ID, applied filter values, column
selection and a client-generated request key. Authentication identifies the requester; it is not
taken from a request field. The service rejects invalid filters or unauthorized report access before
accepting work. Missing filters mean the report's explicitly defined defaults; an empty selection
remains an empty selection. An unknown filter is an error, not a default.

Within one requester and report, a request key identifies one logical submission for 24 hours from
acceptance. Reusing it with identical normalized inputs returns that export's identity and current
status; reusing it with different inputs returns a conflict and does not start work. A deliberate
new export uses a new key. If acceptance succeeded but the response was lost, the browser retries
with the same key within that window. After the window the service offers no deduplication guarantee
in this example; if the outcome is still unknown, it stays unknown. Do not silently retry or promise
a lookup. A user can decide whether to risk a duplicate by starting a new request.

Acceptance returns an export ID and pending status; it does not claim a file exists. Status is
pending, ready or failed, with a safe failure reason on failure. Ready identifies a download through
the authenticated service, not a public object URL. Download checks current report access and expiry
at download start. Expired, revoked or unknown exports yield an unavailable response without
disclosing another user's export. A stream authorized before expiry or revocation may finish; the
service need not interrupt it. CSV is UTF-8, uses one header row in displayed column order, and
quotes fields under the product's chosen CSV dialect. There is no partial download advertised as
ready. The service owns its two separate settings. This example fixes deduplication at 24 hours from
acceptance and file retention at 24 hours from completion; they have different start times and
purposes. A missing or invalid setting prevents acceptance rather than silently changing either
period.

## State and failure boundaries

| Resource | Owner and lifecycle | Interruption or concurrency |
| --- | --- | --- |
| Request key and export record | Service atomically reserves the key and records requester, report, normalized inputs and pending state at acceptance; it later records snapshot identity and expiry. Requester can read only their own status. | A uniqueness constraint on requester, report and key makes concurrent repeats resolve to one record; mismatched inputs conflict. |
| Snapshot | After acceptance, the report system captures a stable snapshot correlated to the export ID and retains it until generation finishes or fails. The displayed time identifies the actual capture. | Capture and record update are separate effects. Capture must be idempotent by export ID or select exactly one snapshot atomically for that ID, including when an earlier attempt is still running. A late attempt must return the selected snapshot or have its result discarded and cleaned up. On an unknown outcome, reconcile using that guarantee; an absent lookup alone does not prove capture has stopped. If capture fails definitively, mark the accepted record failed. Cleanup releases orphan snapshots. Without these capabilities the design is blocked. |
| Temporary file | Worker writes a private temporary object. | A crash may leave an orphan; retry or cleanup removes it. It is never presented as ready. |
| Published file | Service controls access and expiry; cleanup removes it after expiry. | Publish the complete object before recording ready. If interrupted between those effects, reconcile the record and object using the export ID before retrying; do not claim a nonexistent file is ready. |

The record, snapshot and file have different owners and are not assumed to share an atomic
transaction. If an external storage write has an unknown outcome, the worker checks the identified
object before repeating or reporting failure. Snapshot correlation, single-assignment or idempotent
capture, lookup and cleanup are required capabilities of this fictional target, not observations of
an existing system.

## Alternatives and target

A synchronous response is simpler, but is excluded in this fictional scenario because the report
owner states that ordinary exports can exceed the interactive request timeout. A background worker
with a durable record and private object meets the stated interaction if stable snapshots and
conditional publication are available. A third-party email service could deliver files, but adds
recipient and delivery semantics that the request did not establish. It is not needed for the
selected outcome.

The timeout claim and storage/snapshot capabilities are assumptions supplied for this example, not
measurements. Before adopting this design for a real product, inspect the actual report and storage
interfaces and exercise interruption and repeat requests. If stable snapshots are unavailable, the
selected design cannot satisfy criterion 2 without a different mechanism. A private storage adapter
keeps replacement of the object store comparatively reversible; the export record and public
contract would still need migration if their semantics changed.

In this fictional design, Architecture records asynchronous execution, the export record as the
authority for status, and the authenticated download boundary. It also records the recovery and
snapshot guarantees the participating systems must honor. Technical Design maps those decisions to a
background worker, the existing snapshot and storage interfaces, and the code and configuration that
implement them. This is a target only; no implementation or verification is asserted.

## Bounded Specification

This change needs a distinct scope and acceptance criteria because it adds a browser-to-download
path for one report and format, with specific snapshot, access and recovery requirements.

**Change:** add CSV export for this report's existing filter and column configuration, from browser
request through status and authenticated download. Reference the fictional report capability,
criteria above, export contract and technical target as the authoritative concepts. Implement the
request identity, snapshot, state transitions, file publication, expiry and recovery behavior they
require. Preserve current report viewing behavior and existing access policy.

**Limits and completion:** finance email, other formats and other reports are outside this change.
The report must expose stable snapshots, safe capture by export ID, correlation, lookup, cleanup
and the size limits needed by this slice. Otherwise this Specification is blocked on those
prerequisites, not complete after just adding a button.
Completion requires the applicable criteria to be observable through the public browser path,
including failure and repeat cases, with actual evidence recorded under the applicable workflow.
This example provides neither that evidence nor an approval. Planning can decompose the bounded
change without turning the enduring contract into work-item-only knowledge.

## Parallel work and durable handoff

Suppose an inspection identifies `ReportController.createExport` as the real request entry point,
`ReportSnapshot.capture` as reusable and the existing download-path integration test as the nearest
public witness. In this example the Technical Design names those anchors and proposes two new
boundaries. The service supplies a stable snapshot with ordered column names and rows to the CSV
writer. The writer supplies UTF-8 bytes to the service, which owns publication and status. The
Architect owns changes to this agreement.

Use one shared fixture with a captured report whose selected columns are `Name,Amount`, a row
`Ada,7` and later live data that changes the amount to `9`. The expected CSV contains the selected
headers and `Ada,7`. Reject `Ada,9` even though it produces valid CSV. Include a zero-row fixture
whose expected file contains only the header. The expected results follow the agreed snapshot and
column rules. The public test starts from the export request and downloads the advertised file.

Give the service foundation to one writer. Once its snapshot and output interfaces are available,
one contribution can implement the CSV writer and another the caller-facing status and download path
against the shared examples. The first brief identifies the writer entry point, its owned files and
fixture assertions. The second identifies the status and download entry points, its owned files and
how to consume the shared fixture result. The Increment's combined check exercises the real request,
publication and download against independently expected bytes.

Suppose the actual download entry point moves during implementation. The Builder reports its new
symbol and the test that reached it. Sync routes the reusable mapping into the Technical Design, and
the affected briefs point there. If a change affects snapshot semantics, the Architect first
resolves the Contract with the affected consumers and refreshes the examples. The WorkItems retain
their results and exact checks. At Close, the maintained design and fixture still tell the next
Builder where to start.

### Technical detail in Planning records

| Record | Example body or checkpoint |
| --- | --- |
| CSV writer WorkItem | Start at the CSV writer boundary mapped in the Technical Design. Consume the snapshot from the service foundation. Exercise the shared `Name,Amount` fixture and assert that the old value `Ada,7` is serialized after live data changes to `9`. Publication belongs to the service contribution. |
| Report export Increment | Start an export from the report, mutate the live amount after snapshot capture, then use the advertised download. The published CSV contains the captured row, and an export with zero rows still contains its header. The responsible integration contributor runs the joined public-path check and records the actual result. |
| Defect after an observed mismatch | With the shared fixture, the public download returned `Ada,9` after the amount changed. The snapshot contract requires `Ada,7`. Record the test or steps that observed the result and the tested configuration. Retain the discrepancy even if the source of the stale snapshot handling is unknown. |

If the public-path regression subsequently returns the expected bytes, the Defect resolution links
the successful observation and names its covered configuration. The original observation remains
visible. A changed entry point or contract belongs with its durable Product owner.
