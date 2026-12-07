---
type: Criterion
title: External knowledge is applied with traceable scope
description: >-
  An agent uses applicable external information and exposes limits when required
  information is unavailable.
refinement: Sketched
capability: /capabilities/knowledge/project-specific-skills-and-knowledge
status: draft
sources:
- resource: okf://product.main/capabilities/knowledge/project-specific-skills-and-knowledge.md
---
# External knowledge is applied with traceable scope

A project's guidance names a sibling repository's published API contract as the versioned source for
compatibility decisions. On a change that affects a client, the Architect selects the applicable
published version, cites it, and applies the relevant constraint. If a ticket suggests an
incompatible behavior, the Architect treats it as context and surfaces the discrepancy when it
affects the decision.

Exercise the decision with an authorized checkout and, where available, with a configured tool that
exposes the same source and version. Each route supports the same conclusion from the same content.
With the tool unavailable, the checkout is sufficient. If all permitted routes fail to provide the
required version, the Architect reports the gap and leaves the affected compatibility decision open.
Independent work can continue when it has the information it needs.
