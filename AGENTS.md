# Centimane repository entry

## Codex routing

This section applies to Codex only. Claude uses the routing in `CLAUDE.md` and imports the
shared repository guidance below.

Invoke the installed Centimane Orchestrate skill for coordination and the installed Centimane Adopt
skill for adoption. Confirm that the host resolves both skills and the registered native roles
from the selected marketplace package. Route Product discovery to Analyst and Elicit after
establishing role discovery and model selection.

## Set up a packaged development checkout

Use a checkout at the approved revision containing the committed marketplace package.
For a new clone, set `source` to the approved repository URL or checkout, `checkout` to the
new clone's path and `revision` to the approved revision.

```sh
git clone --no-checkout --no-hardlinks "$source" "$checkout" &&
  git -C "$checkout" switch --detach "$revision" &&
  git -C "$checkout" rev-parse HEAD
```

Install native OKF 0.7.0 or later and make the matching user CLI available on `PATH`. To build
the CLI using Rust, run these commands from the new checkout in the shell that will start the host.

```sh
okf --version &&
  cargo build --locked --manifest-path cli/Cargo.toml &&
  export PATH="$PWD/cli/target/debug:$PATH" &&
  centimane --version
```

The checkout root is the source for `centimane@centimane`. The Codex catalog is
`.agents/plugins/marketplace.json`. In an approved configuration, from the checkout run:

```sh
codex plugin marketplace add "$PWD" &&
  codex plugin add centimane@centimane
```

