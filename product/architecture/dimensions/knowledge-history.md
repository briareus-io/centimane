---
type: Dimension
title: Knowledge history
description: Where earlier revisions of knowledge are kept and how one is identified and recovered.
refinement: Sketched
status: draft
---
# Knowledge history

This dimension covers where to keep earlier revisions of knowledge in the selected
[knowledge representation](knowledge-representation.md) and how to identify and recover a
particular revision.

The selected option is [Git history](../options/knowledge-history/git.md). The repository's history
keeps earlier revisions. A concept carries no version of its own.

The choice changes how a revision is named and recovered. It does not change
[which revisions must stay recoverable](../knowledge-model/retention.md), how a concept is
identified, or who updates references when a concept moves.
