---
type: Invariant
title: Scoped writes and observed host activation
description: >-
  A write stays within the scope selected for its task; generated host files do not
  establish host discovery or execution.
refinement: Sketched
status: draft
---
# Scoped writes and observed host activation

Regardless of the tool, a change writes only to the bundle, files or host locations selected for
the task. This scope is narrower than the [role's write scope](fixed-role-instances.md).
Generating host files establishes only that the files were written. To establish that a host
discovers or executes a role or skill, observe that behavior in the host itself.
