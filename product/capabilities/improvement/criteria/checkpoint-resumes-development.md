---
type: Criterion
title: An opted-in checkpoint leads back to the development task
description: >-
  The user can distinguish the checkpoint trigger, authority and disposition from the
  resumed development outcome.
refinement: Sketched
manual: true
capability: /capabilities/improvement/development-checkpoint
status: draft
---
# An opted-in checkpoint leads back to the development task

A user requests checkpoints between two work items or subincrements, and after the next item. The
workflow invokes the first checkpoint at the selected boundary and retains the agreed task outcome
and pending work. In a condition-based case, the workflow invokes the checkpoint when the designated
observation occurs and can identify that observation. A similar request with no opt-in follows
ordinary delivery, including normal decision points, without invoking a guidance checkpoint even if
the same boundary or observation occurs. Ordinary delivery leaves session logs untouched.

The user opts in to a checkpoint, requests evaluation and a lesson, and supplies the relevant
excerpts. The workflow uses those excerpts and continues the requested work without discovering,
listing, opening or searching session logs. In a matching case, the user also explicitly asks to
mine selected recorded sessions. The direct instruction suffices to inspect that scope within
available access.

In a recommendation-only case, the user can inspect the proposed guidance and work resumes under
current guidance. In an authorized run-local case, the record shows the guidance used in the resumed
run and its scope. In a case that calls for a shared change, the record identifies the required
authority and disposition. When shared authority is absent, the shared guidance stays as it was and
eligible work continues. A run-local change that affects a separate run, or a recommendation
reported as applied, fails the authority check.

The user can trace an actual development action after the checkpoint to the original task and
inspect its result and applicable checks. At the next requested checkpoint, the user can see the
next item's actual outcome and measured cost, or which cost evidence was unavailable. A checkpoint
recommendation or completed comparison alone leaves the task incomplete. If a prerequisite, task
decision or agreed limit prevents resumption or completion, the result identifies the evidence
available, what remains and why.
