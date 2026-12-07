---
okf_version: '0.2'
---
# Planning

See [Planning purpose and scope](../product/architecture/knowledge-model/planning-model.md) for
record types, ownership, sequencing and completion. See
[Planning record identity](../product/architecture/knowledge-model/planning-identity.md) for
IDs and file layout.

- [Delivery increments](increments/index.md)
- [Planning identity reservations](identity-reservations.md)
- [Engineering lessons archive](lessons/index.md)
- [Defects and archive](defects/index.md)

## Retired Product Specifications

Implemented Specifications have been retired. Use the
[current technical designs](../product/technical-design/index.md) for new work.

Four further Specifications were retired as superseded or unadopted:

- Marketplace delivery supersedes the original distribution Specification, which scoped the
  downloadable starter and standalone renderer. See the
  [distribution design](../product/technical-design/runtime/harness-distribution.md).
- The proposed commands for consumer bundle setup, Centimane source impact and review evidence
  comparison remain unadopted. The maintained designs cover
  [bundle setup](../product/technical-design/knowledge/bundle-setup.md),
  [source impact](../product/technical-design/runtime/assets-and-hosts.md#trace-source-impact) and
  [assessment workflows](../product/technical-design/runtime/assessment-workflows.md).

The delivery archives identify the original observations, evidence limits and gaps for
[parallel delivery](increments/index.md#parallel-delivery), [calibration](increments/index.md#calibration),
[plural guidance](increments/index.md#guidance) and [WorkItem context](increments/index.md#context).

The owner retired the packaged OKF feedback qualification after observing agents follow the
feedback trigger. The owner waived repeat checks of the trigger and host discovery and kept
privacy review with the human reviewer. Collection-state handling, explicit draft requests,
fallbacks, read-only handoff and draft quality had no independent qualification at retirement.
The [feedback capture and export design](../product/technical-design/runtime/okf-feedback-capture.md)
governs that behavior.

### Dropped marketplace and staged retirement Specifications

The owner dropped the marketplace and model-selection qualification and the staged Product
retirement exercise. The prior observations and their limits remain in the
[marketplace checkpoint](increments/index.md#marketplace-builds-and-model-selection).

## Planning reads qualification archive

The owner retired the PLANNING-READS Increment, its three WorkItems, their evidence and the
Planning saved-queries Specification after the combined qualification completed. The
qualification produced the four
[archived Planning reads lessons](lessons/index.md#archived-planning-reads-lessons).

The independent assessment identified the qualified candidate as
`0b6ac3c3784a7ddffaec7b753215227c84f12afd` and reused the earlier Claude Code fallback
observation. The Survey wording about native reading and JSON heading paths changed after the
reviewed candidate.
