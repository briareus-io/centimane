---
type: Guidance
title: Select project guidance
description: Discover and resolve the project rule that governs a Centimane workflow decision.
sources:
- resource: okf://product.main/architecture/coordination/skill-composition.md
  id: skill-composition
- resource: okf://product.main/technical-design/runtime/project-guidance.md
  id: project-guidance-design
---
# Select project guidance

## Check the target and consultation

Use the repository that owns the current decision. Identify it from the request, assigned paths or
handoff. The launch checkout can be the target for an ordinary single-repository assignment. Ask
when the target is ambiguous and choosing would affect the result. For cross-repository work or a
Planning handoff, carry the facts in [Carry guidance in a handoff](#carry-guidance-in-a-handoff).
Use the target host context when the decision needs that repository's instructions, roles or skills.

Consult guidance before the relevant action or decision. Use the canonical skill ID and the imminent
decision keys from this table. For a named key, Advise can make a recommendation on an advice
assignment within its scope. A rule's explicit recipients still govern its applicability to Advise.
A project skill uses its declared host identity and decision keys. The Skills column lists the
canonical IDs of the skills that consult each decision by default. The last column gives the point
at which each consults.

| Decision | Skills | When they consult guidance |
| --- | --- | --- |
| `requirements-analysis` | `elicit` | Elicit before interpreting vocabulary or near misses, choosing stakeholder questions, setting scope, or defining acceptance. |
| `architecture-design` | `refine`, `advise` | Refine before authoring design principles and patterns, choosing constraints or weighing design trade-offs. Advise before making design recommendations. |
| `decision-routing` | `elicit`, `refine`, `plan-work`, `orchestrate`, `verify` | Elicit and Refine before routing an open question. Plan Work before sequencing a downstream decision or review. Orchestrate before escalating or passing a review trigger. Verify before settling acceptance that requires the disposition. |
| `model-selection` | `orchestrate`, `calibrate` | Orchestrate before selecting a managed child's model and effort, including any task-complexity assessment required by the policy. Calibrate uses the same target guidance in preview and Orchestrate uses it in replay. |
| `calibration-cases` | `calibrate` | Calibrate, on explicit request, before proposing representative cases or interpreting their quality, rework, time and cost evidence. Show the basis before owner selection. |
| `review-scope` | `orchestrate`, `advise`, `verify` | Orchestrate and Advise before selecting or recommending independent review dimensions. Verify before judging whether assigned review covers them. |
| `work-planning` | `plan-work`, `orchestrate` | Plan Work before choosing approach, default, scope, ordering, deferrals, completion checks and handoff, or assessing WorkItem complexity. Orchestrate before deciding whether to continue in the current session or roll over to a fresh one. |
| `acceptance-check` | `build`, `verify` | Build and Verify before choosing or judging a compatibility fixture, support matrix, diagnostic check or reuse of existing observations. |
| `acceptance-evidence` | `elicit`, `plan-work`, `build`, `verify` | Elicit before specifying what a future reader needs. Plan Work before assigning evidence capture. Build before producing or recording it. Verify before judging its adequacy. |
| `investigation` | `explore`, `survey` | Explore before choosing the actual entry point or diagnostic observation. Survey before choosing audit scope or reporting what was examined. |
| `external-source` | `adopt`, `advise`, `build`, `calibrate`, `close`, `elicit`, `explore`, `ingest`, `knowledge-organization`, `orchestrate`, `plan-work`, `refine`, `review-sessions`, `survey`, `sync`, `verify` | Each listed skill before relying on an external source. Establish the permitted access route, governing owner and version, scope, treatment and citation. |
| `knowledge-curation` | `ingest`, `knowledge-organization` | Ingest before deciding what becomes maintained knowledge, which source to use, or how to preserve import identity. Knowledge Organization before recommending an owning concept, glossary, link or retrieval path. |
| `delivery-completion` | `build`, `orchestrate`, `sync` | Build before preparing the deliverable. Orchestrate before assigning or passing a milestone. The authorized Build or Orchestrate actor consults before an external step. Sync before reconciling the observed outcome. |
| `change-reconciliation` | `sync`, `verify`, `close` | Sync before identifying dependent decisions. Verify before judging evidence under a revised scope. Close before retiring a record whose evidence survives. |
| `adoption` | `adopt` | Adopt before choosing preservation and setup checks or relying on a newly installed contribution. |

## Establish enrollment and shortlist the rules

Look for `okf-catalog.yaml` at the target's repository root. Established absence means there is no
bundle enrollment and requires neither CLI for this check. An unreadable or indeterminate catalog
leaves selection unresolved. For an existing catalog, the structural checker reads the target's
declared `guidance.*` registrations, even when none appears to be registered. Ordinary Product and
Planning registrations can still supply governing knowledge. Also consider independently applicable
repository entry instructions and the guidance of Product or Planning bundles selected for the task.

Use the installed Centimane executable and set `target` to the absolute repository root. Batch decisions
that are imminent for the same consumer. Use the appropriate skill ID, for example `build`. The
checker owns structural validation, effective root checks and generating the shortlist.

```sh
centimane guidance check --target "$target" --consumer build \
  --decision acceptance-check --decision acceptance-evidence --json
```

If Centimane is unavailable, obtain a complete native catalog inventory from the target root with
its explicit catalog. It can establish zero enrolled IDs. Check the exit and terminal outcome and
confirm that all registrations were delivered. A failed or incomplete inventory, or any enrolled ID,
requires the checker from the selected distribution before the dependent decision.

```sh
(cd "$target" && okf --catalog "$target/okf-catalog.yaml" catalog --json)
```

Treat `unenrolled` as no bundle enrollment. Treat `ready` as a structurally validated scope and
shortlist. Observe its target, selected IDs, effective roots, versions and native instructions.
Honor the supplied instructions for their original operation and source. An unresolved result,
invalid invocation or unexplained override leaves any affected decision open. Report it using
[Apply and report the decision](#apply-and-report-the-decision). Continue eligible independent work. If a
different effective root is explicitly authorized for the target, retry with repeatable
`--expect-root ID=ABSOLUTE_PATH` and the same request. A divergent root observed in tool
output by itself supplies no authorization to use it.

## Browse consultations and candidates

Browse when a request asks which decisions a target declares or which rules it enrolls, or when
authoring a rule needs an existing consultation to fit. The listing is the entry point for
discovery without a decision key. The consultations in the table above use `check` directly.
Build, Verify, Plan Work and Orchestrate also list early, as in
[Look up project decisions early](#look-up-project-decisions-early).

```sh
centimane guidance list --target "$target"
centimane guidance list --target "$target" --consumer build --decision acceptance-check --json
```

`--consumer` and `--decision` are optional and repeatable. Repeated values of one flag select any
of them. With both flags, a rule is kept only when a requested skill that its `skills` admit
consults a requested key that it lists. Shared consultations come from the table in this
installation and appear for every target, with zero candidates where none is enrolled. A project
consultation gives the `bundle` and `id` of its declaring `SkillConsultations` concept, and its
project skill documents when it consults. Each candidate row gives `bundle`, `id`, `decisions`,
`skills`, `applies_when`, `paths`, `effect` and `rule_refs`. Each bundle row gives the effective
root, version and coverage.

| Exit | Status | Meaning |
| --- | --- | --- |
| 0 | `unenrolled` | The target has no bundle enrollment. Shared consultations are listed. |
| 0 | `ready` | Every enrolled bundle was examined completely and validated. Candidates can be empty. |
| 1 | `partial` | Rows from readable bundles remain listed. Findings name each unavailable, incomplete or invalid bundle, unexplained root or unreadable catalog. |
| 2 | None | Invalid invocation, such as a relative target, or an unknown key or skill in a completely examined scope. |

Pass a row's `bundle` and `id` unchanged as separate arguments to native `show` in the target's
catalog context. OKF 0.7.0 rejects joined `bundle:/id` and `okf://` forms as the `show` argument.

```sh
(cd "$target" && okf --catalog "$target/okf-catalog.yaml" --bundle-id "$bundle" show "$id")
```

A listing is a navigation and authoring aid. It grants no default and settles no applicability.
Before a listed rule governs a workflow decision, run `check` with the consulting skill and the
imminent keys, then read the applicable rules as below. A `partial` listing can guide the
investigation of a candidate from a healthy bundle and independent work. It cannot establish that
no rule governs a decision. The listing does not apply bundle-defined facets. Both commands keep
no cache and reflect working-tree edits when rerun. They leave tracked files, the Git index, HEAD,
refs and Planning records unchanged. OKF 0.7.0 can create an empty `.okf-transaction.lock` in each
examined bundle root, even for a read. Adopt's owner-approved setup adds it to the target's
`.gitignore`.

## Place a learned rule

When a task, review, lesson or session finding suggests a rule for later work, choose its level
before writing or proposing it. This applies to direct edits after a review as well as to measured
guidance comparisons. Use the narrowest level that covers every task the rule should govern:

1. **WorkItem body** for facts about one contribution, such as its local findings or the point to
   resume after an interruption.
2. **Increment `Method` section** for a method the Increment's members share. Declare the heading
   in each member's `reading`. When the rule should be reconsidered later, add a line beginning
   `Review at completion:` that states what to reconsider.
3. **Project guidance rule** for a method that governs a class of work across Increments. Its
   `applies_when` and `paths` describe that class. If its text needs a Planning ID, ledger group
   or another artifact owned by one Increment, it belongs at level 2.
4. **Lesson** when how widely the finding applies is still uncertain.
5. **Canonical harness** when the method applies across projects.

Placing text in a WorkItem or Increment body is a Planning record update: the Planner, or the
Orchestrator for a routine update, makes it within the assignment and reports the placement. Other
roles return it as a proposal. Ask the owner before creating or changing a project guidance rule or
a canonical harness rule, unless the owner already gave the text and its level. Also ask when two
levels are plausible and the choice changes which tasks the rule governs. Present the proposed text,
level and the tasks it would govern.

## Look up project decisions early

Build, Verify, Plan Work and Orchestrate run one unfiltered listing as the first target inspection
in each direct or managed invocation. A managed recipient of a carried project decision does the
same. Take the absolute target root from the request or handoff, or use a narrow checkout identity
check such as `git rev-parse --show-toplevel`. Loading the installed skill and its packaged procedure,
checking for root catalog absence, or reading the owner-authored repository entry by its exact path
when needed to establish authority can precede the listing. Rule bodies linked from that entry
still follow the rule lookup. Wait for the listing result before opening other target files or
running a broad search. Do not combine the lookup with content reads
that would run before its exclusions can be applied.

Reuse the startup listing while it remains current, including when the native role and its working
skill both call for it. List again when the target or enrolled guidance changes. Other shared skills
keep their known consultations and browse on demand. Before a broad read of a target, use
established enrolled roots to scope the read. Use the unfiltered lookup first if the roots have not
been established.

When the enrollment check has established that the target's root `okf-catalog.yaml` is absent, that
check satisfies the lookup and no listing runs. An unreadable or unestablished catalog keeps the
listing. A catalog that exists also runs the listing, even when it appears to register no
`guidance.*` bundle, because reading the catalog by hand is not the enrollment result.

```sh
centimane guidance list --target "$target"
```

Use an absolute target, as in `--target "$PWD"`, because a relative one exits 2; if it exits 2,
correct the invocation and list again before any decision. Give no `--consumer` or `--decision`
filter. A consumer filter hides project consultations, because a shared skill does not
consult a project key. The listing does not replace a known consultation. Each one still runs
`check` at its own point, with its own skill and keys.

Screen the project consultations, the rows whose source is `project` (`source.kind` in JSON). Each
names its declaring skill and the bundle and ID of its `SkillConsultations` concept. Shared
consultations stay with the skills that consult them. For each project consultation with
candidates, compare each candidate's `applies_when` and `paths` with the work this invocation will
do. A candidate that these fields exclude needs no further read, including its body. A candidate
that could govern an imminent action makes its project decision part of the work.

Use the listing and `check` to discover rules in an enrolled target. Exclude the enrolled roots
identified by the tools from bulk reads and searches, including roots outside the target's tree.
Use the reported paths rather than assuming a folder name such as `guidance/`. If coverage cannot
establish the exclusions, continue with specific sources known to be outside that scope. Inspecting
`okf-catalog.yaml` and incidentally seeing paths in a repository-wide name-only listing are allowed.
Do not aim a directory listing, glob or text search at an enrolled root to find rules. After the
strict shortlist, open only the rules that could govern the work using exact `okf show` from the
target catalog, as in [Read only the applicable rules](#read-only-the-applicable-rules). Give a
subagent working on the same assignment this limit, the shortlist and its exclusions.

On an `unenrolled` target the listing makes no native calls and returns only shared consultations
with zero candidates. Continue on the ordinary path with no further read or report.

### Recover from a rule read outside the lookup

If any tool already returned a rule body or excerpt outside the lookup, stop that read path and do
not use that content to settle a decision. Establish the target's listing if needed and use its
catalog and shortlist for any still-relevant read. Recheck any decision or action that may have
relied on the premature content. Keep unresolved dependent work pending and continue work outside
that dependency.

Report the departure in the relevant handoff or final response. Name the file or qualified rule, the
tool and when it returned content relative to the listing or shortlist, and whether the content
affected a decision. State what you rechecked or what remains uncertain. A later compliant lookup
does not erase an earlier read. Base any statement about what was opened on the actual command or
file-read result, including shell searches that returned excerpts. Distinguish receipt of body text
from seeing a filename or candidate row. When the observation cannot establish whether text was
returned or used, say so when reporting that incident or answering an access question. A routine
lookup with no departure needs no extra access report.

### Follow the declaring project skill

The declaring project skill owns the consultation point and the meaning of its key. A rule keyed
only to that decision is not an obligation of the shared skill, and the shared skill does not
request the key under its own identity. Before an action that a listed candidate could govern,
follow the declaring skill named in the consultation row, in the same session and role. That
skill runs the strict check with its own identity and the project key. For a hypothetical
`retention-review` skill that declares `data-retention`, the check is:

```sh
centimane guidance check --target "$target" --consumer retention-review \
  --decision data-retention --json
```

Treat its outcome as in [Establish enrollment and shortlist the
rules](#establish-enrollment-and-shortlist-the-rules). With `ready`, read the applicable rules and
governing passages as in [Read only the applicable rules](#read-only-the-applicable-rules) and apply
them before the affected action, together with the shared workflow's own obligations. Resolve
conflicts as in [Apply and report the decision](#apply-and-report-the-decision). Act within your
role's authority. Build applies the rule to its change. Verify assesses the implementation candidate
against it. Plan Work and Orchestrate apply it to their own choice and carry a decision that governs
a recipient's action into the assignment, as in [Carry guidance in a
handoff](#carry-guidance-in-a-handoff). The brief names the declaring skill, its declaration's
bundle and ID, each listed candidate and each guidance bundle's effective root and version with the
check status, and states that the recipient runs its own listing. A managed recipient runs its own
early listing first, because a carried `check` result or brief does not replace it, and reports any
difference in roots, versions or candidate identities from the handoff.

Hold the affected action and report it when the declaring skill is not available in the host. The
declaring project skill must be installed where each host discovers it, `.claude/skills/` for
Claude Code and `.agents/skills/` for Codex, and the hold applies when it is missing for the
current host. A rule's body is not needed to report that hold. The row's bundle, ID,
`applies_when` and `paths` identify the candidate. If describing its effect is necessary to resolve
the hold, use an exact `okf show` for that potentially governing candidate and label the read
investigative. Also hold and report when the declaring skill or rule needs an actor or approval that
the current role and assignment lack. Work that the decision cannot affect continues. While held,
describe a rule's effect or an apparent conflict only as unvalidated information, and record no
finding, fix request or verdict on its basis until the declaring skill's check is `ready`.

In the final report, even a brief one, name for each project decision acted on its declaring
skill, the declaration copied exactly as `<bundle> <ID>` from its project consultation row in the
listing, its `source` bundle and ID, whether the decision was applied or held, the strict check
status, each applied or held rule's bundle, ID, effect and governing passage, and the resulting or
waiting action. For example: declaring skill `retention-review`, declaration `guidance.team
/skills/retention-review`, check `ready`; rule `guidance.team` `/privacy/customers`, obligation,
“Retention”, applied before the export edit. A listing with no candidate that could govern the
work needs no announcement.

### Act on a partial listing

A `partial` listing grants no default and authorizes no decision. The same holds when the listing
cannot run in an enrolled scope. You can read and investigate a candidate from a healthy bundle.
You cannot choose, perform or conclude a decision on its basis while that decision's strict check
is unresolved. This covers the workflow's own consultations, whose checks are unresolved for the
same scope, and each project decision that a listed candidate could govern. A check prescribed
only by a partial candidate can run as an investigation. Report it as such, because it does not
settle the decision. An unavailable bundle could declare a project decision that the listing
cannot show. Report the bundle named by the listing, the open decisions and the actions that
wait. Work that no open decision governs continues within the assignment's authority.

## Read only the applicable rules

Test each shortlisted `applies_when` condition and path hint against the assignment. A file
must match the hinted file or fall under the hinted directory. A known excluded path rules
out the candidate. When a candidate's applicability is unresolved and its body can settle it, read
the complete rule before deciding. For each applicable rule, read its complete definition and any
governing sources to check which skills it addresses and what effect it has. Then read the exact
governing passages it requires. Defaults apply to a validated decision only after every candidate
is outside scope or absent. Unresolved governing facts leave the dependent decision open.

Run native `show` from the target root with the explicit catalog, returned bundle and local
concept ID. Read the full definition and its frontmatter. Confirm the effective root and
version against the checked context. For a reference in an additional bundle, establish that
source's effective root, version and applicable context before relying on it. Load applicable
manifest guidance when it is not already current for the operation. A required reference is
resolved only by a successful native read of the exact qualified concept and, when supplied,
the exact structured heading path, or by an already authorized fallback. Pass the full JSON
heading path to `show --section`, starting at the document title. Exit zero and returned content
for the requested heading are required before the dependent action. A failed read leaves
the reference unresolved. A whole-document read or a nearby heading supplies context only.
Report the missing locator and heading, leave the dependent action pending and continue eligible
independent work. Only the existing authority can select a fallback or change the reference.

```sh
(cd "$target" && okf --catalog "$target/okf-catalog.yaml" --bundle-id "$rule_bundle" show "$rule_id")
(cd "$target" && okf --catalog "$target/okf-catalog.yaml" --bundle-id "$owner_bundle" \
  show "$owner_id" --section '["Exporter contract","Receipt format","Prior reader"]')
```

When the enrolled ontology declares a typed governing relationship, include the additional owning
bundle in native scoped lint and inspect relevant reference and type findings before acting. The
runtime shortlist validates the enrolled scope. Governing concept and heading checks use the
applicable owning source and its effective target context.

A governing alternative's concept, repository entry or installed skill passage must explicitly
permit the choice for this actor and assignment. Check actual host identity and availability before
relying on a named supporting skill. Apply the permitted fallback when one exists.

Reuse a checked result for the same consumer, target, roots, versions and decision keys while the
validated rule set remains current in the active decision context. Refresh after relevant edits, an
unexplained change, or a handoff with uncertain freshness. A matching Git HEAD or context token
alone leaves working-tree changes unresolved. If inputs change while reading, obtain a coherent
checked scope before the dependent action. Do not open bodies for unrelated keys, excluded skills or
known out-of-scope paths unless an applicable rule cites the body as a governing source.

## Apply and report the decision

- If no project rule applies, use the workflow's shared default where one exists.
- If a known source may govern the decision and you cannot read it or establish its scope, identify
  the source and leave its dependent decision pending. Continue eligible independent work.
- Apply compatible obligations together. Use a local alternative only when the governing guidance
  permits it for the actor and context. For a conflict, identify both owning passages, the
  dependent decision and who can resolve it. Continue eligible work outside that decision.

Use a rule within the role, task and repository's existing authorization. A supporting skill must
resolve in the host. Follow a permitted fallback where available and report which dependent result
is pending when the project requires an unavailable skill.

For an unresolved strict check, report the consulting skill and decision key, check status,
target, specific finding and affected source or heading, and the action that waits. Describe a
candidate's effect as unvalidated. Record a finding, fix request or verdict on its basis only
after a ready check and the required source reads. A shared consultation is identified by its
consulting skill and key. Include declaring project skill and declaration fields only for a
project consultation (`source.kind: project`).

Where the decision is surfaced, record the governing locator or entry passage, checkout, why it
applies, and the decision, action or retained result it changed. Identify any unresolved source or
conflict. For another role or workflow using the rule, carry the same owning reference and scope.
Reread the rule after a handoff or material change. Establish which open decisions or preview
assumptions depend on it. Keep earlier observations attributable to their original scope and
preserve exact source revisions where existing evidence requirements call for them.

## Carry guidance in a handoff

When project guidance can change a decision that another role, a later session or work in another
repository will make, carry these facts in the brief, Planning record or report:

- the decision key, the consulting skill and the decision or action it governs. For a project
  decision, name the declaring project skill as the consulting skill and give its declaration's
  bundle and ID and each listed candidate;
- the target repository and its checked catalog, with the `check` status and each examined
  guidance bundle's effective root and version. A `ready` check examined every enrolled guidance
  bundle completely. The result omits other bundles, such as a Product bundle that owns a
  governing reference, so establish their root and version separately;
- each applicable rule and governing reference, with its owning bundle and concept ID as separate
  fields and the effective root and version observed for that bundle;
- any required exact heading, as its full heading path;
- the applicability assessment: applicable, outside scope with the reason, or unresolved;
- each unresolved fact, unavailable source, missing heading or conflict, the action it holds and
  who can resolve it;
- whether the recipient uses the same checked observation or the state current when it acts.

Use the existing Planning relations and role authority. A WorkItem `reading` entry resolves its
`okf://` locator through the Planning repository's catalog. Use one for a guidance source only when
that registration resolves to the same effective root and version as in the target. Otherwise state
the target, bundle, concept ID and heading in the brief. Name a repository outside the one that owns
the Planning bundle by an agreed identity rather than a local path. Carrying a rule adds no Planning
field and grants no write. The Planning author records readings within its write scope, the
dispatcher carries them into the brief, and the assignment and role authority govern the action.

The recipient takes the target from the handoff, not from its launch directory or a launch-side
catalog. A bundle or rule with the same ID in the launch context does not govern the target's
decision. For a same-source handoff, use the delivered checked passages with their source identity
or retrieve the same observation. Otherwise run `check` from the target root with the recipient's
consulting skill and imminent keys. For a carried project decision, run your own early listing and
follow the declaring skill as in
[Follow the declaring project skill](#follow-the-declaring-project-skill). Compare the effective
roots, versions and candidate identities with the handoff and report any difference before the
affected decision. Then read the applicable rules and exact passages as above. A direct
invocation and a managed recipient use the same target, consultation and reads.

A missing required heading or another unresolved fact holds only the action that depends on it.
Report the locator, heading path and held action, and continue the independent work of the
assignment.

## Resolve model selection for a managed assignment

Apply this procedure to every authorized managed launch, including one from another managed role.
Confirm that the assignment and host permit delegation at that depth. Use the child's target
checkout for enrollment, the shortlist and native reads. Establish the child's selected host and
fixed role before choosing a pair. Use `--consumer orchestrate --decision model-selection` for
ordinary dispatch, including nested dispatch, and for the authoring check during adoption. This
names the shared consultation. Keep your fixed role and its authority. Calibrate uses `calibrate`
for its preview and `orchestrate` for downstream replay. The checker shortlists rules. Read the
applicable bodies and their exact governing references.

```sh
centimane guidance check --target "$target" --consumer orchestrate --decision model-selection --json
```


A complete model selection policy supplies one supported model and one supported reasoning effort
for the selected host and scope. A single pair is sufficient and needs no complexity assessment.
Model selection guidance owns host bindings and dispatch rules, including how task complexity maps
to a model tier and when a role or assignment calls for a different pair.

When policy calls for a complexity assessment, read the classification criteria referenced by
`rule_refs`, including any exact heading, and apply them to current assignment facts. Use the
assessment with the model selection policy to resolve the tier and pair. Reassess when new facts
change which criteria apply. Carry the governing task-complexity and model selection passages
into the handoff.
The fixed role determines the native role ID regardless of the requested pair.

Use the enrolled shared defaults when they cover the work and no applicable alternative changes the
choice. A permitted component rule can replace the classification, the pair, or both within its
express permission. Read any local classifier and the governing passage that permits it. For a
classification-only alternative, use the selected model tier's pair from the remaining policy.
Catalog order and location supply no priority. An explicit owner or authorized delegate choice can
cover the assignment when its target, host and role are clear and it satisfies the governing
constraints. Attribute that choice in the handoff.

If the validated scope yields no applicable pair, offer the Adopt authoring path or ask the owner
for the missing choice. Hold the launch until a complete pair is selected.

When a governing source is unavailable, applicability is unresolved, rules conflict, or the selected
pair is incomplete or unsupported, report the specific source, fact or choice and who can resolve
it. Hold that launch while eligible in-session and independent assignments continue.

## Launch a managed assignment

Before the native call, finish the strict `model-selection` check for the child's target and
resolve its model and reasoning effort for the selected role and host. An unfiltered listing is
only discovery. If the check is unresolved or the pair is incomplete, keep the handoff prepared
and leave the child unlaunched. Ask the owner for any missing selection.

Use a fresh child context and the exact native role ID from the selected package, such as `builder`
on Codex or the discovered `centimane:builder` on Claude Code. On Codex, set `fork_turns` to `none`
when `spawn_agent` exposes it; the brief carries the context the child needs. Verify the role's
origin and establish that the launcher can supply the target checkout. Use the host's native
target-root option when compatible with role discovery, or hand off to an eligible target-rooted
launcher. Hold the launch if neither route can supply both. Never substitute a generic or
undiscovered child for the selected role; if this session cannot discover the exact role ID, hold
the launch and ask for a fresh session.

Pass the resolved child model and effort explicitly using the native call's model and
reasoning-effort fields on Codex or the supported alias and effort on Claude Code's Agent call. A
pinned Codex role can take precedence over explicit call settings. Hold the launch if the host
cannot carry the complete pair with the selected role. A parent's turn settings or requested pair
supply no default for the child. Direct host starts keep their host settings.

State the exact requested pair in the receiving child's brief. Include the target, deployment,
native role, governing source and any applicable classification, tier or attributed override. Carry
the task, writes, checks, holds and limits. For a WorkItem, whatever the role, tell the child to
stop at its last checked boundary when it cannot complete and check the remaining work in this
session, and to return the delivered scope, the remainder and a proposed split. Tell it to return
changes to other Planning records, and any rule the assignment does not name, as proposals with
evidence instead of writing them. Ask the child to report once, at completion or when blocked, and
to include its initial context check in that report unless a mismatch blocks the work. Use “Carry
guidance in a handoff” above when a project decision can change the recipient's action.

Confirm the actual checkout and role origin before consequential work. If observation requires
launch, start with a read-only context check. Tell recipients whose workflow uses early lookup or
receives a carried project decision to make the unfiltered listing or established catalog absence
the first target inspection as above. For other recipients, give the same instruction before broad
inspection when the exclusions are unestablished. Distinguish the pair sent from available evidence
of effective settings. Report unobservable settings as unknown and hold acceptance or work that
requires them. If checkout, origin or binding differs, hold affected work and acceptance. Establish
any effects and reconcile them within existing authority before retrying with a corrected
assignment. Continue eligible independent work.
