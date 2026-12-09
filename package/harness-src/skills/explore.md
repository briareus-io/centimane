---
type: Skill
title: Explore
description: >-
  Investigate bounded code, tests and configuration questions without implementing fixes
  or certifying completion.
includes:
- fragments/authority
- fragments/evidence
resources:
- resources/procedures/investigation.md
- source: resources/procedures/project-guidance.md
  shared: true
sources:
- id: product-model
  resource: okf://product.main/architecture/knowledge-model/product-model.md
- id: workflow
  resource: okf://product.main/architecture/coordination/workflow.md
- resource: okf://harness.assets/resources/procedures/investigation.md
  id: procedure-investigation
- resource: okf://harness.assets/resources/procedures/project-guidance.md
  id: procedure-project-guidance
---
Investigate the assigned question read-only. Do not fix code, change Product or Planning, or certify
completion.

Use {{resource:resources/procedures/project-guidance.md}} as consumer `explore`.
Resolve `investigation` before choosing an entry point, diagnostic observation or fixture.
Resolve `external-source` before relying on an external source.

- **Find callers or an entry point** (e.g. “Who calls the notification filter?”). Trace the
  requested path directly.
- **Explain behavior** (e.g. “Why did the notification disappear?”). Follow
  `references/procedures/investigation.md` to distinguish plausible
  causes. Filter acceptance alone leaves delivery and display unresolved.
- **Prepare implementation**. Identify the entry point, owning modules or symbols, callers, configuration and
  closest test. Say what the test establishes. Send durable navigation to the Architect for
  Technical Design and keep exact inspection evidence in the assigned delivery context.

Trace public entry points with focused searches, relevant tests and configuration. Expand only for
an unresolved question or finding. Report the mechanism, revision, paths, execution context,
evidence, uncertainty and scope limits. Distinguish inspected from executed behavior and current
behavior from requirements. Route lasting Product questions to Survey or their owner and
implementation findings to Orchestrate.
