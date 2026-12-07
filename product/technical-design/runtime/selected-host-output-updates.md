---
type: TechnicalDesign
title: Selected host output updates
description: >-
  Apply and recover an authorized set of generated repository host files using a known
  baseline.
refinement: Sketched
realizes:
- /architecture/assets/composition
- /architecture/assets/inspection
- /architecture/coordination/workflow
status: draft
---
# Selected host output updates

The Builder applies a [rendered candidate](assets-and-hosts.md#rendered-candidate) to the
repository paths named in the assignment. Use ordinary Git and file operations. The assignment
establishes one writer for these paths and identifies any holds or protected operations that
affect them. Work that needs a shared guarantee decision or coordination between dependent
contributors follows [managed delivery](../../capabilities/delivery/variants/managed-delivery.md).

## Compare and apply

For each authorized destination, compare the current state with the intended candidate and a trusted
prior generated state. A known Git revision or a prior render tied to its source and configuration
can supply that baseline. A clean Git status alone does not establish that a file is a known
generated baseline. A missing path is a valid prior state when the assignment covers creating a
known new output.

Use the comparison dispositions to decide which authorized paths to skip, apply or preserve.
Inspect all selected paths before applying. Recheck the destination against the trusted baseline
immediately before writing. Stop changes that depend on a conflicting path. Handle any requested
removal explicitly in its assignment.
[Selected output comparison agreement](../../architecture/assets/inspection.md#selected-output-comparison)

### Proposed read-only comparison

Use operation `selected-output-comparison` in the prototype exchange. Supply one `scope` entry with
`repository`, `candidate`, and optional `baseline` as either `{ "revision": "…" }` or
`{ "candidate": "…" }`. Supply `input.paths` as a list of unique repository-relative paths.
An omitted baseline denotes unavailable evidence. A path known absent in an established baseline
can establish creation. Supply a successful render for each candidate input.

Rendering those candidates requires choosing a host. The proposed `host-output-comparison`
diagnostic consumes the resulting candidates and explicit paths. A host option adds no scope
to this comparison. A single request can compare paths generated for different hosts.

Return `result.paths` with one row per selected path and a `disposition` of `already-current`,
`matches-baseline`, `divergent`, `baseline-unknown`, `no-intended-file`, `unsafe`, or
`unreadable`. Each row includes `path`, `reason`, and its available `live`, `intended`, and
`baseline` observations. An observation identifies its source and whether the file is present.
A present observation includes its executable bit. Omit unavailable facts with a reason. For
equality the classifier consumes exact bytes and the executable bit for regular files, or a
known-absent observation. A comparison never follows a symlink as an ordinary output file.

Use `selected_git_apply_resumes_and_preserves_divergent_files` in `cli/tests/render.rs` as the
starting fixture for the public comparison. The input owner follows the root-bound path checks in
`Directory` in `cli/src/scratch.rs` when adding contained reads, and uses Git tree mode plus raw
blob bytes for a revision. Read both without writing output. The report owner classifies the observations
using the [comparison agreement](../../architecture/assets/inspection.md#selected-output-comparison)
and uses only the supplied candidates and paths.

Compare with the Git and file operations below on the same inputs. Exercise an already-current file,
a mode-only delta, a baseline match, expected creation, unavailable baseline, a divergent local
edit, an omitted path and a symlink or alias. Repeat after an authorized partial application and
verify that the reported dispositions reflect the new live state. Check that the comparison leaves
candidate and repository bytes and modes unchanged. Adopt the comparison only if it preserves the
established decisions and removes repeated manual comparison or classification. Keep applying
changes in the existing authorized workflow.
If adopted, use the selected mode-only and divergent paths for the flag and JSON equivalence
check. [Public input and output checks](cli.md#equivalent-inputs-and-reports)

For the shared mode-only case put nonexecutable `.agents/skills/project-test/scripts/check.dat`
on disk and in the prior candidate. Give the intended candidate the same bytes with the
executable bit set. Expect
`matches-baseline`. After the authorized writer changes the mode, rerun the same request and
expect `already-current`. Change the live bytes instead and expect `divergent`. Treating equal
bytes as sufficient would misclassify the first response.

## Resume and verify

After an interruption, establish who owns the selected destinations and inspect their current state
before retrying. Compare against the same candidate and baseline. Files already matching the
candidate need no further write. Apply remaining eligible changes and preserve divergence. If source
inputs changed or the intended candidate cannot be recovered, assess a fresh candidate against the
actual effects before continuing. A multi-file application may leave some paths updated when others
are unresolved.

Check the installed bytes and applicable modes against the candidate and inspect the Git diff. In a
handoff, identify the candidate, paths changed or blocked, and checks actually performed. When
another actor depends on the outcome after the assignment ends, retain only the relevant facts in
the existing delivery context. Use a fresh host session to establish discovery or execution when the
request calls for it.

## Command walkthrough

Start with a [successful render](assets-and-hosts.md#repository-render-command) and keep
`repo`, `scratch`, and `candidate` from that shell. These Git commands apply only the two named
Survey files. The example assumes two existing regular, non-executable destination files and a
trusted generated baseline at `HEAD`. Before using it, confirm that both parent paths stay inside
the repository and resolve the destinations to distinct output files. The shell checks below
inspect the destination entries themselves. If the render changes a required resource, include it
in the assignment and compare it before applying the dependent skill. Preserve installed files when
prior ownership or state cannot be established.

Use Bash or Zsh. Record the baseline and assigned paths once:

```bash
base=$(git -C "$repo" rev-parse HEAD)
paths=(.agents/skills/survey/SKILL.md .claude/skills/survey/SKILL.md)
```

Inspect the changes to the canonical source and live destinations. Prepare and review a patch for
each selected output:

```bash
git -C "$repo" status --short
git -C "$repo" diff "$base" -- package/harness-src/skills/survey.md "${paths[@]}"

(
  set -eu
  for relative_file in "${paths[@]}"; do
    live="$repo/$relative_file"
    intended="$candidate/$relative_file"
    prior="$scratch/prior/$relative_file"
    patch="$scratch/patches/$relative_file.patch"
    test "$(git -C "$repo" ls-tree --format='%(objectmode)' "$base" -- "$relative_file")" = 100644
    test -f "$live" && test ! -L "$live" && test ! -x "$live" || exit 1
    test -f "$intended" && test ! -L "$intended" && test ! -x "$intended" || exit 1
    mkdir -p "$(dirname "$prior")" "$(dirname "$patch")"
    git -C "$repo" show "$base:$relative_file" > "$prior"
    if ! cmp -s "$live" "$prior" && ! cmp -s "$live" "$intended"; then
      printf 'Preserve divergent file: %s\n' "$relative_file" >&2
      exit 1
    fi
    if (cd "$scratch" && git diff --no-index --no-ext-diff --binary \
        --src-prefix=a/ --dst-prefix=b/ -- "prior/$relative_file" "candidate/$relative_file") > "$patch"; then
      :
    else
      test "$?" -eq 1
    fi
    cat "$patch"
  done
)
```

Continue only if the comparison succeeded and you reviewed both patches. Recheck each destination
immediately before applying its patch. `-p2` strips the `a/prior/` and `b/candidate/` prefixes so the
patch addresses the original repository-relative path.

```bash
(
  set -eu
  for relative_file in "${paths[@]}"; do
    live="$repo/$relative_file"
    intended="$candidate/$relative_file"
    prior="$scratch/prior/$relative_file"
    patch="$scratch/patches/$relative_file.patch"
    test -f "$live" && test ! -L "$live" && test ! -x "$live" || exit 1
    if cmp -s "$live" "$intended"; then continue; fi
    if ! cmp -s "$live" "$prior"; then
      printf 'Preserve divergent file: %s\n' "$relative_file" >&2
      exit 1
    fi
    git -C "$repo" apply --check -p2 --whitespace=nowarn "$patch"
    git -C "$repo" apply -p2 --whitespace=nowarn "$patch"
    cmp "$live" "$intended"
  done
  git -C "$repo" diff --check -- package/harness-src/skills/survey.md "${paths[@]}"
  git -C "$repo" diff "$base" -- "${paths[@]}"
)
```

After an interruption, retain the original `base` and scratch directory, reestablish writer
ownership, and repeat the compare and apply steps against those same inputs. Review the results
before moving to dependent work. A request that includes host discovery can use a fresh Codex
session (`codex -C "$repo"`) or Claude Code session (`(cd "$repo" && claude)`) in an authorized
checkout or adoption fixture. Observe the host discovering or exercising the selected skill via
its native mechanism. If checking a role binding, observe the selected role and effective binding.
Session launch and file visibility alone provide no evidence of skill loading.

## Acceptance scenarios

- Apply an authorized [direct correction](../../capabilities/delivery/variants/direct-correction.md)
  to a canonical skill. Verify the corrected Codex and Claude outputs against the rendered
  candidate and preserve an unrelated local edit.
- Repeat the application against the same candidate. Observe no file writes.
- Attempt an update when a selected destination contains a divergent edit or has an unknown
  baseline. Preserve that destination and identify the unresolved change.
- Interrupt an update after one selected file. Resume with the same candidate, skip the completed
  file, and update a remaining baseline match. If the remaining file has changed, preserve it.
- When checking adoption, observe the selected asset in a fresh session for each host in scope.
  Record that observation separately from the file comparison.

## Design basis

The file comparison adapts the earlier bounded rebuild recovery design to a direct assignment with
one writer. The prior generated state and the candidate supply the comparison.
