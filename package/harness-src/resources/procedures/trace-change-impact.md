---
type: Guidance
title: Trace change impact
description: >-
  Find declared knowledge references and effective Centimane consumers of a changed
  source.
---
# Trace change impact

## Trace knowledge references

Choose the changed identity and relevant registered bundles. Use a concept ID to find consumers
of a definition. Use a repository-relative file path with `--changed-base repo` to trace a changed
file resource. When the task covers both, inspect both. For example, from the Centimane checkout
root, these commands trace a Product definition and the file that carries it:

```sh
okf --bundle-id product.main --scope-bundle harness.assets --scope-bundle planning.main \
  affected --changed /architecture/coordination/workflow --json
okf --bundle-id product.main --scope-bundle harness.assets --scope-bundle planning.main \
  affected --changed-base repo --changed product/architecture/coordination/workflow.md --json
```

Use `affected --transitive --depth N` for a bounded cascade and `backlinks --details --full-scan`
when individual reference occurrences matter. Compare the old and new references if a change
removed or moved a concept or its edges. Check the examined scope and completeness before
reporting coverage. Inspect public names and behavior for consumers without recorded references.

### Trace WorkItem reading

When a Product concept moves, is removed, or changes headings, search `reading[].concept` for
its old and current qualified locators in each relevant Planning bundle within the assignment.
Native dependency queries can omit these reading entries because the locator is a string field.
Set `planning_bundle` to the registered ID and `reading_locator` to the qualified Product locator.

```sh
okf --bundle-id "$planning_bundle" search --preset work-items --full-scan --json \
  --facet-filter "reading[].concept = \"$reading_locator\"" --columns '$id'
```

Check the examined bundles and completeness before making a coverage claim. Read each matching
WorkItem and inspect all matching entries. For a section, check the full heading path with
`okf show --section` in the referenced bundle. Verify any replacement still serves the entry's
purpose and route amendments to the authorized Planner. Preserve unrelated entries and their
order. Keep unresolved readings visible to the Orchestrator and pause only the handoffs that
depend on them. Product retains no link back to the WorkItem.

## Trace Product and Planning scope

For a WorkItem outcome, select its Planning bundle and read the assigned portion and qualified
Specification links. Follow the linked definitions within the authorized read scope. The native
OKF `--scope-bundle` flag adds bundles to the examination for this query. Add the relevant
registered bundles explicitly, including additional Product bundles if needed.
When the available workflows are unknown, discover them with
`okf --bundle-id "$planning_bundle" bundle context --format agent`. If it declares
`work-item-scope`, select that workflow to load its guidance and query definition. For saved
queries outside a workflow, inspect them using `--operation query` on the context command. Run
`work-item-product-scope` when the manifest defines it. These commands use one Product bundle.

```sh
okf --bundle-id planning.main bundle context --workflow work-item-scope --format agent
okf --bundle-id planning.main --scope-bundle product.main \
  query work-item-product-scope "$work_item" \
  --project '$bundle' --project '$id' --project title --full-scan --json
```

Check the examined bundles, saved-query summary and operation trailer. Keep `--json`: OKF 0.7.0 text
output omits the trailer and delivery fields, and an omitted scope bundle prints
`matching complete: false` with no reason. The result lists distinct
terminal design, affected scope and obligation concepts. Read Specification prose and edges for
attribution. For a manifest without the query, use direct links or the outgoing graph below. Read
the edge kinds in order when interpreting a graph, because the kind filter applies at every hop. The
incoming example traces a changed design through Specifications to Planning delivery records by
examining existing forward references. Include only Planning bundles within the assignment and
report which were examined. Product never stores the reverse relationships as references. Substitute
the registered bundle IDs and selected record paths.

```sh
okf --bundle-id planning.main --scope-bundle product.main graph --root "$work_item" \
  --direction outgoing --depth 2 --kind contributes-to --kind changes --kind affects \
  --kind addresses --json
okf --bundle-id product.main --scope-bundle planning.main graph --root "$design" \
  --direction incoming --depth 2 --kind changes --kind contributes-to --kind selects --json
```

