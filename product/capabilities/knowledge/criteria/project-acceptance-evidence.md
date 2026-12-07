---
type: Criterion
title: Project guidance makes acceptance evidence usable
description: A Planning reader can recover the evidence needed for the project acceptance decision.
refinement: Sketched
capability: /capabilities/knowledge/project-specific-skills-and-knowledge
status: draft
sources:
- resource: okf://product.main/capabilities/knowledge/project-specific-skills-and-knowledge.md
---
# Project guidance makes acceptance evidence usable

For a managed export format change, a project requires checking the oldest supported reader. The
Analyst uses the supported version to define success, the Builder exercises it on the candidate, and
the Verifier can identify what was exercised and assess the result. The record shows a missing
check or a failed observation and which acceptance decision remains unresolved. For an eligible
known unmet requirement, dependent work may proceed within the scope of an accepted deviation
from the owner or an authorized human delegate. The record preserves the failure and the scope of
the deviation, and the requirement remains unmet. Work that depends on a failed invariant remains
incomplete while the failure stands.
[Accepted deviations](../../../architecture/knowledge-model/product-assurance.md#accepted-deviations-and-completion) ·
[Invariant failure policy](../../../architecture/knowledge-model/product-assurance.md#invariant-failure-policy)

Read the Planning record in a fresh session. The result and its limits are readable in the body, and
the workflow can retrieve the required structured evidence references. The reader can recover the
applicable run and identify the candidate, reader version, method and contributors. If the project
also provides a template, completing it retains the evidence required for this decision and leaves
out diagnostics and fields with no bearing on it or on later recovery. A generic "tests passed"
entry and a frontmatter dump of the full run are both insufficient.

## Guidance changes during work

Planning uses version 3 as the oldest supported reader. After the compatibility run, the project
extends support to version 2 and makes the new requirement applicable to the in-progress change.
Verifier can recover the guidance and evidence used for the version 3 result, identify the
outstanding version 2 check, and leave the affected acceptance decision open while the required
evidence is pending. The same assurance rules apply if that check establishes a known failure. A
later reader can distinguish the evidence for each version and recover the basis for the decision
under the applicable retention rules, including after an eligible Planning record retires.
