---
type: Invariant
title: Fixed role instances
description: >-
  A running agent instance keeps one Centimane role; a new label changes neither its
  write scope nor who produced a candidate.
refinement: Sketched
status: draft
---
# Fixed role instances

A running agent instance performs one Centimane
[role](../coordination/role-authority.md#roles) and keeps it until the instance ends. Several
instances may perform the same role. An instance writes only within its own role's write scope.
Giving it another role's name does not grant that role's write scope. For
[independent review](../../capabilities/coordination/variants/independent-review.md), whoever
produced the candidate remains its producer regardless of any later role label. A role's write
scope and decision authority are the same on every
[host](../../intent/harness.md#scope-and-external-constraints).

Keeping one role per instance and assigning independent review to an instance other than the
producer are advisory rules backed by role and dispatch instructions.
