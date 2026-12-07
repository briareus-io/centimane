---
type: Skill
title: OKF feedback
description: Capture OKF feedback privately or prepare a requested export with user approval.
---
# OKF feedback

Use this skill when OKF friction or an issue occurs, or when the user asks to prepare or export
feedback. A sandbox denial, a permission error caused by the environment, or a lock that a live
writer holds is not OKF friction. A stale lock, a pending transaction after recovery, or an OKF
error the environment does not explain remains OKF friction. Reuse the installed `okf:feedback`
skill when available and follow its privacy and export procedure along with the requirements below.
Otherwise use this standalone procedure.

For automatic capture after friction, check `okf learn status`. If enabled, create a local draft; if
status is unavailable, report that limit rather than assuming collection is enabled. Do not enable
collection for the user. An explicit request to prepare feedback may be handled even when collection
is off; check `okf learn draft --help` for availability and prepare the synthetic draft in
conversation if the command is unavailable. Roles restricted to read-only work pass the fictional
observation to their coordinator to draft.

Choose `defect`, `feature-request`, `guidance-gap`, or `workflow-lesson` and use `okf learn draft`
with that kind when appropriate. Start from a blank fictional scenario; include relevant setup and
inputs, minimal steps, expected and observed outcomes, workaround and desired outcome. Distinguish
observation from synthetic reproduction and identify steps or outcomes not verified. Include
any known missing prerequisites that prevented reproduction. Exclude real names, paths, URLs,
identifiers, transcripts, logs, usage counts and project data. Do not copy raw material into a
temporary draft for later sanitization. Edit only the created draft with the sanitized account.

Export only on the user's request to a user-selected destination. Before exporting any draft,
including an existing one, review it for privacy and reproducible detail; replay its supplied
synthetic steps where feasible and report missing prerequisites or unverified outcomes. If the
draft contains private material, stop before preview or export. If necessary, prepare a new
fictional draft from blank rather than sanitizing a copy. To preview, run
`okf learn export DRAFT --output DESTINATION`. Show the full preview and destination and wait for
user approval, then run the same
command with `--confirm DIGEST` using the returned digest. Keep the draft local; do not post, upload
or open an external issue for this workflow.
