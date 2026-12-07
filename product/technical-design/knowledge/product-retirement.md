---
type: TechnicalDesign
title: Verify a Product retirement
description: Assess supported consumer, data and recovery dependencies before staged removal.
refinement: Sketched
realizes:
- /architecture/knowledge-model/product-lifecycle
status: draft
---
# Verify a Product retirement

Use this design when removing supported behavior requires a staged migration. The
[Product lifecycle contract](../../architecture/knowledge-model/product-lifecycle.md#deprecation-and-removal-conditions)
defines the prerequisites for removal. The project's owning Product definitions supply its
supported scope and the guarantees the migration must meet.

## Establish readiness to remove behavior

Identify the selected release or installation and the approved support change. For each affected
consumer, name its active configuration and how a future invocation can be generated. Include
pending or retained data and supported restart, restore, or replay paths that can reintroduce the
old behavior. Use current deployment, configuration, and data evidence for those questions. Code
search and OKF relationships identify declared consumers. A successful request through one caller or
a quiet observation window leaves the remaining paths to be checked.

Record what was examined and classify each applicable dependency as migrated, still relying on the
old behavior, no longer required under the approved support decision, or unresolved. Keep a known
dependency distinct from missing evidence. If either leaves a retirement condition open, preserve
the old behavior in the supported scope and identify the remaining migration, check, or decision.
Continue independent work that does not depend on removal.

Use the project's existing tools in the authorized environment to observe the migrated consumers
and verify its data guarantees. Include a fresh scheduled invocation, a restart or restore under
the supported procedure, and a deliberately retained old-format input where each can expose a
dependency. Reconcile the expected input identities with the observed outcomes if the contract
requires no loss or duplication. A code-only candidate establishes only the behavior it exercised.
An installation claim requires evidence from the applicable runtime configuration.
[Product assurance](../../architecture/knowledge-model/product-assurance.md#verification-evidence-and-validity)

## Verify removal and close the records

Once the prerequisites are established, exercise the surviving consumers, data and recovery
procedures on the removal candidate in the selected scope. Check the approved response to an old
request as well as the surviving request path. Complete any required independent review and
authorization for release or activation. Reconcile Product applicability with the observed removal
and retain guarantees still needed by the surviving behavior. Record exact execution evidence in
Planning where it is needed for follow-up.

Close separately checks which definitions and work records can be removed. Trace live references
within the relevant bundles, reconcile their consumers, verify that necessary historical records
remain recoverable, and update current navigation. The Planning record preflight supplies reference
and recovery facts in its examined scope. Runtime retirement relies on the release and migration
evidence above.
[Record retention](../../architecture/knowledge-model/retention.md#removal-and-recovery) ·
[Planning preflight](git-history.md#check-retirement-evidence)
