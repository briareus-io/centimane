# Planning defects

## Open defects

List current Open records with native OKF.

```sh
okf --bundle-id planning.main search --type Defect --field state=Open --full-scan
```

* [Conversation-only explanation lists fixture files](conversation-only-file-listing.md)

## Resolved defects

Resolved records remain until they are retired. List them with native OKF.

```sh
okf --bundle-id planning.main search --type Defect --field state=Resolved --full-scan
```

* [Availability slows sharply on dense transitive prerequisites](dense-prerequisite-availability-cost.md)
* [Plan check misses cycles through records of an earlier cycle](plan-check-cycle-undercount.md)

## Retired defects

The four Resolved defect records have been retired. Their outcomes are summarized below.

### Qualified concept writes

The original overlap report cited a shared Specification in reading and delivery scope. The
independent replay with equal declared concept writes found a conflict on both checked versions.
The fix addressed false path containment for distinct qualified locators. The
[follow-through checkpoint](../increments/index.md#guidance-follow-through) summarizes the CLI
review.

### Duplicate-key attribution

The discovery checkpoint accepted the missing bundle attribution as a scoped deviation. The
follow-up made metadata findings identify their owning bundle and the concept ID where known.
The [discovery checkpoint](../increments/index.md#follow-up-resolution)
records the delivery of this correction.

### Governing headings

The discovery checkpoint accepted the keyed check's missing-heading result as a scoped
deviation. A broken governing reference in a shortlisted rule now returns `unresolved` with
no candidates. The [discovery checkpoint](../increments/index.md#follow-up-resolution)
records the delivery of this correction.

### Nested agent launches

The independent fresh-host review verified explicit child routing and a missing-pair hold in
session-local Claude Code 2.1.335. The
[follow-through checkpoint](../increments/index.md#guidance-follow-through) summarizes that review.
Live Codex launch and installed-marketplace acceptance remain unverified for this correction.
The [Explorer lookup and Builder routing cases](../lessons/index.md#archived-calibration-cases)
remain available for owner-selected calibration.
