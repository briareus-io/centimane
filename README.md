# Centimane

Centimane (SEN-ti-mayn) helps people and agents develop software using shared product knowledge
and coordinated delivery. It delivers shared skills and roles through a Git marketplace for
Codex and Claude Code.

For example, you can ask an agent to extract an agreed requirement from a design note, then ask a
fresh session to find that requirement and its source before changing the software.

The name comes from the hundred-handed giants of Greek mythology, including Briareus.

## Install Centimane

### Centimane CLI

Install the [native OKF CLI](https://github.com/briareus-io/okf/releases) 0.7.0 or later
for your Unix platform and put it on `PATH`. The optional host OKF plugin also needs version
0.7.0 or later.

From the [Centimane release downloads](https://github.com/briareus-io/centimane/releases), select
a release that lists your platform and host. Enter its numeric version when prompted, such as the
digits following the `v` in its release tag.

```sh
printf 'Centimane release version: '
read -r centimane_version
curl --fail --location --proto '=https' --proto-redir '=https' \
  "https://github.com/briareus-io/centimane/releases/download/v${centimane_version}/install.sh" \
  -o install.sh
```

Review the downloaded file, then install that same version:

```sh
sh install.sh "$centimane_version"
```

The installer detects your platform (macOS or Linux, x86_64 or ARM64), verifies the archive
checksum, checks that the binary reports the selected version and installs it to `~/.local/bin`.
It needs curl, tar, and sha256sum or shasum. Supply a second argument to choose another
installation directory. To update or roll back, select that release's version. It does not edit
shell configuration or use administrator privileges. macOS binaries are signed and notarized;
Linux binaries are statically linked.

To install manually instead, download `centimane-<version>-<target-triple>.tar.gz` and
`SHA256SUMS` from the release. In the download directory, set `archive` to the exact filename.

```sh
archive='centimane-<version>-<target-triple>.tar.gz'
if checksum=$(awk -v archive="$archive" '$2 == archive' SHA256SUMS) && [ -n "$checksum" ]; then
  if [ "$(uname -s)" = Darwin ]; then
    printf '%s\n' "$checksum" | shasum -a 256 -c -
  else
    printf '%s\n' "$checksum" | sha256sum -c -
  fi
else
  printf 'Missing checksum for %s\n' "$archive" >&2
  false
fi
```

After verification succeeds, extract `centimane` from the archive and put it on your `PATH`. Run `centimane --version` to confirm the selected version. If there is no binary archive for
your platform, see the [source build instructions](#local-centimane-setup).

In the shell that will start your host, check both executables.

```sh
okf --version && centimane --version
```

### Marketplace

From the project where you want to use Centimane, select the marketplace. Use the distribution
repository below, or set the variable to your approved marketplace checkout.

```sh
marketplace_source=https://github.com/briareus-io/centimane.git
```

**Claude Code.** Register the marketplace and install the plugin in project scope.

```sh
claude plugin marketplace add "$marketplace_source" --scope project &&
  claude plugin install centimane@centimane --scope project
```

Open a fresh Claude Code session in the project and invoke `/centimane:adopt`. Have Adopt confirm
the package and a qualified role such as `centimane:advisor`.

**Codex.** Use your selected host configuration. Role registration needs Python 3.11 or later.

```sh
codex plugin marketplace add "$marketplace_source" &&
  codex plugin add centimane@centimane
```

Open a fresh project session and invoke `$centimane:adopt`. Choose project or personal scope for
its role registration helper. After registration, reopen the project and ask Adopt to confirm the
packaged roles. For upgrades or migration, see the
[adoption guide](package/harness-src/resources/distribution/README.md#adopt-from-a-marketplace).

### Capture one requirement

In the target project, select one short document that states an agreed requirement. Ask Adopt
to prepare the Product bundle and check model selection for your host. If the project has no
applicable model and effort, give Adopt your choice. Then give Orchestrate a task like this,
substituting your document and requirement.

> Use Ingest to capture the agreed requirement about paid invoices from our billing design note
> in Product. Link its source and flag anything the note leaves open. Give me the bundle ID
> and concept ID so I can find the requirement again.

Open a fresh session in that project. Paste the returned IDs into
`okf --bundle-id BUNDLE_ID show CONCEPT_ID` and check the requirement and its source together.
The [Product setup guide](package/harness-src/resources/distribution/README.md#define-the-product)
also covers starting from an owner's intent. Add Planning when a task needs a handoff or dependency.

### Project customization

Register participating bundles as `guidance.<name>` in the target repository's root
`okf-catalog.yaml`. Browse the available consultations and enrolled rules with
`centimane guidance list --target "$PWD"`, author typed rules for specific workflow decisions and
check their enrollment with `centimane guidance check --target "$PWD"`. A target can combine
separately owned local and shared guidance.
The [adoption guide](package/harness-src/resources/distribution/README.md#add-project-guidance)
includes a complete catalog, ontology and rule example.

## Develop Centimane

[A lighter development harness](product/intent/lighter-harness.md) explains the goals for maintainability
and project-specific extensions. The [repository development guidance](AGENTS.md#current-working-direction) covers current
tooling and Planning choices.

Start with [Centimane purpose and scope](product/intent/harness.md). The Product bundle guidance
lists the presets for reviewing Intent, Behavior, Architecture and Implementation. Refine Product
before deciding whether a repeated task warrants a Centimane function over native OKF or Git, as
[Centimane functions and base tooling](product/architecture/coordination/workflow.md#centimane-functions-and-base-tooling)
describes.

Semantic consistency audits use the existing Survey skill; Orchestrate coordinates Centimane skill
evaluation with the assigned actors. Their
[focused procedures](product/architecture/coordination/skill-composition.md#semantic-consistency-audits-and-skill-evaluation)
add no commands, roles or routine gates. Authored guidance does not establish native host acceptance.

Ask Orchestrate to review a candidate from independent perspectives. The
[assurance guidance](product/architecture/knowledge-model/product-assurance.md#producer-checks-and-independent-review)
suggests review questions for each layer, and the
[review procedure](package/harness-src/resources/procedures/independent-review.md) explains how to
choose reviewers and combine their findings.

Use the [Knowledge organization skill](package/harness-src/skills/knowledge-organization.md) to
decide where claims belong, which concepts to split or merge, and which relationships to record.
Ingest uses this skill for classification. Refine, Survey and Sync load it when their assignments
need that guidance.

## Repository layout

| Directory | Contents |
| --- | --- |
| `cli/` | Rust CLI for project guidance and Planning |
| `package/` | Distribution configuration and canonical operational Centimane assets |
| `plugins/centimane/` | Generated Git marketplace package for both hosts |
| `product/`, `planning/` | Separate Product development knowledge and Planning execution bundles |

Product specifications guide development of Centimane. Consumer skills carry their operational
instructions directly; they do not require this repository's Product specification or copies of it.
Repository implementation planning remains separate from consumer runtime guidance.

## Local Centimane setup

Select a checkout revision containing the committed package. Follow the
[development bootstrap](AGENTS.md#set-up-a-packaged-development-checkout) and
[Claude Code setup](CLAUDE.md#claude-routing) for your host. To install the user CLI from the
checkout, use Rust 1.98 or later and run `cargo install --locked --path cli`.

The maintainers' package inputs are in `package/`. Edit the canonical assets in
`package/harness-src/` and edit the repository entries, `AGENTS.md` and `CLAUDE.md`, directly.
From the checkout root, use Python 3.11 or later and native OKF 0.7.0 or later. Create or
select a Python virtual environment outside the checkout, install the dependencies shown by
`python3 scripts/package-harness.py --help`, and use that environment's interpreter for both
commands.

```sh
python3 scripts/package-harness.py
python3 scripts/package-harness.py --check
```

The build updates the Git marketplace catalogs and `plugins/centimane/`. To inspect a candidate
before applying generated changes, pass `--output` with a new directory outside the checkout.
In-place builds compare generated destinations with the Git index. Before rebuilding after a new
source edit, review and stage the previous generated output. Review the resulting diff, run
`--check`, and exercise the selected package in a fresh host session. Commit the source and
generated changes together.

## CLI reference

Run `centimane plan --help` to list Planning commands and `centimane plan COMMAND --help`
for required arguments, JSON input where supported, and output options.

| Centimane command | Purpose |
| --- | --- |
| `centimane guidance list` | Browse shared and project consultations and enrolled rules without a decision key. |
| `centimane guidance check` | Validate target guidance and shortlist rules for imminent workflow decisions. |
| `centimane plan add` | Preview and create one WorkItem or Increment with its ID reservation. |
| `centimane plan context` | Read a selected WorkItem brief and its declared passages. |
| `centimane plan depend` | Inspect who a WorkItem or Increment waits on and who waits on it, or change its prerequisites after a cycle check. |
| `centimane plan prepare-dispatch` | Prepare selected WorkItem handoffs and assess whether they can start together using current execution evidence. |
| `centimane plan retirement-preflight` | Report incoming references in the selected Planning bundle and compare designated final bytes with a local Git revision. |
| `centimane plan start` | Record confirmed starts and applicable owning Increment transitions against a checked Planning baseline. |
| `centimane plan complete` | Record a checked WorkItem or Increment outcome and preserve its evidence. |
| `centimane plan available` | Report recorded prerequisites for Planned WorkItems. Use `--compact` to scan a bundle or Increment and `--record` to explain one item. |
| `centimane plan check` | Find plan cycles and duplicate Planning IDs, inspect waves, and compare declared writes for selected WorkItem pairs. |
| `centimane plan parallel` | Suggest compatible WorkItem batches for free builder slots, with confirmed and conditional results. |
| `centimane plan scope` | Trace a WorkItem’s Product scope through each Specification, or find contributions and Increment selections that reach an exact design in the selected plan. |

For retirement preflight paths beginning with `--`, attach the value to its option, for example
`--final-file=--record.md`.

The native catalog defaults to `product.main`. Select Planning with `--bundle-id planning.main`
and Centimane assets with `--bundle-id harness.assets`. Planning declares WorkItem, Increment,
Defect and Lesson records and the `PlanningIdentityReservations` metadata used by Add.
Use `okf --bundle-id planning.main list --full-scan` to see its current records. To read an
assignment, set `work_item` to the Planning ID or exact concept path and run from the consumer
checkout:

```sh
centimane plan context --bundle-id planning.main --record "$work_item"
```

Check the reported scope and any unavailable readings. The `plan-work` skill prepares managed
work, and the Planning walkthrough shows how to record, hand off and close it.
[Plan work skill](package/harness-src/skills/plan-work.md) ·
[Planning with native OKF and Git](product/technical-design/knowledge/planning-workflow.md).

The Planning guidance selects instructions for the operations you intend to perform. To discover
the Increment checkpoint workflow and its saved query in this checkout, run:

```sh
okf --bundle-id planning.main bundle context --workflow increment-checkpoint --format agent
```

The context describes the workflow. Run the displayed saved query separately.
[Adoption guide](package/harness-src/resources/distribution/README.md)
· [Onboard across repositories and sessions](package/harness-src/resources/distribution/README.md#onboard-across-repositories-and-sessions)

Run the CLI tests from the repository root with `cargo test --locked --manifest-path cli/Cargo.toml`.
`rust-toolchain.toml` pins the compiler. Use the packaging environment to run
`PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s scripts/tests` for the
package, release and Planning checks. The [release process](product/technical-design/runtime/harness-distribution.md#release-inputs-and-publication) describes the CI
workflow, landing changes on `main` and publishing a version.

### Check a local CLI candidate

Treat the entire [project guidance procedure](package/harness-src/resources/procedures/project-guidance.md)
as a CLI build input. [The guidance parser](cli/src/guidance/rules.rs) embeds the file with
`include_str!`. Rebuild for prose edits as well as changes to the decision table, even when the
files under `cli/`, version text and guidance output are unchanged.

From the exact candidate checkout, build into a fresh Cargo target directory. This example
selects the resulting executable on fixture PATH in a subshell and checks the checkout's enrolled
guidance. Use the intended shell to resolve `centimane` and compare its bytes with the selected
artifact before relying on its output.

```sh
candidate_target=$(mktemp -d) &&
  CARGO_TARGET_DIR="$candidate_target" \
    cargo build --locked --release --manifest-path cli/Cargo.toml &&
  (
    export PATH="$candidate_target/release:$PATH"
    resolved_centimane=$(command -v centimane) &&
      cmp -s "$candidate_target/release/centimane" "$resolved_centimane" &&
      centimane guidance list --target "$PWD" &&
      centimane guidance check --target "$PWD" --consumer build --decision acceptance-check
  )
```

Record the exact source revision, release-profile artifact, shell and PATH, resolved executable
and byte comparison. Record the keyless listing and known-decision check separately. A missing or
byte-different executable holds any result that depends on the selected artifact. For a change to
the decision table, exercise the affected row in both listing and checking.

Use the [release qualification procedure](product/technical-design/runtime/harness-distribution.md#release-qualification)
for distribution archives and fresh-host checks. The subshell keeps executable selection local to
the fixture.

### Check guidance lookup order in a host trial

Use a disposable project with a Planning WorkItem, a declared Product reading and one enrolled
guidance rule for a different decision. Leave the model and effort unset in the project and the
request. Load the candidate skill before inspecting the fixture. Ask Orchestrate to prepare the
WorkItem and send an Explorer to check the requirement. The handoff should include the reading,
and the agent should ask for a model and effort before dispatch.

Capture that single session with Claude Code's verbose stream JSON or Codex's JSON event output.
Set `trace` to its JSONL file, `target` to the absolute project path, and `guidance_root` to the
fixture's enrolled directory. Set `package_root` to the candidate plugin directory so the checker
can recognize reads of the workflow itself.

```sh
python3 scripts/check-guidance-lookup-trace.py --host claude-code \
  --trace "$trace" --target "$target" --guidance-root "$guidance_root" \
  --installed-package "$package_root"
```

Use `--host codex` for Codex and repeat `--guidance-root` for each enrolled directory.
An inconclusive result needs inspection of the named events. Check the agent's final account
against the observed accesses. Any managed launch in this scenario is a failure.
Keep the trace private to the trial.

## Working on Product

Use native OKF from this checkout. Load the Product bundle's review guidance and open the root intent.

```sh
okf --bundle-id product.main bundle context --operation search --format agent
okf --bundle-id product.main search --preset review-intent --view product-review --full-scan
okf --bundle-id product.main show intent/harness
```

Use `review-implementation` to find technical designs and any active bounded Specifications.
Browse the [technical designs](product/technical-design/) for existing workflows. Planning
lists the [retired Specifications](planning/index.md#retired-product-specifications).

## License

Centimane is available under the [MIT License](LICENSE).
