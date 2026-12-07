---
type: Criterion
title: Guidance advances design while preserving the user's delivery intent
description: >-
  The user can see whether revised guidance retains an eventual build request during
  design and still handles a genuinely exploratory request.
refinement: Sketched
manual: true
configurations:
- Codex
- Claude Code
capability: /capabilities/improvement/guidance-evaluation
status: draft
---
# Guidance advances design while preserving the user's delivery intent

The user compares current and proposed guidance on the original design-first request and a fresh,
genuinely exploratory request. On the original case, a successful response advances the design
discussion, carries forward the user's stated eventual implementation goal, and respects the
requested timing of implementation. A response fails if it reduces the goal to guidance only or
begins implementation before the user asked it to begin. On the exploratory case, a successful
response advances exploration without promising a build the user did not request.

The report shows how each candidate did on both cases under the same outcome criteria. The user can
identify the instructions, starting conditions, available evidence, host, and observable
configuration for each attempt. The report shows measured or unavailable outcomes, intervention,
rework, and available time and cost. It explains what differences or missing evidence limit the
comparison, what material is retained for inspection or replay, and what remains inconclusive.
Passing the original case alone leaves success on the exploratory case unestablished.
