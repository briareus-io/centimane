---
type: Defect
title: Availability slows sharply on dense transitive prerequisites
description: >-
  Plan available and parallel take tens of seconds or more on a few hundred records with
  dense inherited prerequisites.
state: Resolved
---
## Expected

`centimane plan available` answers within a few seconds on a Planning bundle of several hundred
records, including when Increments declare `depends_on` that their members inherit.

## Observed

The independent Verifier of the Increment-prerequisite change measured release builds on synthetic
single-bundle plans with dense transitive prerequisites:

- 290 records with Increment `depends_on`: `plan available` about 8.9 s, `plan parallel` about
  16.7 s.
- 700 records with Increment `depends_on`: `plan available` exceeded 160 s and was stopped.
- The same ordering copied onto every WorkItem without Increment `depends_on` took about 25 s at
  290 records on the earlier release as well, so the cost comes from the existing per-row path
  explanation (chains and findings), not from inheritance. Plans without dense transitive
  prerequisites are unaffected: 290 records ran in about 0.24 s and 700 records in about 1.9 s.

## Scope and reproduction

Affects `plan available`, `plan parallel` and Prepare Dispatch through the shared availability
assessment in `cli/src/plan_available.rs`. Reproduce with a generated plan in which each of
several chained Increments declares `depends_on` on the previous one and owns tens of Planned
WorkItems, then time `centimane plan available --bundle-id <bundle> --json`. The exact generator
was not retained.

Inheritance makes such plans easy to write, so the cost matters before plans grow past a few hundred
records. A likely direction is memoizing per-prerequisite outcomes and chains across rows.

The availability design is in
[Assess available work](okf://product.main/technical-design/knowledge/planning-workflow.md#assess-available-work).

## Resolution

Two changes resolved the cost. The first removed redundant work without changing any report: rows
deduplicate their chains and reasons through ordered sets, Parallel and Prepare Dispatch move rows
and findings into their reports instead of copying them, JSON reports stream through a buffered
writer, and placeholder timing computes only the disposition of WorkItems outside the requested
scope.

The second changed the row shape. A row follows a pending record's prerequisites once and
reports a prerequisite it reaches deeper in the walk once per target, disposition and reason,
through the first path found. A later path to a followed record reuses its outcome, including
whether a cycle or a known blocker lies below it. A record on a prerequisite cycle is followed
again when a later path reaches it with different records of that cycle above it. The
WorkItem's own declared and inherited prerequisites keep their findings, and each reached edge
with supplied observations is reported at least once; another path to it through an
already-followed record is dropped. A row carries its paths once, in `findings`, or in `chains`
when it has no findings. Row dispositions, reasons and reads are unchanged. The rule is in
[Availability request and result](okf://product.main/technical-design/knowledge/planning-workflow.md#availability-request-and-result).

Release builds ran one process at a time under a 4 GiB and 60 s cap on generated single-bundle
plans. The plans had flat work, WorkItem chains, chained and branching Increment prerequisites,
diamonds, WorkItems that depend on an earlier Increment, and a mixed plan with `Done`, `Active`
and `Cancelled` records, own and inherited edges to one target, two placeholders and supplied
dispositions. The first change gave byte-identical output to the earlier command for
`plan available`, `plan parallel` and Prepare Dispatch in both output modes, including
`--increment` with a placeholder and the request form, on every plan where the earlier command
finished under the cap.

With both changes, plans with one path to each record gave identical `plan available` and
`plan parallel` text and the same JSON without the duplicated `chains`. Prepare Dispatch text
prints each prerequisite row's JSON as its `detail`, so that text loses `chains` wherever the row
has findings. On every compared plan, each row kept its disposition, reason, reads and every
reached target and disposition, and reported a subset of the earlier findings. In the request
form, each row reported the same observed edges with the same dispositions and observations.

The comparison also covered cyclic plans in both declaration orders: a WorkItem that reaches a
two-record cycle through two paths, two Increments whose members depend on each other's Increment,
and two Increments that depend on each other with a third that depends on both. It included 150
random plans of up to 22 records, each with a cycle through prerequisites or Increment members, and
four 300-record plans with 5 or 40 prerequisites on later records. Three random plans exceeded the
cap with the build that has only the first change and were not compared. Every compared row matched
in the same terms.

| Plan (records) | Command | Earlier | Corrected |
| --- | --- | --- | --- |
| Increment chain 10 x 19 (200) | `plan available --json` | 0.55 s, 932 MiB, 31 MB | 0.18 s, 228 MiB, 17 MB |
| Increment chain 10 x 19 (200) | `plan parallel --json` | 1.09 s, 2.2 GiB | 0.24 s, 231 MiB |
| Branching chain 8 x 19 (160) | `plan available --json` | 1.42 s, 2.4 GiB, 83 MB | 0.18 s, 129 MiB, 9.8 MB |
| Branching chain 8 x 19 (160) | `plan parallel --json` | exceeded the 4 GiB cap | 0.18 s, 132 MiB |
| WorkItems on earlier Increment 4 x 9 (40) | `plan available --json` | 0.33 s, 486 MiB, 17 MB | 0.06 s, 12 MiB, 0.4 MB |

On shapes the earlier command did not finish, the corrected command finished `plan available`
and `plan parallel` within 0.5 s on 290 records of WorkItems that depend on an earlier
Increment, 280 records of branching Increment chains and 300 records of mixed states. A
400-record linear Increment chain took about 0.8 s and 1.5 GiB. Prepare Dispatch took about
0.2 s on each. Times are single runs with about 0.1 s resolution.

A linear chain has one path to each record, so its report still grows with the cube of the chain
length: every finding carries its full path. Very long chains remain costly in memory. A large cycle
reached with many different sets of its records above it is still followed once per set.
