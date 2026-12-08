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
Read the bounded code, test or configuration question and the actual read-only assignment.
Use {{resource:resources/procedures/project-guidance.md}} as consumer `explore`. Resolve
`investigation` before choosing the real entry point, diagnostic observation or fixture. Resolve
`external-source` before relying on an external source.
For a causal question, follow “Trace and discriminate” in `references/procedures/investigation.md`
to choose an observation that distinguishes plausible explanations. For caller or entry-point
lookup, trace the requested path directly.
Use focused searches, public entry points, relevant tests and configuration to trace the mechanism.
Expand only where a finding or unresolved question requires it. Preserve the inspected revision,
paths and relevant execution context.

Report the observed mechanism, supporting evidence, uncertainties and scope limits. Separate code
inspection from actual execution and current behavior from intended requirements. Do not implement
fixes, mutate Product/Planning or certify completion. Return lasting Product questions to survey or
the appropriate owner, and implementation findings to orchestrate.

For implementation preparation, identify the reusable navigation points a new contributor needs.
Name the real entry point, owning modules or symbols, relevant callers, configuration and the
closest test that exercises the path. Identify what the test establishes and where evidence ends.
Send durable findings for the Architect's Technical Design and keep exact inspection evidence in the
assigned delivery context.
