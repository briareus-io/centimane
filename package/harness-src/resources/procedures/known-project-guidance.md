---
type: Guidance
title: Resolve known project guidance
description: Check, read and apply project guidance for the decision keys named by a skill.
sources:
- resource: okf://product.main/technical-design/runtime/project-guidance.md
  id: project-guidance-design
---
# Resolve known project guidance

## Check the imminent decisions

Use the repository that owns the decision. Set `target` to its absolute root, `consumer` to the
consulting skill's canonical ID, and `decision` to the key named by that skill. Honor any
[early lookup](project-guidance.md#look-up-project-decisions-early) required by your skill or handoff.
Use that lookup before broad inspection if enrolled roots are unknown. Consult before the affected
action. Run one `check` for the same consumer and repeat `--decision` for every imminent key. Do not
run one call per key or loop over the keys in a shell.

Confirmed absence of `$target/okf-catalog.yaml` establishes no enrollment without either CLI.
When the catalog exists, use the installed checker even if the catalog appears to enroll no
`guidance.*` bundles.

```sh
centimane guidance check --target "$target" --consumer "$consumer" --decision "$decision" --json
```

`unenrolled` means no enrolled guidance applies. `ready` supplies the structurally checked target,
bundle IDs, effective roots, versions, native instructions and shortlist for the requested decision
scope. A partial early listing may still have a ready check for unrelated keys; use the strict check
for the affected keys as in
[Act on a partial listing](project-guidance.md#act-on-a-partial-listing).
Follow the native instructions for their source and operation. If the catalog is unreadable,
the checker unavailable,
or the check unresolved, follow [enrollment recovery](project-guidance.md#recover-an-unresolved-enrollment-check)
before acting on the affected decision.

## Read the applicable rules

Screen each `ready` candidate against `applies_when` and `paths`. A path matches the hinted file or
falls under the hinted directory. Skip known exclusions and unrelated bodies unless an applicable
rule names one as a governing source. Read the complete rule when its body can decide uncertain
applicability. For each applicable rule, read its complete body and frontmatter and identify its
effect, recipients and required governing passages, including its `rule_refs`. Use the returned
bundle and ID separately, with the target's catalog, and confirm the checked root and version.

```sh
(cd "$target" && okf --catalog "$target/okf-catalog.yaml" --bundle-id "$bundle" show "$id")
```

Reuse a rule body and governing passages already read in this context under the conditions for
[reusing a checked result](project-guidance.md#refresh-a-checked-decision). Reread them after
context loss, a relevant edit, an unexplained change, a handoff with uncertain freshness or a
changed check result.

Resolve required references with a successful native read of the exact qualified owning concept or
an already authorized fallback. For a required heading, pass its full JSON path from the document
title to `show --section` and require exit zero with the requested content. See
[governing references](project-guidance.md#read-governing-references) for owning-bundle context,
typed relationships and alternatives.

## Apply and report

Use the shared default, where one exists, after establishing that no project rule applies. Follow
independently applicable repository and selected bundle instructions. Apply compatible obligations
together and use alternatives only within their explicit permission and the existing role, task and
repository authority. Confirm that any required supporting skill resolves in the target host. If it
is unavailable, use its permitted fallback when one applies. For any governing fact, source,
heading, skill or conflict that remains unresolved,
[report the held decision](project-guidance.md#report-a-held-decision) and continue independent work.

When reporting the decision, name the target, governing locator or entry passage, applicability, and
the resulting action. For downstream work, [carry the guidance in the handoff](project-guidance.md#carry-guidance-in-a-handoff).
When reusing a prior check, [confirm freshness](project-guidance.md#refresh-a-checked-decision).
