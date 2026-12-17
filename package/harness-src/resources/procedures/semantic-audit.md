---
type: Guidance
title: Semantic consistency audit
description: >-
  Compare scoped Product, Planning and skill claims, evidence and applicability without
  changing records.
---
# Semantic consistency audit

Use this procedure for a requested comparison within or across Product, Planning and skill
instructions, including when no change prompted the request. Identify the questions, terms and
decisions to compare. Select the relevant registered bundles and snapshots. Use native OKF to find
candidates and read complete applicable passages. Historical claims require their actual snapshots.
Report any requested snapshot or source you cannot inspect.

For a skill comparison, use the canonical source for what is authored. Use the selected host's
rendered package and applicable linked resources for what is delivered. If the request names an
installation, establish its package identity and inspect that copy. Identify which artifact you
examined. Claims about what the skill did in use require an observation from the identified host,
package and scenario. Report any missing observation as unknown.

## Compare claims

For each material comparison, cite the exact claims by bundle, concept or file, and heading.
Identify each source, revision, owner and applicable subject, context, variant, lifecycle state and
time. Trace relevant Product and Planning relationships and supporting evidence. Distinguish
normative definitions, plans, implementation status and observations. Trace a review summary to its
identified final review. Use native queries, links and lint to locate relationships and structural
findings. Use affected analysis when a relevant changed target exists. Read the underlying claims to
determine their meaning and applicability.

Classify each comparison with its supporting evidence:

- **Contradiction.** Cite a case where both claims apply and give incompatible answers. Explain
  the consequence and identify the authority that can resolve it.
- **Compatible distinction.** Cite evidence that explains how both claims can hold, such as
  different variants, scope, revisions or lifecycle meanings.
- **Unknown.** Identify the missing, stale, ambiguous or inaccessible evidence and the remaining
  plausible interpretations.

Use Survey's population checks for any exhaustive search. Check scan and match completeness,
retrieve the needed pages, and check expansion and source availability independently. Inspect
relevant contrary evidence within scope. Stop when the selected claims support the answers or
progress needs unavailable information. Limit a finding of consistency to the claims actually
compared. Report partial coverage and the evidence needed to extend it.

## Inspect declared Specification relationships

To review the declared designs, affected scope and obligations of Product Specifications, expand
their attributed relationships in one search. Use the selected bundle's equivalent type and
relationship names. For the Centimane Product model:

```sh
okf --bundle-id product.main search --preset review-implementation --type Specification \
  --full-scan --project '$id' --project title \
  --expand design_change --expand affected_scope --expand required_behavior --json
```

Check `query-summary` for the primary rows, `expansion-summary` for edges and targets, and the
operation trailer for overall completeness. If expansion is partial, narrow the population or read
the missing references directly. For missing Criterion coverage, start from the in-scope Criteria
as well and check incoming `addresses` links from Specifications. An authored link establishes the
declared relationship. Read the assigned scope and applicable evidence to judge actual coverage.

## Illustrative comparisons

These examples are hypothetical.

A Product definition says an export is available for the managed deployment; another says export is
unavailable for the local deployment. A sourced applicability statement assigns those rules to
separate variants, so both claims can hold. Report the apparent conflict as a compatible distinction
with the applicable variant evidence. Without that statement, the distinction remains unknown.

A current Product definition and an applicable current Planning record both describe the same
managed deployment and release, but one requires export before launch while the other prohibits it
before launch. If their sources establish the same context and authority, report a contradiction and
hand the exact claims and consequence to the responsible Product and Planning owners. If a third
record asserts an accepted exception and the referenced decision is unavailable, report the
exception as unconfirmed.

## Report and handoff

Report the selected bundles and snapshots, the examined scope and the coverage gaps. State a
question only where you narrowed or interpreted it. Report every contradiction and unknown in full,
with its classification, claim locations and sources, applicability, consequence, uncertainty and
the specific evidence or decision needed. Give each compatible distinction that matters to the
request one line, and comparisons that agreed as a count with their scope. Identify who can make any
correction and request Explorer investigation when actual code behavior needs evidence. Return
findings read-only to the requester. Record changes, holds, approvals, host evaluation and
independent verification remain with their authorized roles and procedures.
