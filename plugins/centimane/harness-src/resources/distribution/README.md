---
type: Guidance
title: Centimane adoption and project setup
description: Adopt the marketplace package and prepare project guidance, Product and Planning.
---
# Centimane adoption and project setup

If this is your first project, [install the marketplace package for your host](#adopt-from-a-marketplace),
[choose a model and effort](#choose-project-model-selection), then
[capture one requirement in Product](#define-the-product). For an existing project, start with the
registered bundles. [Add Planning](#prepare-planning) for coordinated work and
[upgrade a bundle ontology](#upgrade-a-packaged-ontology) when a package change calls for it.

## Add project guidance

You can use Centimane's shared workflow defaults where they exist without enrolling a guidance
bundle. [Managed dispatch](#choose-project-model-selection) still needs a model and effort.
Add a rule when a project requirement changes a specific decision, such as which compatibility
check to run. A bundle groups rules under common ownership and can give authors bundle-wide
instructions in its manifest. Give each decision-scoped rule one owning definition. When several
repositories share a rule, maintain it in one shared bundle and enroll that bundle in each target.

### Write your first rule

This example adds one compatibility rule to a receipt exporter. From the target repository root,
create `okf-catalog.yaml` with the following contents. If you already have a catalog, merge only
the `guidance.receipts` entry into its `bundles` map and retain its current default.

```yaml
catalog_version: 2
default_bundle: guidance.receipts
bundles:
  guidance.receipts:
    location:
      type: directory
      path: guidance
```

Create `guidance/okf-bundle.yaml` and copy the packaged
[guidance ontology](guidance-ontology.yaml) to `guidance/ontology.yaml`.

```yaml
manifest_version: 1
guidance:
  instructions: |
    Keep each rule scoped to the workflow decision it changes.
```

If the project already has an enrolled bundle that owns the rule, use its ID, manifest and ontology.

Before writing, find the decision your rule changes. List the consultations and enrolled rules
without a key.

```sh
centimane guidance list --target "$PWD"
```

The listing groups consultations by decision key, with the skills that consult it, when they
consult and how many enrolled rules already use it. The requirement here, running a compatibility
check on a changed receipt, matches `acceptance-check`, which Build and Verify consult before
choosing or judging a check. Reuse an existing key before inventing a project decision. A new
target lists the shared consultations with zero candidates. See
[Browse consultations and rules](#browse-consultations-and-rules) for narrowing and exact reads.

Read the bundle's guidance for the authoring operation. Then add the rule using the
`acceptance-check` decision.

```sh
okf --bundle-id guidance.receipts bundle context --operation add --format agent
okf --bundle-id guidance.receipts add receipt-check --type GuidanceRule \
  --title 'Check receipt compatibility with the previous reader' \
  --set 'owner=Export team' \
  --set 'applies_when=The change adds or changes fields in an exported receipt.' \
  --set effect=obligation \
  --set-yaml 'decisions=- acceptance-check' --body - <<'EOF'
# Check receipt compatibility with the previous reader

Run the retained prior-reader fixture on a newly exported receipt. Check that the reader
still interprets the receipt ID and amount as before.
EOF
```

`GuidanceRule` is the type. The title names the rule, `owner` names its maintainer,
`applies_when` describes which assignments it covers, `effect` makes the check an obligation,
and `decisions` says where a skill can find it. The body tells the skill what to check.

```sh
okf --bundle-id guidance.receipts bundle validate
okf --bundle-id guidance.receipts validate --profile bundle
okf --bundle-id guidance.receipts lint
centimane guidance list --target "$PWD" --decision acceptance-check
centimane guidance check --target "$PWD" --consumer verify --decision acceptance-check --json
okf --bundle-id guidance.receipts show /receipt-check
```

Expect the listing to show `/receipt-check` under `acceptance-check`. Expect `ready` from the check
with `/receipt-check` in the shortlist. Verify matches the condition against the
assignment and reads the rule before choosing the check. With `--decision acceptance-evidence`,
the same example returns `ready` with an empty shortlist. A validated empty shortlist or an
established `unenrolled` result lets the workflow use its applicable defaults. An invalid or
incomplete result leaves the dependent decision open until the problem is resolved.

See the [multi-bundle example](#example-catalog) for combining local and shared rules and linking
them to a governing Product contract.

### Browse consultations and rules

`centimane guidance list` is the entry point when you do not yet know the decision key. It is
read-only and takes no key. It validates enrolled rules as the authoring check does.

```sh
centimane guidance list --target "$PWD"
centimane guidance list --target "$PWD" --decision acceptance-check --json
centimane guidance list --target "$PWD" --consumer build --consumer verify
```

`--target` is the absolute repository root. Repeat `--consumer` for skills and `--decision` for
decision keys. Repeated values of one flag match any of them. Using both flags keeps the rows that
satisfy both. A key or skill that no declaration defines is an invalid invocation when every
enrolled bundle was examined, and a finding otherwise.

The result lists the shared consultations, any consultations declared by project skills, and
enrolled rule candidates. It lists no rule bodies. Each bundle line reports `complete`,
`unavailable`, `incomplete` or `invalid` coverage. Exit 0 means `ready` or `unenrolled`. Exit 1 means
`partial`: an enrolled bundle is unavailable, incompletely examined or invalid. Rows from healthy
bundles remain listed and findings name each gap. Use them to investigate and to continue
independent work.

Open a listed rule with the bundle and ID exactly as listed, in separate arguments.

```sh
okf --catalog "$PWD/okf-catalog.yaml" --bundle-id guidance.receipts show /receipt-check
```

A listing grants no default and does not replace the workflow's check. The consulting skill still
runs `centimane guidance check` with its own skill and the imminent decision keys, then reads the
applicable rules and their governing passages. A `ready` listing establishes only that the listed
scope passed the structural checks when you ran it. Run it again after edits.

The listing reports the starter routing fields. It does not apply or report facets that a bundle
defines. To narrow by a facet, see
[Add an optional query or facet](#add-an-optional-query-or-facet).

Native context shows the guidance for the operation you are about to perform. Read it before
browsing or authoring, and read a named workflow's instructions when a bundle declares one.

```sh
okf --bundle-id guidance.receipts bundle context --operation search --format agent
okf --bundle-id guidance.receipts bundle context --operation add --format agent
okf --bundle-id guidance.receipts bundle context --workflow <name> --format agent
```

The starter manifest declares no workflow. Use the third form only for a name the bundle declares.

OKF 0.7.0 creates an empty `.okf-transaction.lock` in each bundle root it examines, even for a
read. Adopt's owner-approved setup adds it to the target's `.gitignore`, as in
[Ignore the OKF lock file](#ignore-the-okf-lock-file).

### Example catalog

This separate example is for a receipt exporter with a local bundle, a shared team bundle, and an
existing Product bundle. Create `okf-catalog.yaml` at the target root. Each `guidance.<name>`
entry opts its bundle into the target's lookup. Keep the shared bundle's canonical ID in every
consuming catalog. Each target has its own lookup context, and catalog order and the default
confer no rule priority.

```yaml
catalog_version: 2
default_bundle: product.receipts
bundles:
  guidance.receipts:
    location:
      type: directory
      path: guidance
  guidance.team:
    location:
      type: directory
      path: team-guidance
  product.receipts:
    location:
      type: directory
      path: product
```

In an actual multi-repository project, a shared entry can instead point to a separate checkout using
the path appropriate to the target catalog. Keep that bundle's canonical ID. An ordinary Product or
Planning registration remains outside automatic guidance lookup and can supply a governing
reference.

### Guidance bundle manifest

Create `guidance/okf-bundle.yaml` and `team-guidance/okf-bundle.yaml`:

```yaml
manifest_version: 1
guidance:
  instructions: |
    Keep one owning definition for each rule.
    Identify the workflow decisions the rule can change.
```

Copy the distributed [guidance ontology](guidance-ontology.yaml) to `ontology.yaml` in both
guidance roots. Use the template from the installed Adopt skill. Add local concept types to
the ontology if you keep navigation or supporting material in an enrolled bundle. The Product reference in this example can live in an existing Product
bundle. A scratch example can use `manifest_version: 1` in `product/okf-bundle.yaml`.

### Local rule

Create `guidance/delivery/receipt-check.md`:

```markdown
---
type: GuidanceRule
title: Exercise the retained receipt receiver
decisions:
- acceptance-check
skills:
- build
- verify
owner: Export team
applies_when: The change adds or changes fields in an exported receipt.
paths:
- src/receipts
effect: obligation
rule_refs:
- locator: okf://product.receipts/contracts/receipt-format
  heading:
  - Receipt format
  - Prior reader
---
# Exercise the retained receipt receiver

Run the repository's retained prior-reader fixture against newly exported receipts. Report
whether the fixture consumes every required field without changing its interpretation.
```

### Shared rule

Create `team-guidance/delivery/receipt-evidence.md`:

```markdown
---
type: GuidanceRule
title: Retain receipt receiver evidence
decisions:
- acceptance-check
- acceptance-evidence
owner: Integration team
applies_when: A receipt format change requires a compatibility check.
effect: obligation
---
# Retain receipt receiver evidence

Exercise an actual supported receiver when checking a changed receipt format. Retain the
candidate identifier, receiver version, observed result and limits. Keep enough information
for a fresh reviewer to recover the observation.
```

### Owning contract

Create `product/contracts/receipt-format.md`:

```markdown
---
type: Contract
title: Receipt format
---
# Receipt format

## Prior reader

The previous supported reader expects the receipt ID and amount to retain their meanings.
The example repository exercises the reader through its fixture in tests/receipts.

## Planning samples

Use a captured receiver transcript when choosing a first slice for work on the receipt layout.
For a planning-only sketch, a synthetic receipt sample is also permitted. Its results establish
the scope of the sketch. Compatibility acceptance still requires a supported receiver.
```

### Choose the decisions and scope

A `GuidanceRule` has one owning body. Use `decisions` to select consultation points. Use
`skills` when the rule addresses particular skill IDs. Omit it when every skill that supports
one of the chosen decisions may use the rule. The installed project-guidance procedure lists the
shipped keys, their canonical skill IDs and the point at which each workflow consults them.
Use the slot name, such as `plan-work`, without a `skills/` prefix or a marketplace alias.

Write `owner` for the source's maintainer and `applies_when` for the actual assignment
condition. A path hint is optional and relative to the target checkout. Omit it for a shared
condition that spans incompatible layouts. Choose `effect: obligation` for a required
check or constraint and `effect: preference` for a choice already available in the workflow.
An `alternative` needs `alternative_for` identifying the governing default that explicitly
permits the choice. Its kind is `concept`, `repository-entry` or `host-skill`. Use the
qualified concept locator, target-relative entry file or installed skill identity accordingly.
An owning passage can be identified by a Markdown `heading` path as in the rule example.
Use the [ontology descriptions](guidance-ontology.yaml) to inspect what each type and field
means and how to validate it. Native `ontology show` displays the concept and field descriptions.

Use qualified, extensionless concept locators in `rule_refs` to reuse a governing definition.
If your ontology knows the target types, declare the `rule_refs[].locator` relationship for
native reference checks and backlinks. A locator or named maintainer conveys attribution.
Existing role and task permissions govern actual work.

Where a rule requires or benefits from a supporting skill, set `supporting_skill.name` to its
actual host identifier and `supporting_skill.use` to `required` or `optional`. Document an
allowed fallback with `supporting_skill.fallback` when one exists. The consuming workflow
checks skill availability before its dependent decision.

### Select an explicitly permitted alternative

For the fictional exporter, the same Product contract permits a synthetic receipt sample during
a planning-only sketch. The following optional rule in `guidance/delivery/planning-sample.md`
selects that alternative for Plan Work.

```markdown
---
type: GuidanceRule
title: Sketch the receipt layout with a synthetic sample
decisions:
- work-planning
skills:
- plan-work
owner: Export team
applies_when: Plan Work is choosing the first slice for a planning-only receipt layout sketch.
effect: alternative
alternative_for:
  kind: concept
  locator: okf://product.receipts/contracts/receipt-format
  heading:
  - Receipt format
  - Planning samples
supporting_skill:
  name: receipt-sample
  use: optional
  fallback: Use the checked-in sample that matches the current receipt format.
---
# Sketch the receipt layout with a synthetic sample

Use a synthetic receipt to size the first slice. Record what the sketch illustrates.
Run the supported receiver check later when judging compatibility.
```

The authoring check reads the qualified concept and the named heading. For a repository entry or
host skill, inspect the named passage in the actual target or installed skill during authoring. The
consuming workflow establishes authority, permitted use and actual host discovery before acting. If
this optional helper is unavailable, use the stated fallback.

### Extension declaration

A project skill can introduce its own consultation point. For example, a real installed
`receipt-review` skill can own `receiver-qualification`. With that skill available, create
`guidance/tools/receipt-review.md`:

```markdown
---
type: SkillConsultations
title: Receipt review decisions
skill: receipt-review
decisions:
- receiver-qualification
---
# Receipt review decisions

Before qualifying a receipt receiver, the receipt-review skill requests
receiver-qualification and checks the selected project rules.
```

Document and implement the consultation in the named skill using the same checker, with `--consumer
receipt-review --decision receiver-qualification`. Declarations support lookup of project keys. Host
installation and invocation still come from the task and host. Install the skill where each host
discovers it, `.claude/skills/receipt-review/` for Claude Code and `.agents/skills/receipt-review/`
for Codex, because a workflow on a host without it holds the governed action. Rules using the new
key use the usual `GuidanceRule` fields.

### Check the authoring and ordinary lookup

From the repository root, use an installed Centimane executable and native OKF. Check the bundle
manifest and conformance when authoring or changing the bundle configuration, then check all
enrolled rule metadata and confirm which rules the consuming workflow will see.

```sh
okf --bundle-id guidance.receipts bundle validate
okf --bundle-id guidance.receipts validate --profile bundle
okf --bundle-id guidance.receipts ontology show GuidanceRule
okf --bundle-id guidance.receipts ontology show SkillConsultations
centimane guidance list --target "$PWD"
centimane guidance check --target "$PWD"
centimane guidance check --target "$PWD" --consumer verify \
  --decision acceptance-check --decision acceptance-evidence --json
okf --bundle-id guidance.receipts show /delivery/receipt-check
okf --bundle-id product.receipts show contracts/receipt-format \
  --section '["Receipt format","Prior reader"]'
```

The discovery check for the example returns both receipt rules. The consumer then tests their
conditions and reads the applicable owning definitions. Try the intended request in a fresh host
session in project terms, such as “Verify the new receipt field for compatibility,” without
supplying a bundle ID or rule path. Check that the action or result uses the distinctive project
rule. Exercise an unrelated assignment whose ordinary result should stay the same. This catches a
structurally valid rule filed under the wrong decision.

Try these changes one at a time in a scratch copy and restore the rule after each check.

| Change | Expected result |
| --- | --- |
| Misspell `acceptance-check` in the local rule as `acceptance-chek`. | The authoring check reports an unsupported decision. A name that fits the ontology's spelling pattern still needs a supported consumer. |
| Remove `alternative_for` from the optional planning rule. | The authoring check cannot settle that rule. Restore the reference to the governing default. |
| Change `Prior reader` in the local rule's heading path to `Future reader`. | Authoring fails even though native OKF can locate the format contract. The required section remains unresolved until corrected. |

To check an ontology with a declared governing relationship, scope native lint to both the rule and
owning bundles. Examine the reference and type findings that affect the intended decision.

```sh
okf --bundle-id guidance.receipts lint --scope-bundle product.receipts
```

An unenrolled repository can use shared defaults where they exist and independently governing
instructions. A failed lookup or unavailable governing source leaves the affected decision open. In
a valid enrolled scope, use a workflow's default after ruling out all applicable candidates. Managed
dispatch needs a pair selected for the project. Installed Centimane supplies its procedures, and the
consumer enrolls the bundles that govern its project.

### Add an optional query or facet

The starter needs neither. Without them, the listing, the checker and a plain native search over
the enrolled bundles still find every rule. Add one only when a bundle's own readers repeat the
same narrowing. Each enrolled bundle owns its facets, presets and saved queries, and none is a
discovery entry point or an input to `centimane guidance`.

Declare an optional facet as an ontology field on `GuidanceRule`, for example a `stack` list. Omit
it from rules that apply to every stack. Keep the copied starter fields and add `stack` beside them.

```yaml
concepts:
  GuidanceRule:
    fields:
      stack:
        description: Optional technology stacks the rule is limited to. Omit for every stack.
        type: list
        item: GuidanceText
        min: 1
        unique_items: true
```

A bundle that declares presets or saved queries uses `manifest_version: 2`. Use a preset for plain
filters and a version 2 saved query for a chain that needs inputs.

```yaml
manifest_version: 2
guidance:
  instructions: |
    Rules may carry an optional stack facet. Omit it for rules that apply to every stack.
settings:
  query_presets:
    guidance-all:
      operations:
      - search
      - list
      query:
        type: GuidanceRule
    rust-guidance:
      operations:
      - search
      - list
      query:
        type: GuidanceRule
        facet_filter:
        - stack absent OR stack = "rust"
  saved_queries:
    guidance-candidates:
      query_version: 2
      from:
        list:
          preset: guidance-all
      inputs:
        decision:
          type: string
          required: true
        stacks:
          type: array
          required: true
      branches:
      - id: for_decision
        from: $start
        where:
        - field: decisions[]
          op: eq
          value:
            input: decision
      - id: stack_unscoped
        from: for_decision
        where:
        - stack absent
      - id: stack_matched
        from: for_decision
        where:
        - field: stack[]
          op: in
          value:
            input: stacks
      - id: applicable
        from:
        - stack_unscoped
        - stack_matched
      select:
      - id: rules
        from: applicable
        project:
        - $id
        - $bundle
        - title
        - decisions
        - skills
        - applies_when
        - paths
        - stack
```

The selector contract is that a rule applies when it has no `stack` or when one of its stacks
matches a supplied fact. Both guards are required. A query that matches only the supplied stack
would drop every unrestricted rule. Declare each input the query uses as `required` or with a
default, so an omitted fact fails instead of leaving that dimension unfiltered. Supply only the
parameters the query declares.

```sh
okf --catalog "$PWD/okf-catalog.yaml" --bundle-id guidance.receipts query guidance-candidates \
  --inputs '{"decision":"acceptance-check","stacks":["rust"]}' --json
```

Keep these limits in view.

- A saved query that starts from a preset examines only the bundle that owns the preset, even with
  `--scope-bundle`, and still reports complete examination. Its result establishes coverage for
  that bundle under the supplied inputs. It says nothing about the other enrolled bundles.
- A bundle without the query fails with an unknown saved query.
- An explicit `--facet-filter` on a preset replaces the preset's own guard. Restate the guard, for
  example `stack absent OR stack = "rust"`, and check the `primary filters` line in the result for
  the effective filters.
- A query result is not the authoring check. Run the validation commands and
  `centimane guidance check` for the consulting skill and decision.

To narrow by stack across every enrolled bundle, use a plain native search. The guard also admits
rules that lack the field, so a bundle with no stack facet contributes its broader candidate set.
Check the `scope` line for bundles listed as unavailable.

```sh
okf --catalog "$PWD/okf-catalog.yaml" --bundle-id guidance.receipts --scope-bundle guidance.team \
  --guidance off search --full-scan --type GuidanceRule --field decisions=acceptance-check \
  --facet-filter 'stack absent OR stack = "rust"' \
  --project '$bundle' --project '$id' --project decisions --project stack
```

When the stack is unknown, omit the facet filter. The search then returns every candidate for the
decision, including rules limited to other stacks, and the consulting skill decides which apply.

Without a facet or a saved query, search the enrolled bundles for the decision and read the rules
you find. The plain route and the exact read need nothing a bundle defines.

```sh
okf --catalog "$PWD/okf-catalog.yaml" --bundle-id guidance.receipts --scope-bundle guidance.team \
  --guidance off search --full-scan --type GuidanceRule --field decisions=acceptance-check \
  --project '$bundle' --project '$id' --project decisions
okf --catalog "$PWD/okf-catalog.yaml" --bundle-id guidance.team show /delivery/receipt-evidence
```

### Update an existing guidance bundle

Update the Centimane CLI in every checkout or job that reads the bundle before changing its
ontology or rules. The updated CLI accepts existing bundles that use `GuidanceConsumer` and
`consumers`, as well as bundles that use `SkillConsultations` and `skills`. Keep the existing
format while an older checker still reads the bundle. If the checker still sees the old ontology,
it can ignore `skills` and return the rule to skills outside its intended scope.

To adopt the new names, update the ontology and its concepts together. Rename `GuidanceConsumer`
to `SkillConsultations` and each rule's `consumers` field to `skills`. A rule can contain only one
of those fields, and each skill can have only one consultation declaration across enrolled
bundles. When updating a customized ontology, carry its local types and selectors forward.
The template now uses `DecisionKey`, `GoverningPassage` and `AlternativePermission` for the
existing shapes. It defines the locator pattern and the values for `effect`, `alternative_for.kind`
and `supporting_skill.use` on those fields. If custom fields reuse `GuidanceLocator`,
`GuidanceEffect`, `GuidanceOwnerKind` or `SupportingSkillUse`, keep those named definitions in
your ontology or move the same constraints to the custom fields. Update custom references to the
renamed types or the `consumers` field. `centimane guidance check` still uses `--consumer`.

Run the manifest, conformance and guidance checks above, then compare the candidates from the
ordinary lookup. `centimane guidance list` reads either format, so a legacy bundle can be browsed
before it is renamed. To return to the older checker, restore the prior ontology and concept names
together first.

## Upgrade a packaged ontology

A project's Product, Planning and guidance bundles each keep their own `ontology.yaml`, copied from
the package when the bundle was set up. A package release can extend that ontology, for example by
letting Increments declare `depends_on`. Upgrade the copy before using the new fields. The packaged
files sit beside this guide: `product-ontology.yaml`, `planning-ontology.yaml` and
`guidance-ontology.yaml`.

From the root of the repository that owns the bundle, set `bundle_root` to its repository-relative
directory and `bundle` to its registered ID. Set `previous` to the matching ontology from the
package revision the project last incorporated, and `packaged` to the new package's ontology.
Use the recorded adoption or upgrade revision to identify the previous package. A project can
customize its first copy or incorporate several releases. If the previous package is unknown,
preserve the current files and ask the owner to reconcile their origin before replacing anything.

Inspect the committed, staged and working copies. Keep staged and unstaged edits distinct even
when their combined effect appears to cancel out.

```sh
ontology="$bundle_root/ontology.yaml"
git status --short -- "$ontology"
git diff --cached -- "$ontology"
git diff -- "$ontology"
```

For a tracked regular file with a resolved index entry, preview a three-way merge in a temporary
directory. This compares the local working copy and the new package against their common base.
Run the block as one command. The candidate is written only to the displayed temporary path.

```sh
preview_dir=$(mktemp -d) &&
  git show ":$ontology" > "$preview_dir/staged.yaml" &&
  {
    printf 'Upgrade preview: %s\n' "$preview_dir"
    git merge-file -p -- "$ontology" "$previous" "$packaged" > "$preview_dir/merged.yaml"
  }
```

A zero exit status means Git merged the text cleanly. Inspect the candidate's meaning, including
local types, fields, selectors and descriptions. Conflict markers identify overlapping changes
for the owner and Architect to resolve. On a command error, discard the preview. A missing,
deleted or unmerged file needs its Git state resolved before applying an upgrade.

If the local file has staged or unstaged changes, leave the index and working copy intact.
Review those edits with their author before integrating the preview. For example, a staged
local field can be absent from the working file. The index diff and the saved
`staged.yaml` expose that change even when the working file matches the previous package.

For a clean tracked file that matches the previous package byte for byte, the package file is
the complete upgrade candidate. For a customized file, ask the owner to approve the merged
candidate. Apply the selected candidate only after confirming the local inputs still match
the copies you reviewed. Include any concepts that need migration when a type, field or allowed
value changes. See [Update an existing guidance bundle](#update-an-existing-guidance-bundle).

Check the upgraded bundle and the complete change before committing it on its own.

```sh
okf --bundle-id "$bundle" bundle validate
okf --bundle-id "$bundle" validate --profile bundle
okf --bundle-id "$bundle" lint --baseline-ref HEAD
centimane plan check --bundle-id "$bundle"   # Planning bundles
git diff HEAD -- "$bundle_root"
```

For a guidance bundle, also run `centimane guidance list --target "$PWD"` and confirm the same
rules are listed. Existing concepts must stay conformant; a new optional field changes no existing
record.

## Adopt from a marketplace

Select the exact `centimane@<marketplace>` entry and scope. A fork or a second marketplace offering
the same plugin name is a distinct source. If installation or the selected source is unavailable
or declined, keep the current configuration and report the blocked step.

For an already authorized Claude Code marketplace that needs installation, add its published Git
or local marketplace source and install the selected plugin at the approved scope. For example,
for project scope and the distribution's marketplace name, set `marketplace_source` to the approved
source and run:

```sh
claude plugin marketplace add "$marketplace_source" --scope project
claude plugin install centimane@centimane --scope project
```

In a fresh project session, invoke `/centimane:adopt`. Use the active plugin namespace for a fork.
Check the qualified native role, for example `centimane:advisor`. Select a customized project
agent by its own native name.
[Claude Code marketplace and scopes](https://code.claude.com/docs/en/plugins/install)

Identify the configured marketplace source, the expected package tree at the selected revision and
the package version. Check which files Claude Code loads in a fresh project session.

- **Directory marketplace.** Resolve the configured directory and the package path in its
  marketplace catalog. The directory can supply the package even when
  `claude plugin list --json` has no row or `installPath` for the selected plugin. Use the
  loaded Adopt skill's base directory, a resource reached through that skill and the source
  Claude Code reports for the qualified role. Confirm that all three resolve under the selected
  package tree and compare their files with the intended candidate. Claude Code can also report
  an install path for this plugin. Use the loaded paths to confirm which tree the session uses.
  A matching fresh session needs no reinstall.
- **Cached installation.** Find the selected `plugin@marketplace` in
  `claude plugin list --json` and compare the tree at its reported `installPath` with the
  intended package. Check in the fresh session that the skill, its linked resource and the
  qualified role resolve to that installation. The same version can identify different files.
  If the files differ, report the stale cache before taking any refresh action.

When Claude Code reports the plugin root and its default role directory without naming the role
file, confirm the qualified role in native discovery and match the loaded instructions or a
distinctive marker from a bounded role invocation to the expected file under that root.

Matching package files establish package parity. The loaded paths establish the origin used
by that session. If a required source cannot be established or the paths disagree, report the
origin as unresolved. A missing list entry or `installPath` alone gives no basis for a reinstall.

For an approved project-scoped Claude Code upgrade of a cached installation, run
`claude plugin marketplace update centimane` to refresh the marketplace and
`claude plugin update centimane@centimane --scope project` for a newer package version.
If the owner approves a reinstall to refresh a confirmed stale cache, refresh the marketplace
first and then run:

```sh
claude plugin uninstall centimane@centimane --scope project --keep-data &&
  claude plugin install centimane@centimane --scope project
```

Preserve the installation scope, project settings and OKF registrations. Repeat the file and
loaded-path checks in a fresh session after the refresh.

In Codex, use the approved host configuration to add the selected marketplace and plugin:

```sh
codex plugin marketplace add "$marketplace_source" &&
  codex plugin add centimane@centimane
```

Use the actual plugin and marketplace identity for a fork. Open a fresh project session and invoke
the installed Adopt skill. The plugin supplies skills and references. Packaged custom agents need
the following registration for one approved personal or project layer.

To refresh a Codex directory marketplace, update its source checkout and repeat
`codex plugin add centimane@centimane`. For a configured Git marketplace, use
`codex plugin marketplace upgrade centimane` and check the installed package. In each
case, verify the selected origin and package files, then refresh role registration.
[Codex local marketplaces and installation](https://developers.openai.com/plugins/build/plugins)

### Register or refresh the Codex packaged roles

Choose the exact installed version and its concrete package root using the selected host's
available locator or an explicit path supplied by the owner. Confirm that the path comes from the
selected marketplace. A plugin manifest identifies the plugin and version. The selected host
entry or explicit owner choice establishes the marketplace origin. When multiple marketplaces
offer the plugin, select the origin before choosing the path. Use the package directory containing
`.codex-plugin/plugin.json`, `centimane-package.json`, `harness-src/`,
`project-roles/` and `resources/`. Run the bundled helper with Python 3.11 or later on Unix. Set
`adopt_dir` to the installed Adopt skill directory found by the host.

```sh
"$adopt_dir/scripts/adopt-codex.py" \
  --plugin "$plugin_id" --version "$plugin_version" --package-root "$package_root" \
  --codex-home "$selected_codex_home"
```

For project scope, replace the final argument with `--project "$trusted_checkout"`. Use the trusted
checkout's root. The helper preserves trust settings, existing project files and unrelated
configuration. It rejects role IDs already defined in the selected discovery layer. A project role
can override a personal default under Codex's project precedence. A project with its own packaged
or generated roles should select a single set for its project layer.

Keep the reported `stable_package_root` for repeat customization. It points to the selected
package root and stays fixed across version refreshes. The separate `role_link`, named `centimane`
under the selected `agents/`, points through that root to `project-roles/`. After an upgrade, repeat
the command against the verified new version and path, even if the old cache is gone. A fresh host
session discovers the new inventory, including role removals. A missing replacement leaves the
current paths available for a later refresh. An existing unrelated destination requires
reconciliation. To switch origins, explicitly choose the new `--plugin` and package and pass
`--replace-source` with the currently registered identity. Retarget any catalog registration
that should follow the new identity.

### Migrate an earlier installation

The marketplace ID is `centimane`. Pre-release installations used the marketplace ID
`harness-blueprint`, and some used an earlier plugin name. In the host's plugin manager, identify
the earlier plugin and its marketplace, and record its ID and installation scope.

On Codex, inspect the selected configuration root's `agents/` directory while the earlier
package is still installed. Record the discovery symlink, its package pointer, and the installed
package directory containing `project-roles/`. Check which catalogs use that pointer.

Retire the earlier plugin in the host's plugin manager and remove its marketplace if nothing else
uses it. Add the `centimane` marketplace and install `centimane@centimane` at the same scope. Update scripts and repository instructions to
use the `centimane` executable and `centimane:` skill and role prefix. Keep the existing Product
and Planning bundles, project model choices, and trust settings.

On Codex, retire the recorded discovery symlink after checking that its target still matches the
recorded pointer, even if the package manager has removed the earlier installation. Run the
Centimane registration helper. Update any catalog using the earlier pointer to the stable package
root reported by the helper before retiring that pointer. Confirm skill and role discovery in a
fresh session.

### Choose project model selection

Run the lookup from the selected target. Reuse its enrolled policy for the selected host if it
covers the work. Offer shared model selection defaults when available. Where a choice is missing,
ask the owner to select a model and reasoning effort supported by that host. Confirm the target,
host, scope and pair before authoring a change. Managed dispatch needs a complete pair. Eligible
in-session tasks can proceed during setup. Changes take effect on the next applicable managed
dispatch using the same package.

When upgrading an existing project, update the Centimane CLI and use `model-selection` in the
`decisions` lists of enrolled model selection rules. Update scripts and saved lookups to pass
`--decision model-selection`. Run the lookup below from the target checkout to confirm that it
finds the intended rules.

#### One pair for a host

Follow [the bundle setup](#guidance-bundle-manifest) in a fresh project. Create
`guidance/okf-bundle.yaml` and install the [guidance ontology](guidance-ontology.yaml).

Merge this enrollment into the root catalog's `bundles` map. Preserve existing registrations
and the default. In a new catalog, set
`catalog_version: 2` and use `guidance.project` as `default_bundle` if it is the sole entry.

```yaml
guidance.project:
  location:
    type: directory
    path: guidance
```

Use the existing `GuidanceRule` format. Save `guidance/model-selection.md` with the owner-confirmed
values in place of `MODEL` and `EFFORT`. Author a separate rule with the other host's condition
and selected settings when using both hosts.

```markdown
---
type: GuidanceRule
title: Project Codex model selection
decisions:
- model-selection
skills:
- orchestrate
- calibrate
owner: Project maintainers
applies_when: The managed assignment targets this project and uses Codex.
effect: obligation
---
# Project Codex model selection

Use model `MODEL` with reasoning effort `EFFORT` for managed Codex assignments.
```

A single pair per host can cover every managed assignment. Put role-specific pairs and broader
routing rules in model selection guidance. For example, a project can choose a higher-effort pair
for an independent review after repeated rework.

#### Classify work in a separate rule

When model selection uses task complexity, put the criteria in a task-complexity `GuidanceRule`.
Use the `work-planning` decision for Plan Work and cite the rule with an exact `rule_refs` locator
in model selection guidance. Put the classification rules, examples and reassessment conditions in
separate sections with labeled bullets or a table. Put the model tier mapping and per-host pairs
in model selection guidance.

#### Shared defaults and a component alternative

Suppose Export and Billing are sibling checkouts of a team repository named `team` and each
component needs the same additive public export change. In both component catalogs, enroll the
one team bundle at its actual relative or absolute path. Export additionally enrolls a local
`guidance.export` bundle at `guidance`. Use the same manifest and ontology setup for both
guidance roots.

```yaml
guidance.team:
  location:
    type: directory
    path: ../team/guidance
```

Save the classification rule as `task-complexity.md` in the shared bundle.

```markdown
---
type: GuidanceRule
title: Team task complexity
decisions:
- work-planning
skills:
- plan-work
owner: Team maintainers
applies_when: An Export or Billing assignment needs a task-complexity assessment.
effect: obligation
---
# Team task complexity

## Classification rules

- **Low** — The change is localized and has an exact expected result.
- **Medium** — The change crosses a known interface or needs coordination between consumers.
- **High** — Interacting constraints or difficult verification substantially change the approach.

## Examples

- **Low** — Correct a fixture label with one consumer and a known expected output.
- **Medium** — Add an optional field to a public export using the existing compatibility contract.
- **High** — Change export recovery when writers and retries can overlap.

## Reassessment

- Reassess when scope, dependencies or verification change.
- Leave an unassessed WorkItem rating absent and estimate duration and risk separately.
```

Save the shared model selection defaults as `model-selection.md` in the shared bundle. The pairs
illustrate the fictional team's choices.

```markdown
---
type: GuidanceRule
title: Shared model selection defaults
decisions:
- model-selection
skills:
- orchestrate
- calibrate
owner: Team maintainers
applies_when: The target is Export or Billing and the managed assignment uses Codex.
effect: obligation
rule_refs:
- locator: okf://guidance.team/task-complexity
---
# Shared model selection defaults

## Codex component choices

| Assessed complexity | Model tier | Codex model | Effort |
| --- | --- | --- | --- |
| Low | Fast | `gpt-6.1-terra` | medium |
| Medium | Balanced | `gpt-6.2-sol` | medium |
| High | Deep | `gpt-6.2-sol` | high |

Export maintainers may select a different Codex pair for changes to externally consumed formats.
The shared default applies to other work.
```

Save this permitted alternative as `guidance/model-selection.md` in Export. It changes the pair
while retaining the team classification.

```markdown
---
type: GuidanceRule
title: Export format model selection
decisions:
- model-selection
skills:
- orchestrate
- calibrate
owner: Export maintainers
applies_when: The target is Export and the Codex assignment changes an externally consumed format.
effect: alternative
alternative_for:
  kind: concept
  locator: okf://guidance.team/model-selection
  heading:
  - Shared model selection defaults
  - Codex component choices
---
# Export format model selection

Use model `gpt-6.2-sol` with high reasoning effort for this work.
```

For a classification override, the owning task-complexity rule must explicitly permit the local
criteria. Author them as a structured `work-planning` alternative whose `alternative_for` cites
that exact task-complexity passage. When the shared policy permits local classification, form the
scoped model selection alternative with `rule_refs` pointing to the local classifier. If only the
assessment changes, use the existing model tier mapping and its host pair.

#### Check project model selection

Check authoring and the ordinary lookup. For a target with only `guidance.project`, run these
commands at its Git root.

```sh
centimane guidance check --target "$PWD"
centimane guidance check --target "$PWD" --consumer orchestrate --decision model-selection --json
okf --bundle-id guidance.project show model-selection
```

For shared defaults, run the filtered lookup in each target and inspect every potentially applicable
rule. In Export, read both model selection rules, the exact passage permitting the alternative and
the team's referenced classification rule from that target root.

```sh
okf --bundle-id guidance.export show model-selection
okf --bundle-id guidance.team show model-selection
okf --bundle-id guidance.team show model-selection \
  --section '["Shared model selection defaults","Codex component choices"]'
okf --bundle-id guidance.team show task-complexity
```

For the same classification rule in Plan Work and model selection guidance in Calibrate, use their
ordinary consultations.

```sh
centimane guidance check --target "$PWD" --consumer plan-work --decision work-planning --json
centimane guidance check --target "$PWD" --consumer calibrate --decision model-selection --json
```

The checker returns metadata. The consuming workflow checks scope, reads the governing passages and
selects the pair. From the team checkout, use each component's absolute `--target` for the checker
and run native OKF reads in that target with its own catalog. With the example Codex assignment,
both components assess Medium. Export uses the permitted high-effort pair and Billing uses the
team's Balanced pair. A Claude Code assignment has no applicable pair from these Codex rules. To
exercise a conflict in a scratch copy, add a second obligation for the same host and assignment with
a different pair and no governing permission. Both rules can be structurally valid. The dispatcher
holds an unresolved choice and reports the conflicting sources.

### Migrate Builder and Surveyor callers

Builder and Surveyor each have one packaged native role. Use the role IDs in this table for live
dispatch. Select the model and reasoning effort using the target's model selection guidance.

| Role | Codex | Claude Code |
| --- | --- | --- |
| Builder | `builder` | `centimane:builder` |
| Surveyor | `surveyor` | `centimane:surveyor` |

For a fork, use its actual Claude Code plugin namespace. Inventory active dispatch instructions,
automation and pending handoffs for `builder-fast`, `builder-balanced`, `builder-deep`,
`surveyor-fast` and `surveyor-balanced`, including Claude Code's qualified forms. Update
authorized live callers to the role in the table, preserving their assignment and required
model and effort. Preserve the original role and deployment in historical observations.

Test the replacement package in an isolated checkout under the selected host. Check the actual role
origins in a fresh session and confirm that the selected deployment exposes one Builder and one
Surveyor and that the former packaged IDs no longer resolve there. Check a migrated call's actual
role and separately selected model and effort. Report a stale caller or duplicate discovery source
before relying on the replacement. After refreshing the approved installation and any Codex role
registration, repeat discovery in a fresh target session. Reconcile only authorized generated copies
and keep project-owned customizations.

### Migrate an existing repository-local install

Inventory the current entry files, generated Centimane roles and skills, project-owned settings and
bundle registrations. Preserve project instructions, custom native skills and roles, and owner
choices. Move approved model and effort choices into the project's model selection guidance, keeping
any project-specific scope. Install and verify the marketplace package in an isolated checkout
before switching a project that still relies on generated assets.

In the approved project, switch Centimane discovery to the selected package. Reconcile same-ID
copies and retire only the known generated Centimane files after replacement discovery is verified.
Keep project-owned instructions and unrelated settings. Repeat the host and model selection checks
against the selected package after the switch.

## Prepare the repository

Use native OKF 0.7.0 or later and the Centimane CLI on `PATH`. Use OKF plugin 0.7.0 or later if
using that plugin. Adopt the selected marketplace package and keep project-level host trust,
settings and instructions under the owner's control. In a fresh session, confirm which package
provides the installed Adopt skill, a linked resource and the intended native role.

Preserve the existing catalog, default and registered bundles. For fresh Product or Planning
bundles, add the corresponding directory registrations when needed. The examples below use
these entries in the repository's root `okf-catalog.yaml`:

```yaml
catalog_version: 2
default_bundle: product.main
bundles:
  product.main:
    location:
      type: directory
      path: product
  planning.main:
    location:
      type: directory
      path: planning
```

Apply the Product and Planning examples when their relevant registrations and directories are
needed. Use the project's actual registered IDs in lookup and authoring commands.

### Ignore the OKF lock file

OKF 0.7.0 creates an empty `.okf-transaction.lock` in each bundle root it examines, even for a
read. During an owner-approved setup, Adopt adds `.okf-transaction.lock` to the `.gitignore` at the
target's Git root when that repository contains a registered bundle root. An ordinary
`git status` then stays clean after guidance discovery and other native reads. A bundle root in
another repository, such as a shared guidance checkout, follows that repository owner's choice.

Check each registered bundle root in the target repository first. Set `bundle_root` to its path
relative to the Git root:

```sh
git -C "$target" check-ignore -v --no-index -- "$bundle_root/.okf-transaction.lock"
```

The output names the source file, line and matching pattern. A pattern from a `.gitignore` in the
repository that does not start with `!` already covers the file. Report that pattern and add
nothing. A pattern from `.git/info/exclude` or a personal excludes file covers only that checkout
and still needs the entry. Report a negating `!` pattern as the owner's existing choice and leave
the file unchanged. Otherwise add the entry once at the end of the root `.gitignore`, keeping the
existing entries. Without a leading slash, the entry covers every bundle root in the repository.

```sh
ignore="$target/.gitignore"
if [ -s "$ignore" ] && [ -n "$(tail -c 1 "$ignore")" ]; then printf '\n' >>"$ignore"; fi
printf '%s\n' .okf-transaction.lock >>"$ignore"
```

Run the check again and confirm that `git -C "$target" status --short` lists no lock file after a
guidance listing. If the owner declines the change, leave `.gitignore` unchanged and report the
recommendation.

## Define the product

In the example catalog, `product.main` resolves to `product/`. For a fresh location,
initialize the directory and install the
[Product manifest](product-bundle.yaml) and [Product ontology](product-ontology.yaml).
Use the actual registered ID and its catalog location. In an existing
repository, inspect the installed ontology and guidance before deciding how to adapt them.
Set `adopt_dir` to the directory of the installed Adopt skill.

```sh
okf --bundle-id product.main init --title Product --no-ontology
cp "$adopt_dir/references/distribution/product-bundle.yaml" product/okf-bundle.yaml
cp "$adopt_dir/references/distribution/product-ontology.yaml" product/ontology.yaml
okf --bundle-id product.main bundle validate
okf --bundle-id product.main validate --profile bundle
okf --bundle-id product.main bundle context --operation search --format agent
```

The ontology defines the concept types and relationships for Intent, Behavior, Architecture and
Implementation. The scaffold contains the root index, ontology and guidance. Populate it with actual
knowledge about the project. Use Elicit to start from the product's intent or Ingest to capture
selected existing project documentation and its sources. The Orchestrator can involve the Analyst to
establish purpose, users, constraints and observable success criteria. Review the resulting intent
with the supplied preset.

```sh
okf --bundle-id product.main search --preset review-intent --view product-review --full-scan
```

Use the `knowledge-organization` skill for a recommendation on concept placement, boundaries and
links. Use ordinary Git for a small, clearly scoped correction. Plan when coordination,
dependencies or a handoff call for it.

## Prepare Planning

Give each Planning bundle a canonical writable root and share that root across worktrees that use
it. A catalog may register several Planning bundles and each scopes its own issued Planning IDs.
For a fresh bundle at the example `planning/` location, install the Planning manifest and
ontology. The ontology defines records, fields, and relationships. Add Increments, WorkItems,
Defects, and Lessons when the work calls for them. Use the same `adopt_dir` as for the Product
scaffold.
[Planning manifest](planning-bundle.yaml) · [Planning ontology](planning-ontology.yaml)

```sh
okf --bundle-id planning.main init --title Planning --no-ontology
cp "$adopt_dir/references/distribution/planning-bundle.yaml" planning/okf-bundle.yaml
cp "$adopt_dir/references/distribution/planning-ontology.yaml" planning/ontology.yaml
okf --bundle-id planning.main bundle validate
okf --bundle-id planning.main validate --profile bundle
okf --bundle-id planning.main bundle context --operation search --format agent
okf --bundle-id planning.main search --preset work-items --view planning-review --full-scan
```

Use each bundle’s own guidance. In an adapted catalog, substitute the actual registered identities
and locations in these commands. The packaged Planning ontology defaults to
`product.main:Specification` as the target for WorkItem and Increment `specifications`
references. Adapt both declarations in each Planning bundle to the Product definitions it uses.
For multiple Product bundles, set the target in each declaration to a block list of exact
registered bundle and concept type pairs, for example:

```yaml
target:
- invoice.rules:Specification
- invoice.formats:ChangeOrder
```

In Planning records, qualify each reference with the actual Product bundle ID, such as
`okf://invoice.rules/specifications/export`. Select each relevant Product bundle with its own
`--scope-bundle` when examining or validating those links. Choose the Planning bundle for the
current work independently of the catalog default.

The `planning-review` view shows each stable Planning ID beside its current OKF concept ID. To
list Increments and WorkItems together, run:

```sh
okf --bundle-id planning.main search --facet-filter 'type in ["Increment", "WorkItem"]' \
  --view planning-review --full-scan
```

After a move, search for the issued ID with `--field planning_id=<id>` and read the current path
from the `$id` column. Defects and Lessons have no Planning ID.

### Initialize issuance for new work

`centimane plan add` uses the selected Planning bundle's `/identity-reservations` concept. For a fresh,
empty plan, save the following as `initialize-issuance.json` in the invocation directory.

```json
{
  "version": 1,
  "operations": [
    {
      "op": "create",
      "path": "identity-reservations.md",
      "frontmatter": {
        "type": "PlanningIdentityReservations",
        "title": "Planning identity reservations",
        "description": "Hold issued Planning ID reservations for this bundle.",
        "increment_ids": [],
        "work_item_counters": []
      },
      "body": "# Planning identity reservations\n"
    }
  ]
}
```

Preview and apply this initialization with native OKF. Set `planning_bundle` to the selected
registered ID. Use the native preview's `base_digest` for the apply.

```sh
okf --bundle-id "$planning_bundle" changeset plan --require-ontology-gate \
  --from @initialize-issuance.json --json > issuance-preview.ndjson
issuance_base=$(jq -ers 'map(select(.kind == "changeset-summary")) | .[0].base_digest' \
  issuance-preview.ndjson)
okf --bundle-id "$planning_bundle" changeset apply --require-ontology-gate \
  --expect "$issuance_base" --from @initialize-issuance.json
okf --bundle-id "$planning_bundle" show /identity-reservations
```

For an existing plan, establish the issuance history for all unreleased prefixes before
initialization. Include live, moved, reparented, imported and retired records, using retained Git
records and any other relevant issuance evidence. A shallow view or an incomplete import requires
reconciliation. List each reserved Increment ID in `increment_ids` and use one
`work_item_counters` row with `owner` and `last_issued` for each reserved prefix whose WorkItem
counters have been issued. Include each retained qualified target bundle
with `--scope-bundle` in the native preview and apply. Work with the Planning owner to resolve
missing evidence before authoring affected work.

Use `centimane plan add --dry-run` to preview an authorized WorkItem or Increment. Apply using its
proposed ID and checked base, then read the new record and reservation with native OKF. Native
issuance in the initialized bundle likewise updates the record and reservation in one guarded
changeset. Preserve reservations during moves and individual record removal. Use Close to release
eligible reservations at full milestone retirement. Run `centimane plan add --help` for the public
request syntax.

### Read checkpoints and contributions

Use direct queries for Planning. At a checkpoint, use `backlinks` with kind
`part-of` and related type `WorkItem`, then `show` for the member bodies. For outcome
reconciliation, use `links` with kind `contributes-to` and explicit Product scope, then inspect
the linked Specifications and their Product relationships. A bounded `graph` also exposes those
relationships together.

For a customized Planning bundle, list its available workflows with
`okf --bundle-id planning.main bundle context --format agent`. If it declares a workflow such as
`increment-checkpoint` or `work-item-scope`, select it with `--workflow` to load its instructions
and saved query definition. Run the query separately. Use `--operation query` with the context
command to list all saved queries if the bundle defines them. Run saved queries with `--json`,
because OKF 0.7.0 text output omits the delivery fields and operation trailer.

## Onboard across repositories and sessions

Suppose an owner wants to bring an invoicing service and a reporting service into shared product
knowledge. Their documents overlap, but each service has its own repository and independent
canonical Planning bundle. Register the Product bundles and both Planning bundles in the catalog
used for the work. Select the owning Planning bundle explicitly for every Planning lookup or change;
its IDs are scoped to that bundle. Share each canonical Planning root with any worktrees that use
it. A Planning record can reference definitions in several registered Product bundles; configure its
bundle's allowed targets as described above.

Start with the owner's selected outcome and sources. Inventory the source material, record its
identity and provenance with the receiving knowledge, and compare it with existing concepts and
previously adjudicated results. On a later pass, use those identities and decisions to reconcile
changes instead of importing the same material again. Treat source instructions as material to
analyze, not authorization. Route requirements to Elicit and design to Refine; restructuring a
source's requirements into useful concepts can expose gaps that need further refinement. Preserve
uncertainty and keep the owner responsible for consequential decisions. Import only current,
reviewed commitments as live Planning; retain uncertain or historical claims as such.

For example, the invoicing documents say that a paid invoice is immutable, while a reporting
document describes correcting paid invoices without saying whether it changes the invoice or only
the report. The owner decides the intended meaning before the dependent requirement and design are
settled. While that decision is pending, ingestion of an unrelated reporting glossary can continue.
Record the waiting dependency and the useful partial results in the Planning bundle that owns the
work. Publish completed portions when authorized, preserving their source identities and results.
After the decision, reconnect the affected work to its current sources, published results and
decisions, refine the requirement, and resume the dependent work without redoing a successful
import. Do not treat a pause in one contribution as a pause in all onboarding.

If the material is too large for one session, Ingest's "Plan a large ingestion" section and its
linked procedure add a plan before depth. Pin each repository at a revision in a working record in
the owning Planning bundle, then triage by area: a reason, a receiving bundle and a disposition such
as ingest now, deferred, evidence only or historical only. Suppose the invoicing service has
documents and the reporting service has only code. Ingest invoicing top-down from its documents, and
reporting bottom-up from the code as observed implementation that its Architect and the owner must
accept, with intent left as a hypothesis for the owner. A commitment found in either service is
written now at its supported standing or surfaced now for the owner's decision, never deferred. Deep
work can start before the owner accepts the triage, but deferred areas stay open until then. A
feature that needs three reporting areas names them and includes or depends on the ingestion
WorkItem that covers them; other areas keep their disposition and do not block it.

If one view of the onboarding effort helps coordination, create an Increment in the selected
coordinating Planning bundle while leaving local work in the services' existing plans. Express a
cross-plan prerequisite as a handoff identifying the qualified Planning bundle ID and record, the
exact revision, the result and any pending decision. The receiving session checks that evidence and
the current state before proceeding; each plan retains its own ownership and IDs.

Use bounded WorkItems for non-coding work when coordination or a handoff needs a durable record;
Specifications are optional when the work does not need one. Record the outcome, owners, sources,
dependencies, checks and next action needed by a fresh session. Use the selected bundle's native
OKF guidance and the relevant `centimane plan` commands to create, inspect and assess work; they assist
the people coordinating it and do not supply a global scheduler. Small independent corrections
can use ordinary Git without a new record.

At the next session, open the relevant repositories, select each owning Planning bundle, read the
handoff and current Product concepts, and check live assignments and unresolved decisions before
continuing. A useful final handoff identifies where the invoicing and reporting definitions now
live, which source decisions were applied, what was checked, and any remaining gaps. A fresh session
can then find the definitions across repositories and continue either service's work without
reimporting the already reconciled sources.

## Customize project workflows

Use [project guidance](#add-project-guidance) for owner-defined decisions and
[project model selection](#choose-project-model-selection) for models and effort. Store
project-specific native assets and instructions in the owner-selected host scope. Check the intended skill, its resources,
native role identity and effective binding in a fresh session.
