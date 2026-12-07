---
type: Guidance
title: Semantic consistency audit
description: >-
  Compare scoped Product, Planning and skill claims, evidence and applicability without
  changing records.
---
# Semantic consistency audit

Use this procedure when asked to examine consistency of selected claims in Product, Planning and the
skills agents use, within one of them or across them, even when no change is identified. The
Surveyor is read-only. Resolve the question, bundle identities, requested scope and snapshots first;
identify the terms, relationships and decisions to compare. Use the existing OKF retrieval guidance
to discover scoped candidates and inspect their sources and relevant bodies. Do not assume all
registered bundles are in scope. Historical claims require their actual snapshots; unavailable
evidence stays unavailable.

## Compare claims

For each material comparison, identify the exact claims and their sources, revisions, owners and
intended applicability: subject, context, variant, lifecycle state and time. Trace relevant Product
and Planning relationships and evidence rather than comparing similar wording alone. Distinguish
normative definitions, plans, implementation status and observations. Trace any review summary to
the identified final review. Compare a skill's text, not its behavior in use. Use native OKF
queries, links, affected analysis when a relevant changed target exists, and lint as evidence where
useful. These tools discover relationships and structural findings; they do not decide semantic
truth. Do not manufacture a changed target to make an audit work.

Classify each comparison with its supporting evidence:

- **Contradiction:** applicable claims about the same subject and circumstances cannot both hold.
  Explain the conflict and its likely consequence; identify which authority can resolve it without
  deciding the correction yourself.
- **Compatible distinction:** evidence establishes different variants, scope, revisions or lifecycle
  meanings, or otherwise explains how both claims can hold. Cite that distinction rather than
  silently discarding the apparent conflict.
- **Unknown:** missing, stale, ambiguous or inaccessible evidence prevents a sound comparison.
  Name the missing evidence and the remaining alternatives. A claimed distinction is not established
  merely because it is plausible.

A complete scan establishes only its reported coverage, not that all meanings are consistent. Check
operation completion, examination, matching and delivery limits, truncation and unavailable bundles
or sources. Expand promising candidates and relevant contrary evidence within scope. Stop when the
requested questions are supported at that scope, or further progress needs unavailable information;
report partial coverage and the next useful evidence. No finding is not a pass when coverage or
semantic comparison is insufficient.

## Inspect declared Specification relationships

To review the declared designs, affected scope and obligations of Product Specifications, expand
their attributed relationships in one search. Use the selected bundle's equivalent type and
relationship names. For the Centimane Product model:

```sh
okf --bundle-id product.main search --preset review-implementation --type Specification \
  --full-scan --project '$id' --project title \
  --expand design_change --expand affected_scope --expand required_behavior --json
```

Check the expansion summary and operation trailer independently of matching. A complete match
list may have partial relationship expansion, even on a successful exit. Narrow the population or
inspect the missing references directly. For an audit of missing Criterion coverage, start from
the in-scope Criteria as well and check incoming `addresses` links from Specifications. Read the
assigned scope and applicable claims before classifying a gap. An authored link establishes that
the Specification declares the relationship. Determine actual coverage from the applicable evidence.

## Illustrative comparisons

These examples are hypothetical and do not represent executed audits or approvals.

A Product definition says an export is available for the managed deployment; another says export is
unavailable for the local deployment. A sourced applicability statement assigns those rules to
separate variants, so both claims can hold. Report the apparent conflict as a compatible distinction
with the applicable variant evidence. Without that statement, the distinction remains unknown.

A current Product definition and an applicable current Planning record both describe the same
managed deployment and release, but one requires export before launch while the other prohibits it
before launch. If their sources establish the same context and authority, report a contradiction and
hand the exact claims and consequence to the responsible Product and Planning owners. A third record
asserts that an exception was accepted, but its referenced decision is unavailable: report that
exception as missing evidence, not as a resolution or as proof that none exists.

## Report and handoff

Return the questions, selected bundles and snapshots, examined scope, methods and completeness,
including unexamined or unavailable material. For each material finding give the classification,
claim locations and relevant source identities, applicability, consequence, uncertainty and the
specific evidence or decision needed. Include established compatible distinctions that matter to the
request. Identify the person or role authorized to make any correction a finding calls for, and
request Explorer investigation when actual code behavior needs evidence. Report findings to the
requester; Surveyor does not repair records, impose holds, create mandatory records or approvals,
establish how a skill works in use, or issue an independent verification result. A handoff does not
itself authorize a change.
