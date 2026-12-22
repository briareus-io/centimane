---
type: Guidance
title: Work across separate Product, Planning and code repositories
description: Select split bundles, compare code writes and record recoverable delivery evidence.
---
# Work across separate Product, Planning and code repositories

In this example, four sibling Git checkouts hold the export service's code, its Product bundle, a
shared Product bundle for interchange formats, and its Planning bundle. A brief in Planning links to
an export Specification and a format Specification. Its write paths are relative to the export
service's code root.

## Register and check the bundles

Run from the export service checkout. Add these registrations to its existing
`okf-catalog.yaml`, preserving other registrations and the chosen default. The paths here point
at each bundle's directory. If a bundle sits inside its checkout, include the subdirectory.

```yaml
catalog_version: 2
default_bundle: product.main
bundles:
  product.main:
    location:
      type: directory
      path: ../export-product
  product.formats:
    location:
      type: directory
      path: ../formats-product
  planning.main:
    location:
      type: directory
      path: ../export-planning
```

Configure every worktree coordinating this work to resolve `planning.main` to the same canonical
writable bundle. Check actual paths from each checkout, especially when using relative catalog
paths. Bundle registration locates the content. Writes still require the applicable role authority
and permission to write the selected repository.

If the Planning ontology only permits `product.main:Specification`, extend the applicable
`specifications` targets in the Planning owner's ontology within the authorized setup scope.
Include both the WorkItem entry and the Increment entry if both will link to Specifications in
both bundles. Each entry's target can use this list:

```yaml
target:
- product.main:Specification
- product.formats:Specification
```

For an assigned WorkItem, use qualified Specification IDs such as
`okf://product.main/specifications/report-export` and
`okf://product.formats/specifications/csv-interchange`. Confirm that a direct read succeeds and
that the actual typed relationships traverse with complete scope. Catalog lookup alone does not
check whether the Planning ontology permits a reference.

Before the context command, follow “Check declared readings before retrieving them” in the shared
project guidance procedure. Confirm its Planning catalog resolves the selected source passages to
the intended bundles.

```sh
okf --bundle-id product.formats show specifications/csv-interchange
okf --bundle-id planning.main validate --profile bundle
centimane plan context --bundle-id planning.main --record EXPORT-1
centimane plan scope --bundle-id planning.main --direction work-item-to-product --root EXPORT-1
```

## Compare writes in the code repository

Keep each compared file path relative to the same code root. Set `free_slots` to the observed
number of available builders. Use the normal Plan Work execution observations in
`execution.json` for the parallel assessment.

```sh
centimane plan check --bundle-id planning.main --increment EXPORT --repository .
centimane plan parallel --bundle-id planning.main --increment EXPORT --repository . \
  --builders "$free_slots" --execution-file ./execution.json
```

Inspect the comparison repository in the text result or `result.comparison_repository` in JSON.
The flag path resolves from the invocation directory. Without a selection, Parallel uses the
Git repository that owns Planning when it can determine one. A structural Check without a
selection supplies no comparison namespace. Use the Plan Work compound request for selected
WorkItem pairs or explicit resource classifications.

For a selected handoff, check declared readings as above and preserve the same repository namespace
and execution observations in the `prepare-dispatch` compound request. Confirm the reported scope
before using the prepared context.

When an Increment also changes a second code repository, compare the relevant assignments and
writers separately in each repository. Use repository-specific child Increments when that fits the
dependencies, or select pairs whose paths refer to that same repository. Record shared resources and
prerequisites that connect the work, such as a format contract both sides consume. One request
compares paths in one namespace. Decide whether concurrent assignments are compatible from the
actual owners, dependencies and relevant comparisons together.

## Record and check delivery

Where the result depends on exact inputs, record the owning repositories and the full Product
revisions governing each checked code candidate in structured evidence. Keep these revisions
recoverable in their own repositories. Record the check entry point, configuration, observed result
and relevant limits. If Product moves before delivery, check whether the earlier observation still
applies to the changed definition.

Store the completion evidence in the repository that owns Planning. For example, if a result
summary lives at `evidence/export-1.txt` in the root of the Planning repository, pass
`--evidence evidence/export-1.txt` even when invoking the command from the code checkout. The
summary can identify the exact code commit and its check. An artifact in the code checkout alone
cannot serve as that evidence locator. An applicable qualified concept in the selected Planning
bundle is also supported.

```sh
centimane plan complete --bundle-id planning.main --record EXPORT-1 \
  --outcome-file ./export-1-outcome.md --evidence evidence/export-1.txt --dry-run --json
```

Inspect the preview and apply with its checked `result.base` as `--expect`. The WorkItem's
completion records its own result. Before completing the Increment, check the actual integrated
code candidate against both Product definitions. For example, run the export with each accepted
format fixture and check the resulting CSV through the consumer's validator. When several code
repositories are involved, use their actual selected revisions together and record each revision
and the combined result in Planning-owned evidence for the Increment.
