---
type: Option
title: Git history
description: >-
  Git history is a selectable knowledge-history option that keeps earlier revisions in
  the Git history of the repository that owns the bundle.
refinement: Sketched
dimension: /architecture/dimensions/knowledge-history
status: draft
---
# Git history

Selecting this option keeps earlier revisions of the knowledge in the Git history of the repository
that owns the bundle. A revision is identified by a commit ID and the path of the concept at that
commit, and is recovered from that commit.

Git keeps a commit only while a branch or tag leads to it. A commit that was only on a branch that
was deleted, or whose commits were replaced (for example by squashing), can be lost. A revision that
[retention](../../knowledge-model/retention.md) requires to stay recoverable therefore stays on a
kept branch or under a tag.

The [Knowledge history](../../dimensions/knowledge-history.md) dimension states what this choice
does not change.
