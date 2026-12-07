---
type: Principle
title: Stable reference direction
description: >-
  References point from knowledge that changes more often to knowledge that changes less
  often.
refinement: Sketched
layer: Architecture
status: draft
---
# Stable reference direction

Prefer loose coupling. Knowledge that changes more often references knowledge that changes less
often, and not the reverse. Execution records reference the Product knowledge they act on;
lower-level detail references the meaning it realizes.

[Separate knowledge ownership](../invariants/knowledge-ownership.md) applies this between Product
and Planning.

Derive the reverse view from existing references. Convenience does not justify storing a reference
from stable meaning to changing execution state.

The [knowledge identity and relationship
agreement](../knowledge-model/principles.md#relationships-and-ownership) defines the relationships
permitted between and within layers.