Open a fresh session in the checkout, invoke the installed Centimane Adopt skill and follow it to register
packaged roles at the approved scope. Use one Centimane installation in that session. Confirm the
package root and origin, its version, the discovered skill and a linked resource, and the native
role's source. For Claude Code, follow
[the Claude routing](CLAUDE.md#claude-routing).

Use Adopt to check the target's enrolled model-selection policy and preserve applicable owner choices.
Where a host has no applicable pair, obtain the owner's model and effort before managed delegation.
The [adoption guide](package/harness-src/resources/distribution/README.md#adopt-from-a-marketplace)
explains role registration and the model-selection examples.

## Refresh a packaged development checkout

Fetch and review the intended revision and package. In the marketplace source checkout, switch
to that revision with `git switch --detach "$revision"`. For a Codex marketplace registered
from a local directory, repeat `codex plugin add centimane@centimane` in the approved host
configuration to refresh the cached package. For a Git marketplace, use
`codex plugin marketplace upgrade centimane` and check which package the manager
installed. For Claude Code, follow [the refresh steps](CLAUDE.md#refresh-the-claude-code-package).

Keep the target's settings and OKF registrations. In a fresh session, verify the package origin,
the revision or version, the discovered skill, a linked resource and the native role.
For Codex, run the registration step in Adopt against the verified replacement package root at
the same scope. It refreshes the existing role link even if the previous cached package is gone.
Reopen the session after registration. Reconcile any same-ID role or skill from an old
cache or local tree before managed work.

A commit that changes `plugins/centimane/` usually keeps the plugin version, so the Codex cache
can go stale without a revision switch. Before a Codex session that relies on the package, compare
the installed cache with `diff -rq` against `plugins/centimane/`. On a mismatch, repeat the
directory refresh and Adopt registration above, then compare again. Complete package edits before
qualification runs. Record the cache-to-candidate comparison immediately before and after each run;
credit the observation to that candidate only when both comparisons match. If the package changes
or either comparison differs, refresh as needed and repeat the affected qualification.

# Repository guidance

## Purpose and authority

Start with `README.md` and the Product intent. Inspect Git status and preserve user edits.
Use Product for purpose, behavior and design, and use the canonical Centimane assets for working
skill procedures.
Record proposals as proposals and keep evidence scoped to the behavior actually observed.

## Knowledge bundles and assets

`okf-catalog.yaml` registers `product.main` at `product/`, `planning.main` at `planning/`, and
`harness.assets` at `package/harness-src/`. Product is the catalog default. Select Planning
with `--bundle-id planning.main` and Centimane assets with `--bundle-id harness.assets`. Worktrees
must share the canonical writable Planning root. Product ingestion materializes knowledge under
semantic layer directories, starting with `product/intent/`. Load the selected bundle's manifest
guidance. Review status remains explicit.
Product owns the Centimane development specification. Skills own their operational procedures.

When a user refers to product knowledge, the product knowledge base, or the product KB, use the
project's registered Product bundle. Interpret an unqualified KB from its context, which may identify
a different knowledge bundle.

Use native OKF directly for knowledge work. For a Product review, load
`okf --bundle-id product.main bundle context --operation search --format agent` and start with
`review-intent`.
Select the bundle for each task and follow its guidance.

`package/harness.yaml` configures the distribution inputs for both hosts. Canonical runtime assets
stay in `package/harness-src/`. After editing the canonical inputs, run
`python3 scripts/package-harness.py --output "$output"` with a new output directory outside
the checkout. Use the candidate after a successful build. The Centimane checkout's own Git-tracked
repository entries are edited directly when the assignment includes them.

For each authorized marketplace destination, compare its bytes and executable mode with the
candidate and the trusted prior generated state. Preserve divergent or unknown destinations
for reconciliation. Use `python3 scripts/package-harness.py` to apply a reviewed complete
marketplace candidate when its changes are in scope. Apply only authorized paths and check that
the intended files match the candidate. Inspect the Git diff and run
`python3 scripts/package-harness.py --check` for the full generated package. A fresh host session
can observe discovery after the selected package is installed.

See the command's `--help` for maintainer dependencies. A local build updates the checkout's
marketplace files. Use the selected host to check discovery after selecting the candidate.
Skills contain their own operational procedures and selected task aids. Centimane development
specifications live in Product; they are not copied into rendered skill references. Load the
selected consumer Product and Planning guidance for the actual assignment. Inspect the generated
role and skill files before claiming delivery.

## Current working direction

Use native OKF and ordinary Git for current Product and Planning work. Before designing a wrapper,
identify a real, repeated task with a demonstrated cost and compare the same outcome using the
existing tools. Review earlier contracts and designs for obligations that affect the selected work
or for evidence of what the previous design did.

Use direct edits for routine changes. For a catalog default change, inspect the diff and check
which bundle an ordinary OKF lookup selects. When updating an installed skill, check that the
installed copy matches its source. Create Planning records when they serve an actual coordination
need.

For an ambiguous rule or guidance change, ask whether the target is this repository's local
guidance or the canonical harness source. Identify the canonical harness source as the default
and resolve the target before invoking a guidance-writing workflow. Proceed directly when the
target is clear.

Refine the Planning model from a task that already needs coordination. Carry it out with native OKF
and Git. For each proposed field or relationship, identify who reads it and which decision it
changes. For each proposed guard, identify a concrete mistake the existing tools leave exposed.

Preserve separate Product and Planning bundles, existing role write scopes and human decisions.
Check affected references before moving or removing a concept. Resolve any actual outstanding
ownership with the people or agents responsible.

## Development and delegation

Implementation, parallel work and logical Git checkpoint commits are authorized. The main session
stages and commits verified candidates unchanged, as the coordination model states. Workers own
disjoint assigned files and commit only when their assignment authorizes it. This is an advisory
repository convention. For parallel work, the repository convention is a shallow coordinator/worker
hierarchy with up to nine agents, including the main session. Use fresh contexts. Assess the assignment with
[task complexity](guidance/task-complexity.md), then apply the target's
[model-selection guidance](guidance/model-selection.md) to select the model and effort for the host.
Only the owner or an authorized human delegate may approve an override in the assignment.
Reviewers must not claim independent review of their own work. Use separate target directories for
alternate source snapshots. Commit each coherent tested chunk before a substantial new wave; near
30 minutes without a clean boundary, checkpoint WIP with actual failures and the next action.

When sharing a checkout and its index, coordinate staging and committing with the other writers.
Stage the checked candidate's explicit paths with `git add -- <paths>` and inspect the full
`git diff --cached` before committing. If it includes unrelated staged content, preserve the
other writer's index and worktree state and hold the commit until you can isolate the candidate.
Recheck the branch and tip after an authorized operation that can move HEAD before committing
or handing off.

When a branch lands on `main`, squash it into one commit. Use a few squashed commits when the
changes are unrelated or really large. These landing commits are distinct from feature checkpoints.
Follow the Orchestrator role's evidence cleanup before staging the landing.
Write an imperative subject that names the delivered capability and its scope. Group the body
under short, descriptive headings for the areas a maintainer would look up. Under each heading,
use bullets to explain what a user or operator can do, naming commands and other public interfaces
where they make the behavior concrete. Include compatibility, recovery or rollout boundaries when
they affect use. Where verification matters, describe the scenarios exercised, the outcomes observed
and any limits on that evidence. Summarize the delivered behavior without replaying branch history.

Every landing on `main` runs the **Validate and release** workflow in `.github/workflows/release.yml`;
a pull request also builds and smoke-tests the CLI on all four targets. A landing that keeps the
version publishes nothing. A landing that raises the version in `cli/Cargo.toml` is the release:
use the subject `Release <version>: <delivered capability>`, include `releases/<version>.md`, and
the workflow tags that exact commit and publishes the downloads. Prepare it with the
[release steps](product/technical-design/runtime/harness-distribution.md#land-changes-on-the-default-branch).
Never move a published tag; release a new version instead. Releasing needs the owner's approval.

Refine Product information with native OKF. The legacy CLI has been removed. Defer technical
design and replacement implementation until Product refinement establishes the need.

## Host and transfer boundaries

Use isolated fixtures for adoption tests and host acceptance. Repository-local bootstrap is
authorized for this checkout. Keep global configuration, project trust and plugin installation
within the explicit approval for the target and host. Temporary Codex plugin installation was
declined. Check host discovery separately when activation is in scope.

Any investigation of the upstream OKF repository must use a read-only delegated agent. Never modify
upstream source. Native capability inspection and component tests are not host or release acceptance.

## Formatting and validation

Use the native OKF formatter for bundle concepts. YAML, including Markdown frontmatter, uses block
style for nonempty collections and readable multiline strings; retain quotes required for string
types. Empty `[]` and `{}` are valid. When authoring TOML with multiline text, use native multiline
strings where suitable and preserve the exact parsed value. Use 100-column prose while preserving
semantic structures, URLs, tables and fences.
Store machine-readable evidence in structured frontmatter, not custom body blocks or inferred
approvals. Generated result summaries must agree with the review they summarize.

For changed documentation, check links, anchors, schemas, examples and stale rules; run
`git diff --check`. For Product and skill changes, validate the affected OKF bundles.
Report concise outcomes and limitations. Keep current documentation and useful development assets.
Choose acceptance scenarios from the behavior under review and exercise its real user path.

## Design and review discipline

Start from the user scenario and the maintained intent before choosing an interface or editing code.
Inspect existing commands, schemas and skills before adding a binary, state file or workflow step.
Prefer the smallest sufficient input; do not require an authorization document for ordinary task
permission. Keep behavioral contracts separate from CLI examples, implementation status and history.
Reconcile affected code, schemas, help and skills together, and test the public user path rather than
only helper mechanics. A review or passing test suite is not evidence that the design meets intent.
Product ingestion and Planning work creation remain separate gradual steps, starting from agreed
intent; do not backfill records during bootstrap.
