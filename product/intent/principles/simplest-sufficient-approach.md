---
type: Principle
title: Prefer the simplest approach that meets the need
description: >-
  Choose an approach that meets the need while keeping recurring effort and maintenance
  proportional.
refinement: Sketched
layer: Intent
intent: /intent/harness
status: stable
verified:
- by: human:owner
  at: 2026-11-19T02:04:34Z
---
# Prefer the simplest approach that meets the need

An extra step adds time whenever someone performs it. Every new mechanism gives someone something to
understand and maintain. When an existing approach delivers the intended outcome and preserves the
required guarantees, use it.

Add complexity when it addresses a concrete need. That need may already be visible in repeated
effort or confusion, or it may follow directly from a requirement or a foreseeable failure with
meaningful consequences. Judge simplicity across the whole task, including the work the choice
leaves to people and agents who come after.
