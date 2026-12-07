---
type: Contract
title: Record baselines and recoverable retention
description: Keep records and exact revisions where someone depends on them.
refinement: Sketched
depends_on:
- /architecture/knowledge-model/principles
- /architecture/knowledge-model/product-lifecycle
status: draft
---
# Record baselines and recoverable retention

## Exact revisions

Never record full or abbreviated Git commit hashes in Product. This applies to prose, examples,
frontmatter and source references. Recover earlier Product definitions from Git using their
repository-relative paths.

When ongoing work, verification or a later decision depends on exact Git content, record the full
revision and its repository-relative scope in Planning. Keep that revision recoverable while
someone depends on it. The [evidence agreement](../coordination/evidence.md) owns what a result
reports.

## Removal and recovery

The [Product lifecycle](product-lifecycle.md#deprecation-and-removal-conditions) owns retiring a
Product definition. Before removing any other record, check what still refers to it and which
unfinished work depends on it. Keep a record or evidence only while a current decision, obligation
or unfinished work relies on it. The role whose write scope covers a record removes it; the
Librarian reconciles references to it. A removed record's last revision remains recoverable.
Preserve the issued Planning ID in the recoverable final record. In a bundle using Add, confirm
the reservation covers the ID before removal. Close coordinates any eligible reservation release
with the authorized Planning writer. Include release and record removal in the same guarded
change when possible. Retain the exact final Git evidence independently of the reservation.
[Planning identity agreement](planning-identity.md#preserve-issued-ids)

### Satisfied Planning prerequisites

When retiring a satisfied `depends_on` reference, establish that the prerequisite delivered the
specific outcome the dependent needed and that the supporting evidence still applies. Before
removing the reference, record the prerequisite's identity and why it was satisfied in the
dependent. Keep the full Git revision and repository-relative paths needed to recover the
evidence in the dependent's structured evidence. Keep unresolved prerequisites visible.

Before removing a child Increment, preserve its observed combined outcome and limitations as a
contribution to its surviving parent's checkpoint. Keep the evidence the parent needs to recover
that outcome. Assess completed member WorkItems for removal on their own merits. A surviving member
still needs a live owning Increment.

### Interrupted removal

Recovery is limited to the authorized records and affected navigation. The Librarian identifies the
assessed removal set and its recoverable final content, then reconciles against the actual effect of
each earlier action. The responsible writer preserves a surviving file whose contents or
dependencies have changed and any file outside the assessed set. A record already absent requires no
further removal once its final content and reference disposition are established.

Recover a pending native write before attempting another write to its affected scope. Resolve
each bundle write, Git effect and navigation edit from its own evidence. Recheck surviving
records and reservations before retrying any release. Report removal complete only when
surviving references, navigation and reservations agree with current records and the required
final history is recoverable. Leave unresolved effects explicit so a retry can inspect and continue
only the remaining authorized work.
[Recovery design](../../technical-design/knowledge/git-history.md#reconcile-after-interruption)
