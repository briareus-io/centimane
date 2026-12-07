---
type: Defect
title: Plan check misses cycles through records of an earlier cycle
description: Plan check returns one cycle witness per back edge and can omit additional cycles.
state: Resolved
---
## Expected

`centimane plan check` reports every execution cycle among the selected records, so a plan that
contains more than one cycle shows each of them.

## Observed

The cycle search behind `plan check` returns one witness per depth-first back edge and skips
records it has already finished. A cycle that passes through a finished record of an earlier
cycle is not reported. The independent Verifier of `plan depend` reproduced it: with D-1 and
D-2 depending on each other and D-1 depending on E-1, adding E-1 → D-2 creates the cycle
D-1 → E-1 → D-2 → D-1, but `plan check` still reported one cycle. Which cycle is reported can
depend on how the record IDs sort.

## Scope and reproduction

Affects `plan check` and any caller of its cycle witnesses. `plan depend` no longer relies on it
for refusals: it checks each added step for a return path. `plan add` refuses any cycle in the
affected records, so it is not bypassed. Reproduce by editing `depends_on` natively to create the
D/E shape above and running `centimane plan check --bundle-id <bundle> --json`.

A likely fix reports strongly connected components and one shortest witness per component, keeping
the current witness format.

The structural check design is in
[Check plan structure](okf://product.main/technical-design/knowledge/planning-workflow.md#check-plan-structure).

## Resolution

`plan check` now groups the examined records into strongly connected components of their
execution or containment steps and covers every step that lies on a cycle. It takes those steps
by the length of the shortest cycle through them, then by record and recorded step order. Each
step that no earlier path contains adds a path: the step followed by the shortest return path to
its source. A component that forms one simple cycle still reports exactly that cycle, and the
path format, rotation and sorting are unchanged. `plan add` reports the same paths in its
`planning-cycle` findings and `plan depend` in its `existing-cycle` warnings, so both can list a
cycle the earlier search missed. `plan depend` refusals still use the return path from each added
step. The rule is in
[Check plan structure](okf://product.main/technical-design/knowledge/planning-workflow.md#check-plan-structure).

The public tests in `cli/tests/plan_check_cycles.rs` cover the D/E shape above, a three-record
cycle with a chord, two disjoint cycles and overlapping cycles through membership and inherited
Increment prerequisites. They permute the record IDs, compare paths by role and repeat each run
in both output modes. Three of the four tests fail with the earlier search, which reported only
the two-record cycle for the D/E shape and one cycle or the other for the chord, depending on ID
order. The disjoint-cycle test passes with both. The existing suite passes unchanged.

Release builds of the earlier and the corrected command gave byte-identical JSON and text on the
repository's Planning bundle, generated 300- and 700-record plans without cycles, and small plans
with one three-record cycle, two disjoint cycles and two cycles sharing one record. On three
generated plans with cycles, the corrected paths included every edge of the earlier paths and
more. Median `plan check` times over 15 runs differed by less than 3 percent on 300- and
700-record plans with and without cycles. On a 700-record plan with cycles through 503 records,
the corrected command was faster, 267 ms against 341 ms, because its paths were shorter.

The resolution narrows the expected outcome: the report covers every step that lies on a cycle
rather than listing every cycle, because the number of distinct cycles can grow exponentially.
Coverage no longer depends on how record IDs sort. Which paths are listed, and occasionally how
many, still can where several equally short cycles cover the same steps; the owner's coordinator
accepted that limit.

An independent Verifier checked coverage against a separate cycle-step oracle on generated plans
of up to 700 records, including inherited steps, self-loops and large components, and found every
cycle step covered and every path simple in steps. Outputs stayed byte-identical on 101 random
plans that the earlier search already covered fully and on plans without cycles. `plan add`
refused the same changes with the same or more `planning-cycle` paths, and `plan depend` refusals
were unchanged. Ordering the steps grows quadratically within one cycle component: a 4,000-record
ring took 2.3 s against 0.9 s earlier, while 300- and 700-record plans showed no meaningful
change.