## Trace Centimane source slots

Identify the changed file or logical slot and the configuration being examined. For the current
marketplace, read `package/harness.yaml` and resolve its source bundle through
`package/okf-catalog.yaml`. Check the declared entry slot for each host in scope. The build
validates these slots. Inspect the Git-tracked repository entries when their instructions change.
For an older renderer configuration, resolve its declared additions and replacements. A replacement
masks a shared-source change only where that replacement is selected.
Report any configuration or effective source you cannot establish.

### Follow logical dependencies

Find direct consumers with metadata selectors even when reference traversal returns zero. Substitute
the selected bundle and exact slot names.

```sh
okf --bundle-id harness.assets search --full-scan --columns '$id' \
  --facet-filter 'includes[] = "fragments/authority"'
okf --bundle-id harness.assets search --full-scan --columns '$id' \
  --facet-filter 'skills[] = "skills/knowledge-organization" OR conditional_skills[].skill = "skills/knowledge-organization"'
```

Resource declarations can be strings or mappings. A selector expecting strings can reject
mapping elements, so scan the bundle and filter both forms. Set `resource_slot` to the exact
declared source path and `assets_bundle` to the registered bundle ID. This example uses `jq` and
prints the matching declaration with each skill ID. Inspect the scope, query summary and
operation completion printed to standard error before claiming coverage.

```sh
assets_bundle=harness.assets
resource_slot=resources/procedures/validation.md
(
  scan=$(mktemp) || exit
  trap 'rm -f "$scan"' EXIT
  okf --bundle-id "$assets_bundle" search --full-scan --json > "$scan" &&
    jq -c 'select(.kind == "scope" or .kind == "query-summary" or
      .kind == "operation-complete")' "$scan" >&2 &&
    jq -c --arg slot "$resource_slot" 'select(.kind == null) |
      .id as $id | .resources[]? |
      select(. == $slot or (type == "object" and .source == $slot)) |
      {id: $id, resource: .}' "$scan"
)
```

Read each matching consumer's declaration. Record the consumer, dependency and declaration
kind, including the trigger for a conditional skill. For a resource, record its effective location.
A string uses `references/` followed by the path below `resources/` in that skill's directory.
A mapping can set an explicit destination and executable setting, or link to a shared Markdown
resource in the packaged source tree.

For each skill reached, repeat the required and conditional skill lookup using that skill's slot.
Continue through the roles and skills reached, recording the intervening declarations for each
indirect consumer. Check both source snapshots when declarations or slots were added, moved or
removed. Report logical consumers for a logical-only request. A dependency on a skill can affect its
caller's use of that skill while the caller's generated file stays byte-identical.

### Compare marketplace outputs

For output impact, build complete marketplace candidates from known before and after inputs in
separate scratch directories. Set `before_checkout` and `after_checkout` to the checked source
snapshots, and use the maintained build in both. The current marketplace build stages both host
formats and their shared files together.

```sh
scratch=$(mktemp -d) &&
  (cd "$before_checkout" && python3 scripts/package-harness.py --output "$scratch/before") &&
  (cd "$after_checkout" && python3 scripts/package-harness.py --output "$scratch/after") &&
  git diff --no-index --no-renames -- "$scratch/before" "$scratch/after"
```

Git exits `1` when it finds differences. Inspect additions, removals, byte differences and
executable mode differences. Report paths relative to the marketplace root for the requested
hosts, including shared paths they use. If a requested host has no build profile or an input or
baseline is unavailable, report the corresponding output effect as unknown. Attribute differences
to the changed inputs unless a controlled comparison isolates a source. Record the logical
dependency paths alongside the observed output differences. Keep output updates within their
existing ownership and authorization. Confirm discovery or use from an observation in the host.
